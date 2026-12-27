//! Виды и картинки темы.

use catalog::{Format, SCROLLBAR, window_image};
use project::{Paint, Picture, PlateSkin, Project, ScrollSkin, Shape, Skin, suits};

/// Вид, которым рисуется картинка: свой, вид её окна или общий. У фонов общего
/// вида нет: пластину каждому выбирают отдельно.
pub fn skin_for<'a>(project: &'a Project, image: &str, format: Format) -> Option<&'a Skin> {
    let art = &project.art;
    let own = art.images.get(image);
    let own = own.or_else(|| art.images.get(art.base_of(image)?));
    let own = own.and_then(|own| own.skin.as_ref());
    let name = own.or_else(|| art.window_skin(image));
    if format == Format::Backdrop && name.is_none() {
        return None;
    }
    let mut skins = art.skins.iter();
    skins.find(|skin| suits(&skin.shape, format) && name.is_none_or(|name| skin.id == *name))
}

/// Меняет картинки. Записи без отличий от общего вида и рисунки, которые стали
/// не нужны, в проекте не остаются. Картинка, вместо которой REAPER брал другую,
/// начинает с её вида.
pub fn change_pictures(
    project: &mut Project,
    images: &[String],
    mut change: impl FnMut(&mut Picture),
) {
    let art = &mut project.art;
    for image in images {
        let base = art.base_of(image).and_then(|base| art.images.get(base));
        let usual = base.cloned().unwrap_or_default();
        let mut picture = art.images.remove(image).unwrap_or_else(|| usual.clone());
        change(&mut picture);
        if picture != usual {
            art.images.insert(image.clone(), picture);
        }
    }
    art.tidy();
}

/// Возвращает картинкам обычный знак и рисунок. Те, без которых REAPER обходится,
/// тема перестаёт задавать совсем.
pub fn restore_pictures(project: &mut Project, images: &[String]) {
    change_pictures(project, images, |picture| {
        picture.glyph = None;
        picture.file = None;
    });
    let is_extra = |image: &str| window_image(image).is_some_and(|known| known.is_extra);
    let known = &mut project.art.images;
    known.retain(|image, _| !(is_extra(image) && images.contains(image)));
    project.art.tidy();
}

/// Добавляет в тему вид и возвращает его имя: занятое имя получает номер.
/// Пластина сразу надевается на картинки, остальные виды становятся общими.
pub fn add_skin(project: &mut Project, images: &[String], name: &str, shape: Shape) -> String {
    let is_taken = project.art.skins.iter().any(|skin| skin.id == name);
    let id = match is_taken {
        true => free_name(project, name),
        false => name.to_owned(),
    };
    let is_plate = matches!(shape, Shape::Plate(_));
    project.art.skins.push(Skin {
        id: id.clone(),
        shape,
    });
    if is_plate {
        change_pictures(project, images, |picture| picture.skin = Some(id.clone()));
    }
    id
}

/// Даёт картинкам отдельный вид — копию нынешнего — и возвращает его имя.
pub fn own_skin(project: &mut Project, images: &[String], format: Format) -> Option<String> {
    let current = skin_for(project, images.first()?, format)?;
    let (stem, shape) = (current.id.clone(), current.shape.clone());
    let id = free_name(project, &stem);
    project.art.skins.push(Skin {
        id: id.clone(),
        shape,
    });
    change_pictures(project, images, |picture| picture.skin = Some(id.clone()));
    Some(id)
}

/// Рисует картинки видом, который в теме уже есть. `None` возвращает вид, который
/// действует без выбора, а с фона снимает пластину. Вид, действующий и так, в
/// проект не пишется; неподходящий ничего не меняет.
pub fn wear_skin(project: &mut Project, images: &[String], format: Format, id: Option<&str>) {
    let skins = &project.art.skins;
    let fits = |id| {
        let mut skins = skins.iter();
        skins.any(|skin| skin.id == id && suits(&skin.shape, format))
    };
    if id.is_some_and(|id| !fits(id)) {
        return;
    }
    change_pictures(project, images, |picture| picture.skin = None);
    let Some(id) = id else {
        return;
    };
    let is_chosen = |image: &&String| {
        let known = skin_for(project, image, format);
        known.is_none_or(|skin| skin.id != id)
    };
    let chosen: Vec<String> = images.iter().filter(is_chosen).cloned().collect();
    change_pictures(project, &chosen, |picture| {
        picture.skin = Some(id.to_owned());
    });
}

fn free_name(project: &Project, stem: &str) -> String {
    let stem = stem.trim_end_matches(|c: char| c.is_ascii_digit()).trim();
    let names = (2..).map(|number| format!("{stem} {number}"));
    let is_free = |name: &String| project.art.skins.iter().all(|skin| skin.id != *name);
    names.into_iter().find(is_free).unwrap_or_default()
}

