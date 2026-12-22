// Рецепт показательной темы «Атриум»: что нажать в окне, чтобы получить её из
// стартового шаблона.

/** Цвета палитры: название в окне и значение. */
const PALETTE = {
  Основа: "#191a1d",
  Панель: "#303237",
  "Панель выше": "#393c42",
  "Панель ниже": "#26282c",
  Выделение: "#434d5d",
  Линии: "#141518",
  Поля: "#111214",
  Кнопки: "#4c5058",
  Текст: "#dde0e6",
  "Тихий текст": "#979ca7",
  Акцент: "#62aefc",
  Мьют: "#f0a04b",
  Соло: "#f2d25c",
  Запись: "#ee5a5f",
  Мониторинг: "#46c2ae",
  Эффекты: "#5f96d8",
  Автоматизация: "#79c37e",
  "Индикатор: тихо": "#4cc87b",
  "Индикатор: средне": "#efc64a",
  "Индикатор: громко": "#ee5a5f",
};

const SIZES = { "Высота трека: малая": 26, "Высота трека: средняя": 52, "Высота трека: полная": 76 };

/** Общие виды шаблона: что поменять в каждом. */
const LOOKS = {
  Кнопка: { Скругление: 4.5, Объём: 0.3, Тень: 0.8, "Размер иконки": 0.58, "Толщина линий": 1.5 },
  Транспорт: { Скругление: 7, Объём: 0.3, Тень: 1.2, "Размер иконки": 0.44 },
  Фейдер: {
    "Ширина жёлоба": 5,
    Движок: "Текст",
    "Ширина движка": 0.66,
    "Вытянутость движка": 1.8,
    Скругление: 3.5,
    Объём: 0.55,
    Тень: 2.4,
  },
  Ручка: { "Толщина дуги": 2.6, Объём: 0.55, "Толщина указателя": 2 },
  Индикатор: {
    "Плавный переход": true,
    "Начало средней зоны": 0.72,
    "Начало громкой зоны": 0.93,
    "Яркость погасшей части": 0.1,
  },
  Строка: { Скругление: 4, Промежуток: 2 },
  Панель: { Объём: 0.22 },
};

/** Круглый движок громкости на треке: отдельный вид от общего фейдера. */
const SLIDER = {
  "Ширина жёлоба": 6,
  "Ширина движка": 0.8,
  "Вытянутость движка": 1,
  Скругление: 10,
  Объём: 0.4,
  Тень: 2,
};

const WIDE = { Ширина: 22 };
const PLAIN = { Ширина: 34, Высота: 30 };
const AROUND = "Панель выше";

/** Свойства элементов и групп по панелям. Пустое имя — сама панель. */
const PANELS = {
  Треки: {
    "custom.stripe": { Ширина: 6 },
    Строки: { X: 12, Ширина: 280, Промежуток: 4 },
    Название: { Промежуток: 3 },
    recarm: WIDE,
    mute: WIDE,
    solo: WIDE,
    fx: { Ширина: 26 },
    meter: { X: 298, Y: 2, Ширина: 18, Высота: 68 },
  },
  Микшер: {
    Полоса: { Y: 5, Промежуток: 5 },
    label: { Высота: 22, Фон: ["Кнопки", 0.5] },
    trackidx: { Высота: 13 },
    "volume.label": { "Растянуть поперёк": false, Ширина: 56, Высота: 18 },
    volume: { Ширина: 34 },
    mute: { Ширина: 24 },
    solo: { Ширина: 24 },
    recarm: { Ширина: 24 },
    "custom.stripe": { Y: 397, Высота: 3 },
  },
  "Мастер в треках": {
    Строки: { X: 12, Ширина: 274, Промежуток: 4 },
    Название: { Промежуток: 3 },
    mono: WIDE,
    mute: WIDE,
    solo: WIDE,
    fx: { Ширина: 26 },
    meter: { X: 290, Ширина: 26 },
  },
  "Мастер в микшере": {
    "": { "Базовая ширина": 116, "Наименьшая ширина": 116 },
    Полоса: { Ширина: 108 },
    "custom.divider": { X: 114 },
    "volume.label": { "Растянуть поперёк": false, Ширина: 64, Высота: 18 },
    volume: { Ширина: 36 },
    meter: { Ширина: 46 },
  },
  Транспорт: {
    "": { "Базовая высота": 50, "Наименьшая высота": 50, "Высота в доке": 50 },
    Лента: { Высота: 46 },
    rew: PLAIN,
    fwd: PLAIN,
    stop: PLAIN,
    play: PLAIN,
    pause: PLAIN,
    rec: PLAIN,
    repeat: PLAIN,
    status: { Ширина: 256, Высота: 34, Фон: AROUND },
    "bpm.edit": { Ширина: 64, Высота: 28, Фон: AROUND },
    sel: { Высота: 28, Фон: AROUND },
    rate: { Высота: 34 },
  },
};

/** Каким картинкам дать готовый вид. */
const WORN = [
  ["Транспорт", "bpm.edit", "Экран"],
  ["Транспорт", "sel", "Экран"],
  ["Микшер", "volume.label", "Экран"],
  ["Микшер", "extmixer.position", "Экран"],
  ["Мастер в микшере", "volume.label", "Экран"],
  ["Мастер в микшере", "extmixer.position", "Экран"],
  ["Огибающие", "fader", "Ползунок"],
];

