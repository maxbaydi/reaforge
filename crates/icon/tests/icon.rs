//! Значок во всех размерах и форматах.

use icon::{SIZES, ico, png, rgba};

#[test]
fn every_size_has_a_shape_on_a_clear_ground() {
    for side in SIZES {
        let points = rgba(side);
        assert_eq!(points.len() as u32, side * side * 4);
        let alpha = |x: u32, y: u32| points[((y * side + x) * 4 + 3) as usize];
        assert_eq!(alpha(0, 0), 0, "{side}: угол прозрачный");
        assert_eq!(alpha(side / 2, side / 2), 255, "{side}: середина закрашена");
    }
}

#[test]
fn picture_opens_in_its_size() {
    let image = image::load_from_memory(&png(256).unwrap()).unwrap();
    assert_eq!((image.width(), image.height()), (256, 256));
}

#[test]
fn windows_file_holds_every_size() {
    let file = ico().unwrap();
    // Заголовок `.ico`: тип 1 и число размеров, дальше записи по 16 байт.
    assert_eq!(&file[..6], [0, 0, 1, 0, SIZES.len() as u8, 0]);
    let sides = file[6..].chunks(16).take(SIZES.len()).map(|entry| entry[0]);
    // 256 в один байт не помещается и записывается нулём.
    assert_eq!(sides.collect::<Vec<_>>(), [16, 24, 32, 48, 64, 0]);
}
