//! Пробные элементы: каждый проверяет одно правило языка.

/// Номер цвета фона панели: по нему на снимке находится сама панель.
pub const PANEL: usize = 200;

/// Базовый размер панели в теме. Ширина намеренно отличается от настоящей,
/// чтобы проверялась привязка краёв.
const BASE: (u32, u32) = (301, 119);

pub struct Probe {
    pub name: &'static str,
    /// Команды `set` для элемента; `ITEM` заменяется его именем.
    lines: &'static str,
}

impl Probe {
    pub const ALL: [Self; 27] = [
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

    pub fn element(&self) -> String {
        let index = Self::ALL.iter().position(|probe| probe.name == self.name);
        element(index.unwrap_or(PANEL))
    }
}

fn element(index: usize) -> String {
    format!("tcp.custom.probe{index}")
}

/// Цвет элемента: у каждого номера свой, среди цветов REAPER не встречается.
pub fn color(index: usize) -> [u8; 3] {
    let index = index as u8;
    [255 - index, 3, index.wrapping_mul(29).wrapping_add(17)]
}

/// Тема, в которой на панели трека есть только пробы.
pub fn theme_source() -> String {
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
