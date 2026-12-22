//! ReaForge: окно редактора тем REAPER.
//!
//! ```sh
//! cargo run -p editor                            # стартовый шаблон
//! cargo run -p editor -- "Моя тема.reaforge.json"  # свой проект
//! ```

// В готовой программе рядом с окном не нужна консоль.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod apply;
mod buttons;
mod canvas;
mod colors;
mod document;
mod drag;
mod editor;
mod fields;
mod files;
mod find;
mod font;
mod fonts;
mod glyph;
mod icon;
mod input;
mod inspector;
mod keys;
mod layers;
mod look;
mod looks;
mod menu;
mod messages;
mod meter;
mod midi;
mod midi_list;
mod mock;
mod more;
mod mouse;
mod names;
mod paint;
mod picker;
mod property;
mod quick;
mod rules;
mod scene;
mod score;
mod settings;
mod setup;
mod shape;
mod show;
mod side;
mod signs;
mod skins;
mod snapshot;
mod sources;
mod staff;
mod stage;
mod stand;
mod starter;
mod subject;
mod swap;
mod text;
mod theme;
mod tint;
mod tools;
mod top;
mod unseen;
mod whole;

use dioxus::desktop::tao::window::Icon;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

/// Цвет окна до загрузки стилей, чтобы оно не мигало белым.
const BACKGROUND: (u8, u8, u8, u8) = (0x17, 0x18, 0x1b, 0xff);
const SIZE: LogicalSize<f64> = LogicalSize::new(1360.0, 820.0);
const MIN_SIZE: LogicalSize<f64> = LogicalSize::new(1080.0, 600.0);
/// Значок окна: точки рисует `build.rs`.
const ICON: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba"));
const ICON_SIZE: &str = env!("ICON_SIZE");
/// Папка движка страниц внутри папки данных. Установщик удаляет только её:
/// настройки и заготовки остаются.
const BROWSER: &str = "webview";

fn icon() -> Option<Icon> {
    let side = ICON_SIZE.parse().ok()?;
    Icon::from_rgba(ICON.to_vec(), side, side).ok()
}

fn main() {
    let window = WindowBuilder::new()
        .with_title("ReaForge")
        .with_window_icon(icon())
        .with_inner_size(SIZE)
        .with_min_inner_size(MIN_SIZE)
        .with_always_on_top(false);
    let styles = format!(
        "<style>{}{}</style>",
        preview::STYLE,
        include_str!("app.css")
    );
    let config = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_background_color(BACKGROUND)
        .with_data_directory(settings::folder().join(BROWSER))
        .with_custom_head(styles);
    LaunchBuilder::new().with_cfg(config).launch(app::App);
}
