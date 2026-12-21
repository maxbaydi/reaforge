//! Встроенные знаки: линии на сетке 16×16.

use project::Icon;

/// Сторона сетки, на которой нарисованы знаки.
pub(crate) const GRID: f32 = 16.0;

/// Содержимое знака в SVG. Линии и заливка берут цвет из `currentColor`.
/// Встроенный знак отдельным рисунком: линиями нынешнего цвета.
pub fn icon_svg(icon: Icon) -> String {
    format!(
        "<svg viewBox=\"0 0 {GRID} {GRID}\" fill=\"none\" stroke=\"currentColor\" \
         stroke-width=\"1.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
        shape(icon)
    )
}

pub(crate) fn shape(icon: Icon) -> &'static str {
    match icon {
        Icon::Mute => r#"<path d="M4 12.8V3.2l4 6 4-6v9.6"/>"#,
        Icon::Solo => {
            r#"<path d="M11.4 5.2C11 3.9 9.7 3.2 8 3.2c-2 0-3.4 1-3.4 2.5 0 3.2 7 1.5 7 4.7 0 1.5-1.5 2.4-3.6 2.4-1.9 0-3.3-.8-3.7-2.1"/>"#
        }
        Icon::SoloSafe => {
            r#"<circle cx="8" cy="8" r="6"/><path d="M10 6.4C9.800 5.700 9 5.300 8 5.300 6.800 5.300 6 5.800 6 6.600 6 8.500 10.100 7.500 10.100 9.400 10.100 10.200 9.200 10.700 8 10.700 6.900 10.700 6 10.300 5.800 9.500"/>"#
        }
        Icon::Record => r#"<circle cx="8" cy="8" r="4" fill="currentColor"/>"#,
        Icon::RecordAuto => {
            r#"<circle cx="8" cy="8" r="2" fill="currentColor"/><circle cx="8" cy="8" r="5.6"/>"#
        }
        Icon::RecordItem => {
            r#"<circle cx="8" cy="8" r="2" fill="currentColor"/><path d="M5 2.800H2.800v10.400H5M11 2.800h2.200v10.400H11"/>"#
        }
        Icon::RecordLoop => {
            r#"<circle cx="8" cy="8" r="1.600" fill="currentColor"/><path d="M13.200 8A5.200 5.200 0 1 1 11.200 3.900M11.800 1.800v2.600H9.200"/>"#
        }
        Icon::NoRecord => {
            r#"<circle cx="8" cy="8" r="4.600"/><path d="M4.800 11.200 11.200 4.800"/>"#
        }
        Icon::Input => {
            r#"<path d="M2.200 8h7.600M7 5.200 9.800 8 7 10.800M9.800 2.800h3.700v10.400H9.800"/>"#
        }
        Icon::Output => {
            r#"<path d="M6.200 2.800H2.500v10.400h3.700M6 8h7.800M11 5.200 13.800 8 11 10.800"/>"#
        }
        Icon::Speaker => {
            r#"<path d="M2.600 6.300h2.200L8 3.500v9L4.800 9.700H2.600z" fill="currentColor"/><path d="M10.600 5.700a3.200 3.200 0 0 1 0 4.600M12.600 3.800a6 6 0 0 1 0 8.400"/>"#
        }
        Icon::SpeakerAuto => {
            r#"<path d="M1.800 6.300H4L7.200 3.500v9L4 9.700H1.800z" fill="currentColor"/><path d="M9.600 11.200 11.900 4.800l2.300 6.400M10.400 9.200h3"/>"#
        }
        Icon::Phase => r#"<circle cx="8" cy="8" r="4.600"/><path d="M3.200 13.200 12.800 2.800"/>"#,
        Icon::Effects => {
            r#"<path d="M2.600 12.600V3.400h4.400M2.600 7.800h3.600M8.600 3.400l5 9.200M13.600 3.400l-5 9.200"/>"#
        }
        Icon::InputEffects => {
            r#"<path d="M1.800 3.400v9.200M4.800 12.600V3.400h3.400M4.800 7.800h2.800M9.800 3.400l4.400 9.200M14.200 3.400l-4.400 9.200"/>"#
        }
        Icon::Power => r#"<path d="M8 2.200v5.400M4.900 4.400a5 5 0 1 0 6.200 0"/>"#,
        Icon::Route => {
            r#"<path d="M5.400 7.200 10.800 4.600M5.400 8.800l5.400 2.600"/><g fill="currentColor"><circle cx="4" cy="8" r="1.300"/><circle cx="12" cy="4" r="1.300"/><circle cx="12" cy="12" r="1.300"/></g>"#
        }
        Icon::Send => r#"<path d="M2.600 8h10.200M9 4.200 12.800 8 9 11.800"/>"#,
        Icon::Receive => r#"<path d="M13.400 8H3.200M7 4.200 3.200 8 7 11.800"/>"#,
        Icon::SendReceive => {
            r#"<path d="M2.600 5h10.200M10.200 2.400 12.800 5l-2.600 2.600M13.400 11H3.200M5.800 8.400 3.200 11l2.600 2.600"/>"#
        }
        Icon::Envelope => {
            r#"<path d="M2.200 12.200 6 6.200l4.200 3.600 3.600-6"/><g fill="currentColor"><circle cx="6" cy="6.200" r="1.100"/><circle cx="10.200" cy="9.800" r="1.100"/></g>"#
        }
        Icon::Read => {
            r#"<path d="M5 12.800V3.200h3.400a2.700 2.700 0 0 1 0 5.400H5M8.600 8.800l2.800 4"/>"#
        }
        Icon::Touch => r#"<path d="M3.800 3.200h8.400M8 3.200v9.600"/>"#,
        Icon::Write => r#"<path d="M2.600 3.200 5 12.800l3-7.400 3 7.400 2.400-9.600"/>"#,
        Icon::Latch => r#"<path d="M5.400 3.200v9.600h5.400"/>"#,
        Icon::Preview => r#"<path d="M5.400 12.800V3.200h3.400a2.800 2.800 0 0 1 0 5.600H5.400"/>"#,
        Icon::Mono => r#"<circle cx="8" cy="8" r="4.400"/>"#,
        Icon::Stereo => {
            r#"<circle cx="5.900" cy="8" r="3.700"/><circle cx="10.100" cy="8" r="3.700"/>"#
        }
        Icon::FolderOpen => r#"<path d="M3.800 6 8 10.200 12.200 6"/>"#,
        Icon::FolderClosed => r#"<path d="M6 3.800 10.200 8 6 12.200"/>"#,
        Icon::FolderEnd => r#"<path d="M4 3.600v6.600h7.800M9 7.400l2.800 2.800L9 13"/>"#,
        Icon::RowsFull => r#"<path d="M3 4h10M3 8h10M3 12h10"/>"#,
        Icon::RowsSmall => r#"<path d="M3 6h10M3 10h10"/>"#,
        Icon::RowsTiny => r#"<path d="M3 8h10"/>"#,
        Icon::Menu => {
            r#"<g fill="currentColor"><circle cx="3.400" cy="8" r=".8"/><circle cx="8" cy="8" r=".8"/><circle cx="12.600" cy="8" r=".8"/></g>"#
        }
        Icon::Close => r#"<path d="M4 4l8 8M12 4l-8 8"/>"#,
        Icon::Learn => {
            r#"<circle cx="8" cy="8" r="5.400"/><g fill="currentColor"><circle cx="5.400" cy="7.400" r=".5"/><circle cx="8" cy="5.400" r=".5"/><circle cx="10.600" cy="7.400" r=".5"/></g>"#
        }
        Icon::Wave => r#"<path d="M1.800 8c1.600-5.200 4.400-5.200 6.200 0s4.600 5.200 6.200 0"/>"#,
        Icon::Home => {
            r#"<path d="M3.600 3.400v9.200"/><path d="M12.400 3.400 6.200 8l6.200 4.600z" fill="currentColor"/>"#
        }
        Icon::End => {
            r#"<path d="M12.400 3.400v9.200"/><path d="M3.600 3.400 9.800 8l-6.200 4.600z" fill="currentColor"/>"#
        }
        Icon::Stop => r#"<rect x="4" y="4" width="8" height="8" fill="currentColor"/>"#,
        Icon::Play => r#"<path d="M4.800 3.200 12.400 8l-7.600 4.800z" fill="currentColor"/>"#,
        Icon::PlaySync => {
            r#"<circle cx="8" cy="8" r="6.200"/><path d="M6.600 5.600 10.400 8l-3.800 2.400z" fill="currentColor"/>"#
        }
        Icon::Pause => {
            r#"<path d="M4.600 3.800h1.600v8.400H4.600zM9.800 3.800h1.600v8.400H9.800z" fill="currentColor"/>"#
        }
        Icon::Repeat => {
            r#"<path d="M2.800 7.600V7A2.800 2.800 0 0 1 5.600 4.200h7M10.400 2l2.200 2.200-2.200 2.200M13.200 8.400V9a2.800 2.800 0 0 1-2.800 2.800h-7M5.600 9.600l-2.200 2.200L5.600 14"/>"#
        }
        Icon::Beat => {
            r#"<ellipse cx="6" cy="11.800" rx="2" ry="1.500" fill="currentColor"/><path d="M8.200 11.800V2.800l3.800 2.400"/>"#
        }
        Icon::Clock => r#"<circle cx="8" cy="8" r="5.600"/><path d="M8 4.600V8l2.400 1.800"/>"#,
        Icon::Star => {
            r#"<path d="M8 2.600l1.700 3.500 3.800.5-2.800 2.600.7 3.800L8 11.200 4.600 13l.7-3.800-2.800-2.600 3.800-.5z"/>"#
        }
        Icon::New => {
            r#"<path d="M4 2.6h5.200L12.400 6v7.400H4zM9 2.800V6.200h3.200M8.200 7.800v3.600M6.400 9.600H10"/>"#
        }
        Icon::Open => {
            r#"<path d="M2.200 12.600V3.800h4l1.400 1.700h5.200v1.700M2.200 12.600 4.200 7.200h10l-2 5.400z"/>"#
        }
        Icon::Save => r#"<path d="M3 3h8.200L13 4.800V13H3zM5.200 3v3.200h4.800V3M5 13V9h6v4"/>"#,
        Icon::Settings => {
            r#"<path d="M2.600 4.600h5.800M11.800 4.600h1.600M2.600 11.400h1.600M7.600 11.400h5.800"/><circle cx="10.100" cy="4.600" r="1.700"/><circle cx="5.900" cy="11.400" r="1.700"/>"#
        }
        Icon::Undo => {
            r#"<path d="M5.600 3.200 2.600 6.200l3 3M2.800 6.200h6.400a3.400 3.400 0 0 1 0 6.800H6"/>"#
        }
        Icon::Redo => {
            r#"<path d="M10.400 3.200l3 3-3 3M13.200 6.200H6.800a3.400 3.400 0 0 0 0 6.800H10"/>"#
        }
        Icon::Revert => {
            r#"<path d="M3 8a5 5 0 1 0 1.600-3.700M4.400 2v2.600H7M8 5.400V8l1.900 1.200"/>"#
        }
        Icon::Metronome => {
            r#"<path d="M6 2.800h4l2.200 10.400H3.800zM8 10.400l4.400-6.200M4.600 10.400h6.800"/>"#
        }
        Icon::Crossfade => r#"<path d="M2 4c5 0 7 8 12 8M2 12c5 0 7-8 12-8"/>"#,
        Icon::Group => {
            r#"<path d="M6.800 9.200a2.600 2.600 0 0 0 3.700 0l2.200-2.200a2.600 2.600 0 0 0-3.700-3.700l-.9.9M9.200 6.800a2.600 2.600 0 0 0-3.700 0L3.300 9a2.600 2.600 0 0 0 3.700 3.700l.9-.9"/>"#
        }
        Icon::Ripple => r#"<path d="M2.400 5.400h5v5.200h-5zM10 5.400h3.600v5.200H10"/>"#,
        Icon::RippleOne => {
            r#"<path d="M2.200 5.400h4v5.200h-4zM8 8h5.600M11 5.200 13.800 8 11 10.800"/>"#
        }
        Icon::RippleAll => {
            r#"<path d="M2.200 3h3.600v3.600H2.200zM2.200 9.400h3.600V13H2.200zM8 8h5.600M11 5.200 13.800 8 11 10.800"/>"#
        }
        Icon::MoveEnvelopes => {
            r#"<path d="M2.400 3h11.200v4.400H2.400M2.400 13 6 10l3.800 2 3.800-2.600"/><g fill="currentColor"><circle cx="6" cy="10" r=".9"/><circle cx="9.800" cy="12" r=".9"/></g>"#
        }
        Icon::Grid => {
            r#"<path d="M2.800 2.800h10.400v10.400H2.800zM6.300 2.800v10.400M9.700 2.800v10.400M2.800 6.300h10.400M2.800 9.700h10.400"/>"#
        }
        Icon::Snap => {
            r#"<path d="M3.400 3h2.800v5a1.800 1.800 0 0 0 3.600 0V3h2.800v5.200a4.600 4.600 0 0 1-9.200 0zM3.400 5.400h2.800M9.800 5.400h2.800"/>"#
        }
        Icon::SnapRelative => {
            r#"<path d="M5.400 2.800h2v3.800a1.300 1.300 0 0 0 2.600 0V2.800h2v4a3.300 3.300 0 0 1-6.600 0zM2.600 13.200h10.800M4.600 11.600 3 13.200l1.600 1.600M11.400 11.600l1.600 1.600-1.600 1.600"/>"#
        }
        Icon::Lock => {
            r#"<path d="M3.600 7.200h8.800v6H3.600zM5.400 7V5.200a2.600 2.600 0 0 1 5.200 0V7"/>"#
        }
        Icon::Unlock => {
            r#"<path d="M3.600 7.200h8.800v6H3.600zM5.400 7V4.600a2.600 2.600 0 0 1 5-1"/>"#
        }
        Icon::Dock => {
            r#"<path d="M2.600 3h10.800v10H2.600z"/><path d="M4.200 9.400h7.600v2H4.200z" fill="currentColor"/>"#
        }
        Icon::Filter => r#"<path d="M2.600 3.200h10.800L9.400 8.200v4.600L6.600 11.200v-3z"/>"#,
        Icon::Quantize => {
            r#"<path d="M3.600 2.800v10.400M8 2.800v10.400M12.400 2.800v10.400"/><path d="M3.600 4.200h3v2h-3zM8 9.200h3v2H8z" fill="currentColor"/>"#
        }
        Icon::Replace => {
            r#"<path d="M2.600 3h5v4h-5zM8.400 9h5v4h-5zM10 4.800h2.600v2.400M6 11.200H3.400V8.800"/>"#
        }
        Icon::ItemSelect => {
            r#"<path d="M2.400 4h11.200v8H2.400z" stroke-dasharray="2 1.800"/><path d="M5 6.600h6v2.800H5z" fill="currentColor"/>"#
        }
        Icon::TrackSelect => {
            r#"<path d="M2.400 3.200h11.200v3H2.400zM2.400 9.800h11.200v3H2.400z"/><path d="M3.800 10.800h3.400v1H3.800z" fill="currentColor"/>"#
        }
        Icon::PianoRoll => {
            r#"<path d="M2.400 3h11.200v10H2.400zM5.400 3v10"/><path d="M7 5h3.400v1H7zM9.400 7.600h3v1h-3zM7.600 10.200h2.600v1H7.600z" fill="currentColor"/>"#
        }
        Icon::NamedNotes => {
            r#"<path d="M2.600 4h4M2.600 8h4M2.600 12h4"/><path d="M8.600 3.400h4.800v1.200H8.600zM10.600 7.400h2.800v1.200h-2.800zM8.600 11.400h3.400v1.200H8.600z" fill="currentColor"/>"#
        }
        Icon::EventList => {
            r#"<path d="M5.400 4h8M5.400 8h8M5.400 12h8"/><g fill="currentColor"><circle cx="2.900" cy="4" r=".6"/><circle cx="2.900" cy="8" r=".6"/><circle cx="2.900" cy="12" r=".6"/></g>"#
        }
        Icon::Notation => {
            r#"<path d="M1.800 5h12.400M1.800 8h12.400M1.800 11h12.400M9.200 9.400V2.800"/><ellipse cx="7.500" cy="9.600" rx="1.700" ry="1.300" fill="currentColor"/>"#
        }
        Icon::Step => r#"<path d="M2.400 12.800h3.400V9.400h3.400V6h3.400V2.800"/>"#,
        Icon::Note => {
            r#"<path d="M3.400 2.800h9.200v6.800L9.400 13h-6zM9.200 13V9.600h3.400M5.600 5.600h4.800M5.600 8h2.600"/>"#
        }
        Icon::Pool => r#"<path d="M2.600 2.800h7v7h-7zM6.400 11.800v1.400h7v-7H12"/>"#,
        Icon::Take => r#"<path d="M2.400 3h11.200v3.800H2.400zM2.400 9.200h11.200V13H2.400z"/>"#,
        Icon::Up => r#"<path d="M3.800 10 8 5.800l4.200 4.200"/>"#,
        Icon::Down => r#"<path d="M3.800 6 8 10.200 12.200 6"/>"#,
        Icon::Left => r#"<path d="M10 3.800 5.800 8l4.200 4.200"/>"#,
        Icon::Right => r#"<path d="M6 3.800 10.200 8 6 12.200"/>"#,
        Icon::Refresh => r#"<path d="M13 8a5 5 0 1 1-1.600-3.700M11.600 2v2.600H9"/>"#,
        Icon::Visible => {
            r#"<path d="M1.800 8S4 4 8 4s6.200 4 6.200 4S12 12 8 12 1.800 8 1.800 8z"/><circle cx="8" cy="8" r="1.700" fill="currentColor"/>"#
        }
        Icon::Hidden => {
            r#"<path d="M1.800 8S4 4 8 4s6.200 4 6.200 4S12 12 8 12 1.800 8 1.800 8zM3 13 13 3"/>"#
        }
        Icon::Target => {
            r#"<circle cx="8" cy="8" r="4.200"/><path d="M8 1.800v3M8 11.200v3M1.800 8h3M11.200 8h3"/>"#
        }
        Icon::Remove => {
            r#"<path d="M3 4.400h10M6.200 4.200V2.800h3.600v1.400M4.200 4.600l.7 8.600h6.200l.7-8.600M6.800 7v3.800M9.200 7v3.800"/>"#
        }
    }
}