/**
 * Правила шаблона «на узкой панели скрыть»: элементы стали крупнее, поэтому
 * уступать место они начинают раньше. Прежняя ширина и новая.
 */
const NARROWER = {
  Транспорт: {
    sel: [1010, 1095],
    "rate.fader": [820, 905],
    rate: [760, 845],
    automode: [710, 795],
    "bpm.tap": [660, 745],
    timebase: [610, 695],
    curtimesig: [580, 665],
    rew: [530, 615],
    fwd: [530, 615],
    pause: [470, 545],
    status: [450, 520],
  },
  "Мастер в треках": { mono: [160, 200] },
};

const CLIPS = ["col_mi_bg", "col_mi_bg2"];

/** Собирает тему в открытом окне. */
export async function build(page) {
  const inspector = page.locator(".inspector");
  const button = (name) => page.getByRole("button", { name, exact: true });
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const field = (name) => inspector.getByLabel(name, { exact: true });
  /** Панель без выделения: щелчок по её имени снимает его. */
  const panels = page.getByRole("navigation", { name: "Панели" });
  const panel = (name) => panels.getByRole("button", { name, exact: true }).click();
  const layer = async (id) => {
    await page.locator(`.layers [data-layer="${id}"]`).click();
  };

  /** Цвет палитры, если нужно — с непрозрачностью от 0 до 1. */
  const paint = async (name, value, place = inspector) => {
    const [color, opacity] = [value].flat();
    const swatch = place.getByRole("button", { name, exact: true }).first();
    await swatch.click();
    const colors = place.locator(".colors");
    await colors.getByRole("button", { name: color, exact: true }).click();
    if (opacity !== undefined) {
      const percent = String(Math.round(opacity * 100));
      await colors.getByLabel("Непрозрачность", { exact: true }).fill(percent);
    }
    await swatch.click();
    await colors.waitFor({ state: "detached" });
  };
  const set = async (name, value) => {
    if (typeof value === "boolean") return field(name).setChecked(value);
    if (typeof value === "number") return field(name).fill(String(value));
    return paint(name, value);
  };
  const setAll = async (values) => {
    for (const [name, value] of Object.entries(values)) await set(name, value);
  };
  const rename = async (name) => {
    await field("Имя вида").fill(name);
    await field("Имя вида").press("Enter");
    await inspector.getByRole("heading", { name: `Вид «${name}»` }).waitFor();
  };
  const look = async (where, id) => {
    await panel(where);
    await layer(id);
    await tab("Вид");
  };

  await page.getByLabel("Имя темы").fill("Атриум");
  await tab("Тема");
  await setAll(SIZES);
  for (const [name, color] of Object.entries(PALETTE)) await field(name).fill(color);

  await tab("Вид");
  await panel("Треки");
  await tab("Вид");
  const looks = inspector.locator("section", { hasText: "Виды темы" });
  for (const [name, values] of Object.entries(LOOKS)) {
    await looks.getByRole("button", { name, exact: true }).click();
    await inspector.getByRole("heading", { name: `Вид «${name}»` }).waitFor();
    await setAll(values);
  }

  await look("Транспорт", "status");
  await button("Добавить фон со скруглением").click();
  await button("Экран").click();
  await rename("Экран");
  await look("Треки", "volume");
  await button("Только здесь").click();
  await rename("Ползунок");
  await setAll(SLIDER);
  for (const [where, id, name] of WORN) {
    await look(where, id);
    await field("Вид").selectOption({ label: name });
    if (id !== "extmixer.position") continue;
    await button("Выделено").click();
    await paint("Свой цвет фона", "Поля");
  }

  for (const [where, items] of Object.entries(PANELS)) {
    await panel(where);
    await tab("Свойства");
    for (const [id, values] of Object.entries(items)) {
      if (id) await layer(id);
      await setAll(values);
    }
  }

  // Имя в микшере залито цветом трека.
  await panel("Микшер");
  await layer("label");
  await button("Добавить правило").click();
  await field("Если").selectOption({ label: "Свой цвет" });
  await field("Состояние").selectOption({ label: "да" });
  await paint("Фон", ["Цвет трека", 0.56]);
  // В узком макете микшера значение громкости тоже уже.
  await tab("Показ");
  await button("Узкий").click();
  await layer("volume.label");
  await tab("Свойства");
  await set("Ширина", 48);
  await tab("Показ");
  await button("Основной").click();
  await tab("Свойства");
  for (const [where, items] of Object.entries(NARROWER)) {
    await panel(where);
    for (const [id, [before, after]] of Object.entries(items)) {
      await layer(id);
      await button(`ширина < ${before}`).click();
      await set("Число", after);
    }
  }

  await button("Клипы и цвета окон").click();
  for (const key of CLIPS) {
    await field("Найти цвет").fill(key);
    // Пока поиск не сработал, строка клипа называется иначе.
    await inspector.getByRole("heading", { name: "Клип", exact: true, level: 1 }).waitFor({ state: "hidden" });
    const row = inspector.locator(`[data-color=${key}]`);
    await paint((await row.locator(".swatch").getAttribute("aria-label")) ?? "", "Кнопки", row);
  }
}
