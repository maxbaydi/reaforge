//! Фон самих панелей: пластины с рамкой, скруглением и переходом цвета.
//!
//! На панелях нет ни одного элемента, поэтому видна вся картинка. Рамка у каждой
//! панели своего цвета: по ней панель находится на снимке.

use art::Plan;
use catalog::Panel;
use image::imageops::crop_imm;
use preview::Gallery;
use project::{Paint, Picture, PlateSkin, Project, Role, Scale, Shape, Skin};
use theme_io::Color;

use crate::art::{Mistakes, show};
use crate::lab::{Lab, Outcome};
use crate::panels::{options, places, prepare, sections};
use crate::picture::Rgb;
use crate::report::Report;

/// REAPER и наш расчёт растягивают переход цвета по-разному.
const TOLERANCE: u8 = 6;

fn border(panel: usize) -> Rgb {
    [250, 10, 40 + panel as u8 * 30]
}

fn paint([r, g, b]: Rgb) -> Paint {
    Paint::solid(Color::new(r, g, b))
}

fn project() -> Project {
    let mut project = Project::starter();
    project.name = "ReaForge Plates".into();
    project.art.images.clear();
    // Отступ в папке закрыл бы край вложенного трека.
    project.settings.folder_shade = Paint::Role {
        role: Role::Ground,
        alpha: 0,
    };
    for (number, (&panel, design)) in project.panels.iter_mut().enumerate() {
        design.groups.clear();
        design.elements.clear();
        design.elements.extend(sections(panel));
        let id = format!("Пластина {number}");
        project.art.skins.push(Skin {
            id: id.clone(),
            shape: Shape::Plate(PlateSkin {
                radius: 6.0,
                border: paint(border(number)),
                border_width: 2.0,
                ..PlateSkin::default()
            }),
        });
        for (index, image) in catalog::frame(panel).images.iter().enumerate() {
            let shade = 60 + index as u8 * 40;
            let picture = Picture {
                skin: Some(id.clone()),
                face: Some(paint([30, shade, 200 - shade])),
                ..Picture::default()
            };
            project.art.images.insert(image.name.into(), picture);
        }
    }
    project
}

pub fn check(lab: &Lab, report: &mut Report) -> Outcome<()> {
    let project = project();
    let plan = Plan::new(&project);
    prepare(lab)?;
    report.warnings("пластины", &lab.apply(&bundle::theme(&project)?)?);
    for scale in Scale::ALL {
        let picture = show(lab, scale, "plates")?;
        let positions = lab.positions()?;
        let sprites = plan.sprites(scale)?;
        for (number, panel) in Panel::ALL.into_iter().enumerate() {
            let title = format!("{} {} %", panel.prefix(), scale.percent());
            let Some(all) = picture.find(|pixel| pixel == border(number)) else {
                report.check(&title, Some("панель не найдена на снимке".into()));
                continue;
            };
            for (index, (area, flags)) in places(panel, all, &positions).into_iter().enumerate() {
                if area.bottom > all.bottom {
                    continue;
                }
                // Фон вложенного трека лежит во всю ширину, но слева его закрывает
                // отступ папки.
                let indent = match panel {
                    Panel::Track => area.left - all.left,
                    _ => 0.0,
                } as u32;
                let width = (area.right - area.left) as u32;
                let height = (area.bottom - area.top) as u32;
                let wrong = options(panel, flags).into_iter().map(|flags| {
                    let image = Gallery::frame(panel, &flags.into_iter().collect());
                    let frame = sprites[image].frame(0, indent + width, height);
                    let frame = crop_imm(&frame, indent, 0, width, height).to_image();
                    Mistakes::new(&frame, area, &picture, TOLERANCE)
                });
                let problem = wrong.min().and_then(Mistakes::problem);
                report.check(&format!("{title} №{}", index + 1), problem);
            }
        }
    }
    Ok(())
}