/// Возвращает `false`, если такое имя виду дать нельзя.
pub fn rename_skin(project: &mut Project, old: &str, new: &str) -> bool {
    let new = new.trim();
    let art = &mut project.art;
    if new.is_empty() || art.skins.iter().any(|skin| skin.id == new) {
        return false;
    }
    for skin in art.skins.iter_mut().filter(|skin| skin.id == old) {
        new.clone_into(&mut skin.id);
    }
    let pictures = art.images.values_mut();
    let own = pictures.filter_map(|picture| picture.skin.as_mut());
    for name in own.chain(art.windows.values_mut()) {
        if name == old {
            new.clone_into(name);
        }
    }
    true
}

/// Рисуется ли этим видом что-то кроме этих картинок. Первый вид рода — общий:
/// он действует везде, где не выбран другой.
pub fn is_shared(project: &Project, id: &str, images: &[String]) -> bool {
    let art = &project.art;
    let Some(skin) = art.skins.iter().find(|skin| skin.id == id) else {
        return false;
    };
    let kind = std::mem::discriminant(&skin.shape);
    let mut kin = art.skins.iter();
    let first = kin.find(|known| std::mem::discriminant(&known.shape) == kind);
    let is_plate = matches!(skin.shape, Shape::Plate(_));
    let is_common = !is_plate && first.is_some_and(|first| first.id == id);
    let mut others = art.images.iter();
    let has_others = others
        .any(|(image, picture)| picture.skin.as_deref() == Some(id) && !images.contains(image));
    is_common || has_others || art.windows.values().any(|known| known == id)
}

/// Красит картинки, не трогая остальных: если вид общий, у этих появляется своя
/// копия. Фону без пластины и прокрутке без вида достаётся новый, с именем `name`.
pub fn paint(project: &mut Project, images: &[String], format: Format, name: &str, paint: Paint) {
    let Some(image) = images.first() else {
        return;
    };
    let known = skin_for(project, image, format).map(|skin| skin.id.clone());
    let id = match known {
        Some(id) if !is_shared(project, &id, images) => Some(id),
        Some(_) => own_skin(project, images, format),
        None if format == Format::Backdrop => {
            let shape = Shape::Plate(PlateSkin::default());
            Some(add_skin(project, images, name, shape))
        }
        None if format == Format::Scrollbar => {
            let shape = Shape::Scroll(ScrollSkin::default());
            let common = add_skin(project, images, name, shape);
            match images.iter().any(|image| image == SCROLLBAR) {
                true => Some(common),
                false => own_skin(project, images, format),
            }
        }
        None => None,
    };
    if let Some(id) = id {
        set_paint(project, &id, paint);
    }
}

/// Красит вид этих картинок вместе со всеми, кто им нарисован.
pub fn paint_all(project: &mut Project, images: &[String], format: Format, paint: Paint) {
    let known = images
        .first()
        .and_then(|image| skin_for(project, image, format));
    if let Some(id) = known.map(|skin| skin.id.clone()) {
        set_paint(project, &id, paint);
    }
}

fn set_paint(project: &mut Project, id: &str, paint: Paint) {
    let mut skins = project.art.skins.iter_mut();
    let skin = skins.find(|skin| skin.id == id);
    if let Some(place) = skin.and_then(|skin| skin.shape.main_paint_mut()) {
        *place = paint;
    }
}

/// Делает этот вид общим: прежний общий становится таким же, а отдельная копия
/// уходит.
pub fn spread_skin(project: &mut Project, id: &str) {
    let skins = &project.art.skins;
    let Some(own) = skins.iter().find(|skin| skin.id == id).cloned() else {
        return;
    };
    let kind = std::mem::discriminant(&own.shape);
    let mut kin = project.art.skins.iter_mut();
    let common = kin.find(|skin| std::mem::discriminant(&skin.shape) == kind);
    // Пластины общими не бывают.
    let is_plate = matches!(own.shape, Shape::Plate(_));
    if let Some(common) = common.filter(|common| common.id != id && !is_plate) {
        common.shape = own.shape;
        remove_skin(project, id);
    }
}

/// Удаляет вид. Картинки, которые им рисовались, получают общий.
pub fn remove_skin(project: &mut Project, id: &str) {
    let art = &mut project.art;
    art.skins.retain(|skin| skin.id != id);
    art.windows.retain(|_, name| name != id);
    for picture in art.images.values_mut() {
        if picture.skin.as_deref() == Some(id) {
            picture.skin = None;
        }
    }
    art.images
        .retain(|_, picture| *picture != Picture::default());
}
