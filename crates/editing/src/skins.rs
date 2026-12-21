//! Виды и картинки темы.

use catalog::{Format, window_images};
use project::{Picture, Project, Shape, Skin, suits};

/// Вид, которым рисуется картинка: свой, вид её окна или общий. У фонов общего
/// вида нет: пластину каждому выбирают отдельно.
pub fn skin_for<'a>(project: &'a Project, image: &str, format: Format) -> Option<&'a Skin> {
    let art = &project.art;
    let own = art.images.get(image).and_then(|own| own.skin.as_ref());
    let name = own.or_else(|| {
        let known = window_images().find(|known| known.name == image)?;
        art.windows.get(&known.window)
    });
    if format == Format::Backdrop && name.is_none() {
        return None;
    }
    let mut skins = art.skins.iter();
    skins.find(|skin| suits(&skin.shape, format) && name.is_none_or(|name| skin.id == *name))
}

/// Меняет картинки. Записи без отличий от общего вида и рисунки, которые стали
/// не нужны, в проекте не остаются.
pub fn change_pictures(
    project: &mut Project,
    images: &[String],
    mut change: impl FnMut(&mut Picture),
) {
    let known = &mut project.art.images;
    for image in images {
        change(known.entry(image.clone()).or_default());
    }
    known.retain(|_, picture| *picture != Picture::default());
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
