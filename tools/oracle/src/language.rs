//! Правила языка WALTER: каждая проба — элемент панели трека, залитый своим
//! цветом, и на снимке он должен занять посчитанное место.

use bridge::ThemeFiles;
use theme_io::ColorFile;
use walter::{Area, Env, Program, place};

use crate::lab::{Lab, Outcome, Position, TRACKS, Track, visible};
use crate::picture::{Picture, Rgb};
use crate::report::Report;

const THEME_NAME: &str = "ReaForge Oracle";

/// Номер цвета фона панели: по нему на снимке находится сама панель.
const PANEL: usize = 200;

/// Проверенные состояния трека. Последний трек только занимает место.
const STATES: [Track; TRACKS] = [
    state(150, false, false),
    state(119, false, false),
    state(80, false, false),
    state(150, true, true),
    state(30, false, false),
];

const fn state(height: u32, selected: bool, armed: bool) -> Track {
    Track {
        height,
        selected,
        armed,
    }
}

/// Базовый размер панели в теме. Ширина намеренно отличается от настоящей,
/// чтобы проверялась привязка краёв.
const BASE: (u32, u32) = (301, 119);

struct Probe {
    name: &'static str,
    /// Команды `set` для элемента; `ITEM` заменяется его именем.
    lines: &'static str,
}

impl Probe {
    const ALL: [Self; 27] = [
        Self::new("место и размер", "set ITEM [4 2 20 8]"),
        Self::new("к правому краю", "set ITEM [270 2 20 8 1 0 1 0]"),
        Self::new("тянется по ширине", "set ITEM [30 2 100 8 0 0 1 0]"),
        Self::new("к нижнему краю", "set ITEM [300 108 20 8 0 1 0 1]"),
        Self::new("середина", "set ITEM [140 60 20 8 0.5 0.5 0.5 0.5]"),
        Self::new("порог высоты", "set ITEM h<100 [0] [4 14 20 8]"),
        Self::new(
            "вложенные условия",
            "set ITEM w>=200 h<100 [4 26 10 8] [4 26 30 8] [4 26 50 8]",
        ),
        Self::new(
            "выделенный трек",
            "set ITEM ?track_selected [40 14 40 8] [40 14 10 8]",
        ),
        Self::new(
            "запись включена",
            "set ITEM recarm==1 [90 14 40 8] [90 14 10 8]",
        ),
        Self::new(
            "скаляр во всех местах",
            "set k 6\nset ITEM + [40 26 14 2] k",
        ),
        Self::new(
            "имя в списке по месту",
            "set four [9 9 9 6]\nset ITEM [70 26 20 four]",
        ),
        Self::new(
            "список из одного числа",
            "set one [7]\nset ITEM + [100 26 13 7] [one one one one]",
        ),
        Self::new(
            "name@h",
            "set four [5 5 5 6]\nset ITEM + [130 26 20 2] four@h",
        ),
        Self::new("умножение по местам", "set ITEM * 2 [2 20 10 4]"),
        Self::new(
            "деление на ноль",
            "set zero 0\nset ITEM + [40 40 20 8] / [9 9 9 9] zero",
        ),
        Self::new("дробные координаты", "set ITEM [70.5 40.4 20.5 7.6]"),
        Self::new("половина и четверть", "set ITEM [100 40 10 8 0.25 0 0.5 0]"),
        Self::new("привязка больше единицы", "set ITEM [4 52 20 8 2 0 2 0]"),
        Self::new("привязка меньше нуля", "set ITEM [200 52 20 8 -1 0 -1 0]"),
        Self::new(
            "дробь и привязка",
            "set ITEM [210.3 40.5 10.3 7.5 0.5 0 0.5 0]",
        ),
        Self::new("место −5", "set ITEM [-5 64 20 3]"),
        Self::new("место −4.4", "set ITEM [-4.4 68 20 3]"),
        Self::new("место −4.5", "set ITEM [-4.5 72 20 3]"),
        Self::new("место −4.6", "set ITEM [-4.6 76 20 3]"),
        Self::new("место −0.4", "set ITEM [-0.4 60 20 3]"),
        Self::new("ширина 9.5", "set ITEM [230 64 9.5 3]"),
        Self::new(
            "ширина от привязок",
            "set ITEM [240 40.6 10 6.5 0.1 0 0.35 0]",
        ),
    ];

