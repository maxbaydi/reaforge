//! Картинка из чужой темы REAPER становится своим рисунком.

use std::io::Cursor;

use image::ImageFormat;
use project::{Drawing, File, Project, Ready};
use theme_io::Sliced;

use crate::change_pictures;

#[derive(Debug, thiserror::Error)]
pub enum BorrowError {
    #[error("картинка не читается: {0}")]
    Unreadable(String),
}

/// Рисует картинку темы чужой картинкой: целиком, со всеми кадрами. Служебные
/// линии REAPER в рисунок не попадают — остаются края, которые они отмечали.
/// `source` — имя темы, из которой она взята: оно остаётся в имени файла.
/// `scale` — во сколько раз картинка крупнее обычной.
pub fn borrow(
    project: &mut Project,
    image: &str,
    source: &str,
    picture: &[u8],
    scale: f32,
) -> Result<(), BorrowError> {
    let unreadable = |error: image::ImageError| BorrowError::Unreadable(error.to_string());
    let decoded = image::load_from_memory(picture).map_err(unreadable)?;
    let Sliced {
        image: content,
        margins,
    } = Sliced::new(decoded.into_rgba8());
    let mut png = Cursor::new(Vec::new());
    content
        .write_to(&mut png, ImageFormat::Png)
        .map_err(unreadable)?;
    let file = File::new(png.into_inner());
    let drawing = Drawing {
        normal: project.art.add_file(&format!("{source} {image}.png"), file),
        ready: Some(Ready {
            scale,
            edges: [margins.left, margins.top, margins.right, margins.bottom],
        }),
        ..Drawing::default()
    };
    change_pictures(project, &[image.to_owned()], |picture| {
        picture.file = Some(drawing.clone());
    });
    Ok(())
}