    const fn new(name: &'static str, lines: &'static str) -> Self {
        Self { name, lines }
    }

    fn element(&self) -> String {
        let index = Self::ALL.iter().position(|probe| probe.name == self.name);
        element(index.unwrap_or(PANEL))
    }
}

fn element(index: usize) -> String {
    format!("tcp.custom.probe{index}")
}

/// Цвет элемента: у каждого номера свой, среди цветов REAPER не встречается.
fn color(index: usize) -> Rgb {
    let index = index as u8;
    [255 - index, 3, index.wrapping_mul(29).wrapping_add(17)]
}

/// Тема, в которой на панели трека есть только пробы.
fn theme_source() -> String {
    let mut source = format!(
        "version 7.0\nuse_pngs 1\nwarnings all\ntcp_heights 4 25 54 64\n\
         clear tcp.*\nset tcp.size [{} {} 100 20]\n",
        BASE.0, BASE.1
    );
    for (index, probe) in Probe::ALL.iter().enumerate() {
        add(&mut source, index, probe.lines);
    }
    // Объявленное раньше REAPER рисует выше, поэтому фон идёт последним.
    add(&mut source, PANEL, "set ITEM [0 0 w h]");
    source
}

/// Элемент без картинки, залитый цветом: вторая четвёрка `.color` — фон.
fn add(source: &mut String, index: usize, lines: &str) {
    let name = element(index);
    let [r, g, b] = color(index);
    source.push_str(&format!(
        "custom {name}\n{}\nset {name}.color [0 0 0 0 {r} {g} {b} 255]\n",
        lines.replace("ITEM", &name)
    ));
}

pub fn check(lab: &Lab, report: &mut Report) -> Outcome<()> {
    let source = theme_source();
    let mut theme = ThemeFiles::new(THEME_NAME, ColorFile::new(THEME_NAME).to_text());
    theme.add("rtconfig.txt", source.as_str());
    report.warnings("пробы языка", &lab.apply(&theme)?);
    lab.set_tracks(&STATES)?;
    let program = Program::parse(&source);
    let (picture, _) = lab.capture("language")?;
    let column = picture
        .find(|pixel| pixel == color(PANEL))
        .ok_or("панели треков не найдены на снимке")?;
    let positions = lab.positions()?;
    for (track, position) in STATES.iter().zip(&positions).take(TRACKS - 1) {
        let top = column.top + position.tcp_y - positions[0].tcp_y;
        let panel = Area {
            top,
            bottom: top + position.tcp_height,
            ..column
        };
        compare(&program, track, position, panel, &picture, report);
    }
    Ok(())
}

fn compare(
    program: &Program,
    track: &Track,
    position: &Position,
    panel: Area,
    picture: &Picture,
    report: &mut Report,
) {
    let size = (panel.right - panel.left, position.tcp_height);
    let env = Env::reaper(size.0, size.1)
        .with("track_selected", f32::from(u8::from(track.selected)))
        .with("recarm", f32::from(u8::from(track.armed)));
    let output = program.evaluate(None, &env);
    let base = output
        .get("tcp.size")
        .map_or(size, |base| (base[0], base[1]));
    for (index, probe) in Probe::ALL.iter().enumerate() {
        let coords = output.get(&probe.element()).unwrap_or_default();
        let expected = visible(place(&coords, base, size), size);
        let found = picture.find_inside(Some(panel), |pixel| pixel == color(index));
        let place = format!("{} при {}×{}", probe.name, size.0, size.1);
        report.areas(&place, expected, found);
    }
}
