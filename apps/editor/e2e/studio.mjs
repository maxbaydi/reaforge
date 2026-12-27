// Рецепт темы «Студия»: что нажать в окне, чтобы получить её из стартового шаблона.
// Тёмная плоская тема со своими иконками и движками: рисунки лежат в `studio/`.
// Раскладка панелей — в `studio-panels.mjs`.
import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { chooseFile } from "./choose.mjs";
import { recipe } from "./recipe.mjs";
import { arrange } from "./studio-panels.mjs";

/** Папка со своими рисунками темы. */
const DRAWINGS = join(dirname(fileURLToPath(import.meta.url)), "studio");
/** Движки фейдеров микшера: остальные рисунки папки — иконки. */
const THUMBS = { Микшер: "fader.svg", "Мастер в микшере": "fader-master.svg" };
/** Поле панорамы микшера с клиньями к середине. */
const PAN_FIELD = "pan.svg";
const PICTURES = [...Object.values(THUMBS), PAN_FIELD];
const ICONS = readdirSync(DRAWINGS).filter((name) => !PICTURES.includes(name));

/** Шрифт, который REAPER носит с собой: тема написана им. */
export const FONT = "Inter";

/** Цвета палитры: название в окне и значение. */
const PALETTE = {
  Основа: "#2b2e33",
  Панель: "#35373b",
  "Панель выше": "#3d3f43",
  "Панель ниже": "#1e2021",
  Выделение: "#4a4d54",
  Линии: "#1b1d20",
  Поля: "#17191d",
  Кнопки: "#5a5f6b",
  Текст: "#e6e7ea",
  "Тихий текст": "#a3a6ad",
  // Яркие чистые цвета: на тёмной панели в цвет трека блёклые теряются.
  Акцент: "#2f7fe6",
  Мьют: "#f0483a",
  Соло: "#f7c518",
  Запись: "#ff3b47",
  Мониторинг: "#2f9bf4",
  Эффекты: "#2f7fe6",
  Автоматизация: "#35d68a",
  "Индикатор: тихо": "#46a6f0",
  "Индикатор: средне": "#46a6f0",
  "Индикатор: громко": "#ff4d5a",
};

/**
 * Подложка кнопок: тёмная полупрозрачная, как у образца. На панели в цвет трека
 * кнопки темнее панели и того же оттенка, на серой — чуть темнее серого.
 */
const PLATE = ["Панель ниже", 0.45];

/**
 * Общие виды шаблона: что поменять в каждом. Кнопки плоские, без рамки, объёма и
 * тени.
 */
const LOOKS = {
  Кнопка: {
    "Цвет кнопки": PLATE,
    Скругление: 4,
    "Размер иконки": 0.82,
    "Толщина рамки": 0,
    Объём: 0,
    Тень: 0,
  },
  Транспорт: {
    "Цвет кнопки": ["Кнопки", 0],
    Скругление: 3,
    "Размер иконки": 0.6,
    "Толщина рамки": 0,
    Объём: 0,
    Тень: 0,
    "Включённая светится целиком": false,
  },
  Ручка: { Указатель: "Акцент", "Толщина дуги": 2.5, "Толщина указателя": 2, Рамка: ["Кнопки", 0], Объём: 0 },
  // Строки эффектов и посылов — тёмные поля.
  Строка: { Включено: ["Панель ниже", 0.6], Пусто: ["Панель ниже", 0.3], Скругление: 3, Обход: ["Панель ниже", 0.3] },
  // Погасшая часть индикатора почти чёрная: синева на панели в цвет трека лишняя.
  // Мягкие сегменты и деления шкалы лежат поверх полос.
  Индикатор: {
    "Яркость погасшей части": 0.06,
    Сегменты: 4,
    "Просвет сегментов": 0.5,
    Деления: true,
    "Цвет делений": ["Яркий текст", 0.35],
  },
};

/** Движок без рамки, черты, объёма и тени. */
const PLAIN_THUMB = { Рамка: ["Линии", 0], Черта: ["Яркий текст", 0], Объём: 0, Тень: 0 };
/** Тёмное поле: вход записи, панорама, широкие кнопки микшера. */
const FIELD = ["Панель ниже", 0.55];
/** Тонкая тёмная рамка полей и блока кнопок микшера, как у образца. */
const FRAME = { Рамка: ["Линии", 0.8], "Толщина рамки": 1 };
/**
 * Ячейка блока «M S / запись / мониторинг» в микшере: почти в цвет полосы и в
 * тёмной рамке. Рамки соседних ячеек складываются в перегородки.
 */
const CELL_FRAME = { "Цвет кнопки": ["Панель ниже", 0.18], ...FRAME };
const LEFT = "Не скруглять слева";
const RIGHT = "Не скруглять справа";
const TOP = "Не скруглять сверху";
const BOTTOM = "Не скруглять снизу";
const flat = (...sides) => Object.fromEntries(sides.map((side) => [side, true]));
/** Имена видов фейдеров: у ряда «Панорама» своё имя, вид называется иначе. */
const BAR = "Полоса громкости";
const STRIP = "Фейдер микшера";
const THIN = "Тонкий фейдер";
const PAN = "Поле панорамы";

/**
 * Виды отдельных элементов: имя, чем вид отличается от общего, элемент, с которого
 * он начинается, и кто ещё его носит. Кнопки, сомкнутые в группу, у стыка с
 * соседом не скруглены и читаются как одна скруглённая плашка.
 */
const OWN_LOOKS = [
  // Громкость в микшере: под нарисованным движком светлая полоса до низа хода.
  [
    STRIP,
    { "Заливка до движка": true, "Цвет заливки": ["Яркий текст", 0.28], "Ширина заливки": 0.45 },
    ["Микшер", "volume"],
    [["Мастер в микшере", "volume"]],
  ],
  // Громкость трека — полоса во всю высоту, залитая светлым до уровня, без движка.
  [
    BAR,
    {
      Движок: "Текст",
      Жёлоб: ["Панель ниже", 0.6],
      Скругление: 2,
      "Ширина движка": 1,
      "Ширина жёлоба": 10,
      "Заливка до движка": true,
      "Цвет заливки": "Текст",
    },
    ["Треки", "volume"],
    [],
  ],
  // Тонкая полоса со светлым движком: скорость и огибающие.
  [
    THIN,
    { Движок: "Яркий текст", Жёлоб: ["Кнопки", 0.6], Скругление: 4, "Ширина движка": 0.8, "Ширина жёлоба": 4 },
    ["Транспорт", "rate.fader"],
    [["Огибающие", "fader"]],
  ],
  // Панорама — тёмное поле с тонкой чертой, а не ручка.
  [
    PAN,
    { Движок: "Мониторинг", Жёлоб: FIELD, Скругление: 2, "Ширина движка": 1, "Ширина жёлоба": 14 },
    ["Треки", "pan"],
    [
      ["Треки", "width"],
      ["Микшер", "pan"],
      ["Микшер", "width"],
    ],
  ],
  ["Кнопка слева", flat(RIGHT), ["Треки", "mute"], []],
  ["Кнопка в середине", flat(LEFT, RIGHT), ["Треки", "solo"], [["Треки", "recarm"]]],
  ["Кнопка справа", flat(LEFT), ["Треки", "recmon"], [["Мастер в треках", "mono"]]],
  ["Блок: слева сверху", { ...CELL_FRAME, ...flat(RIGHT, BOTTOM) }, ["Микшер", "mute"], []],
  ["Блок: справа сверху", { ...CELL_FRAME, ...flat(LEFT, BOTTOM) }, ["Микшер", "solo"], []],
  ["Блок: слева снизу", { ...CELL_FRAME, ...flat(RIGHT, TOP) }, ["Микшер", "recarm"], []],
  ["Блок: справа снизу", { ...CELL_FRAME, ...flat(LEFT, TOP) }, ["Микшер", "recmon"], []],
  ["Блок: снизу", { ...CELL_FRAME, ...flat(TOP) }, ["Мастер в микшере", "mono"], []],
  // Маршруты и автоматизация в микшере — поля во всю ширину полосы.
  [
    "Тёмная кнопка",
    { "Цвет кнопки": FIELD, ...FRAME },
    ["Микшер", "io"],
    [
      ["Микшер", "env"],
      ["Мастер в микшере", "io"],
    ],
  ],
];
/** Что у фейдеров из списка выше общее. */
const THUMBS_OF = {
  [BAR]: { ...PLAIN_THUMB, "Вытянутость движка": 0.2 },
  [THIN]: { ...PLAIN_THUMB, "Вытянутость движка": 2.2 },
  [PAN]: { ...PLAIN_THUMB, "Вытянутость движка": 0.15 },
};

/** Поле входа записи: тёмная скруглённая пластина под названием входа. */
const INPUT_LOOK = "Поле";
const INPUT = { "Цвет пластины": FIELD, Скругление: 3, ...FRAME, Объём: 0 };
/** Где есть вход записи: первый получает пластину, остальные её носят. */
const INPUTS = ["Треки", "Микшер"];

/**
 * Кнопка эффектов у трека с эффектами не загорается целиком: цветной остаётся
 * только иконка. Иначе синий квадрат горел бы на каждом треке.
 */
const EFFECTS = { "Свой цвет фона": PLATE, "Свой цвет иконки": "Акцент" };
/** Погашенные «запись» и «мониторинг» — серые значки, как у образца: цвет горит только у включённых. */
const QUIET = { "Свой цвет иконки": "Тихий текст" };
const QUIET_BUTTONS = [
  ["Треки", "recarm"],
  ["Треки", "recmon"],
  ["Микшер", "recarm"],
  ["Микшер", "recmon"],
];
const WITH_EFFECTS = ["Треки", "Микшер"];

/** Горящая кнопка воспроизведения. */
const PLAYING = "#a2f469";

/** Ширина поля времени: в шаблоне и в этой теме. Чем шире поле, тем крупнее время. */
const TEMPLATE_TIME = 220;
const TIME = 300;

/** Свойства элементов по панелям. */
const PANELS = {
  // Имя трека обычным начертанием, как у образца.
  Треки: { meter: { Ширина: 7 }, label: { Жирный: false } },
  Микшер: {
    meter: { Ширина: 10 },
    "volume.label": { "Цвет текста": "Яркий текст" },
    // Имя трека написано тёмным по его цвету.
    label: { "Цвет текста": "Панель ниже", Фон: "Цвет трека", Жирный: false },
  },
  "Мастер в треках": { meter: { Ширина: 9 } },
  "Мастер в микшере": { meter: { Ширина: 14 } },
  Транспорт: { status: { Ширина: TIME }, rate: { Высота: 34 } },
};

/**
 * Правила шаблона «на узкой панели скрыть» у транспорта: при какой ширине элемент
 * уступает место. Поле времени стало шире, поэтому уступают они раньше — ровно на
 * столько же.
 */
const NARROW = {
  sel: 1010,
  "rate.fader": 820,
  rate: 760,
  automode: 710,
  "bpm.tap": 660,
  timebase: 610,
  curtimesig: 580,
  rew: 530,
  fwd: 530,
  pause: 470,
  status: 450,
};

/**
 * Цвет трека в фоне панели, в процентах: сколько его у обычного трека, сколько у
 * выделенного и насколько панель под ним затемнена. Без затемнения цвет мешается
 * с серым и выходит блёклым; с ним панель тёмная и насыщенная, а выделенная —
 * яркая.
 */
const TINTS = { Треки: [30, 62, 60], Микшер: [32, 50, 62] };

/**
 * Фон панели огибающей по состояниям: чуть темнее трека, а выделенная — как трек
 * без цвета.
 */
const ENVELOPE_PANEL = { Обычное: "Основа", Выделено: "Панель" };

/**
 * Клип: скругление, тонкая тёмная рамка между соседними клипами. Клип остаётся
 * чистого цвета трека; выделенный — чуть светлее и в белой рамке.
 */
const CLIP = { Скругление: 4, "Толщина рамки": 1, "Осветление выделенного": 0.12 };
/**
 * Настройки самого REAPER, без которых окно не похоже на образец: у образца
 * сетка идёт под клипами сплошными линиями и следует за масштабом, название
 * стоит внутри клипа, кнопок на клипах нет, на линейке одни такты, транспорт —
 * внизу окна, а мастер — справа от полос.
 */
const REAPER_VIEW = {
  "Название клипа": "Внутри",
  "Кнопки на клипе": "Скрыть",
  "Сетка и клипы": "Под клипами",
  "Вид линий сетки": "Сплошные",
  "Густота сетки": "По масштабу",
  "Единицы линейки": "Только такты",
  "Вторая шкала линейки": "Нет",
  "Место транспорта": "Внизу окна",
  "Мастер в микшере": "Справа",
};

const WINDOW_COLORS = {
  // Редактор нот, как у образца: тёмные ряды, сетка чуть светлее рядов, такты заметнее.
  midi_trackbg1: "#272c33",
  midi_trackbg2: "#20242a",
  midi_trackbg_outer1: "#1f2328",
  midi_trackbg_outer2: "#1a1d22",
  midi_grid1: "#30363e",
  midi_grid3: "#3b424b",
  midi_grid2: "#515a65",
  midioct: "#454d57",
  col_mi_label_sel: "Яркий текст",
  // Огибающие спокойных цветов: REAPER заливает ими всю полосу под линией.
  col_env2: "Автоматизация",
  col_env1: "#6c9a7e",
  env_track_mute: "Мьют",
};

/** Полосы прокрутки: узкий ползунок без кнопок по краям. */
const SCROLL = { Ползунок: "Кнопки", Дорожка: "Основа", "Отступ от края": 5, Стрелки: false };
/**
 * Фоны вне панелей: какие картинки, имя вида и его настройки. Клавиши — светлые с
 * мягким объёмом, вкладки скруглены, тулбар светлеет кверху.
 */
const PLATES = [
  [["toolbar_bg"], "Фон тулбара", { "Цвет пластины": "Панель", Скругление: 0, "Толщина рамки": 0, Объём: 0.4 }],
  [
    ["tab_down", "tab_up"],
    "Вкладка",
    { "Цвет пластины": "Панель ниже", Скругление: 4, "Отступ от края": 1, "Толщина рамки": 0, Объём: 0 },
  ],
  [
    ["tab_down_sel", "tab_up_sel"],
    "Открытая вкладка",
    { "Цвет пластины": "Выделение", Скругление: 4, "Отступ от края": 1, "Толщина рамки": 0, Объём: 0.2 },
  ],
  [
    ["piano_white_key"],
    "Белая клавиша",
    { "Цвет пластины": "#d9dbdf", Скругление: 2, Рамка: "#7d828b", "Толщина рамки": 1, Объём: 0.3 },
  ],
  [
    ["piano_black_key"],
    "Чёрная клавиша",
    { "Цвет пластины": "#24272c", Скругление: 2, Рамка: "#101214", "Толщина рамки": 1, Объём: 0.7 },
  ],
];

const PRESSED = { piano_white_key_sel: "Белая клавиша", piano_black_key_sel: "Чёрная клавиша" };

/** Собирает тему в открытом окне. `pid` нужен системным окнам выбора файла. */
export async function build({ page, pid }) {
  const {
    inspector, button, tab, field, panel, row, layer, paint, set, setAll, rename, look, common, wear, windowColor,
    reaperView,
  } = recipe(page);
  const stage = page.locator("[data-testid=stage]");
  /** Ждёт, пока действие изменит рисунок элемента. */
  const redrawn = async (target, action) => {
    const drawing = () =>
      target.evaluate((element) =>
        [element, ...element.querySelectorAll("*")]
          .map((part) => getComputedStyle(part))
          .map((style) => style.backgroundImage + style.getPropertyValue("--normal"))
          .join(),
      );
    const old = await drawing();
    await action();
    await page.waitForFunction(
      ([node, old]) =>
        [node, ...node.querySelectorAll("*")]
          .map((part) => getComputedStyle(part))
          .map((style) => style.backgroundImage + style.getPropertyValue("--normal"))
          .join() !== old,
      [await target.elementHandle(), old],
    );
  };

  await page.getByLabel("Имя темы").fill("Студия");
  await tab("Тема");
  for (const [name, color] of Object.entries(PALETTE)) await field(name).fill(color);
  await inspector.getByRole("button", { name: "Шрифт темы", exact: true }).click();
  await inspector.getByLabel("Найти шрифт", { exact: true }).pressSequentially(FONT.toLowerCase());
  await inspector.getByRole("option", { name: FONT, exact: true }).click();
  await inspector.getByRole("button", { name: "Шрифт темы", exact: true }).filter({ hasText: FONT }).waitFor();

  // Свои иконки — все разом из папки.
  await button("Свои файлы…").click();
  await chooseFile(pid, DRAWINGS, ICONS.map((name) => `"${name}"`).join(" "));
  await page.getByText(`Заменено иконок: ${ICONS.length}`).waitFor();

  await tab("Вид");
  await panel("Треки");
  await tab("Вид");
  for (const [name, values] of Object.entries(LOOKS)) {
    await common(name);
    await setAll(values);
  }

  await arrange(page);

  for (const [name, values, [where, id], others] of OWN_LOOKS) {
    await look(where, id);
    await button("Только здесь").click();
    await rename(name);
    await setAll({ ...values, ...THUMBS_OF[name] });
    for (const [place, other] of others) {
      await look(place, other);
      await wear(name);
    }
  }
  const [first, ...rest] = INPUTS;
  await look(first, "recinput");
  await button("Добавить фон со скруглением").click();
  await rename(INPUT_LOOK);
  await setAll(INPUT);
  for (const where of rest) {
    await look(where, "recinput");
    await wear(INPUT_LOOK);
  }
  for (const where of WITH_EFFECTS) {
    await look(where, "fx");
    await button("Включено").click();
    await setAll(EFFECTS);
  }
  for (const [where, id] of QUIET_BUTTONS) {
    await look(where, id);
    await button("Выключено").click();
    await setAll(QUIET);
  }

  // Движки фейдеров микшера и поле панорамы нарисованы в файлах.
  const replace = async (where, id, part, name) => {
    await panel(where);
    const fader = stage.locator(`[data-id="${id}"]`).first();
    await redrawn(fader, async () => {
      await fader.click({ button: "right" });
      await page.getByRole("menu").getByRole("menuitem", { name: `Заменить рисунок: ${part}…`, exact: true }).click();
      await chooseFile(pid, join(DRAWINGS, name));
    });
  };
  for (const [where, name] of Object.entries(THUMBS)) await replace(where, "volume", "движок", name);
  await replace("Микшер", "pan", "жёлоб", PAN_FIELD);
  await look("Микшер", "pan");
  // «Жёлобом» назван и образец цвета: нужна картинка из списка состояний.
  await inspector.locator(".states").getByRole("button", { name: "Жёлоб", exact: true }).first().click();
  await set("Тянуть рисунок целиком", true);

  await look("Транспорт", "play");
  await button("Включено").click();
  await paint("Свой цвет иконки", PLAYING);

  // Цифры со шкал убраны: индикаторы узкие.
  await look("Мастер в микшере", "meter");
  await field("Цифры на шкале").uncheck();
  await button("Так у всех индикаторов").click();

  for (const [where, items] of Object.entries(PANELS)) {
    await panel(where);
    await tab("Свойства");
    for (const [id, values] of Object.entries(items)) {
      await layer(id);
      await setAll(values);
    }
  }
  await panel("Транспорт");
  for (const [id, limit] of Object.entries(NARROW)) {
    await layer(id);
    await button(`ширина < ${limit}`).click();
    await set("Число", limit + TIME - TEMPLATE_TIME);
  }
  // Имя выделенного трека в микшере остаётся тёмным.
  await panel("Микшер");
  await layer("label");
  await button("Выделен").click();
  await paint("Цвет текста", "Панель ниже");

  for (const [where, [plain, selected, shade]] of Object.entries(TINTS)) {
    await panel(where);
    await tab("Вид");
    await field("Цвет трека").fill(String(plain));
    await field("У выделенного").fill(String(selected));
    await field("Затемнение под цветом").fill(String(shade));
  }

  await panel("Огибающие");
  for (const [state, color] of Object.entries(ENVELOPE_PANEL)) {
    await button(state).click();
    await paint("Свой цвет фона", color);
  }

  await button("Клипы и цвета окон").click();
  await stage.locator(".clip").first().click();
  await inspector.getByRole("heading", { name: "Клип", exact: true, level: 1 }).waitFor();
  await setAll(CLIP);
  for (const [name, choice] of Object.entries(REAPER_VIEW)) await reaperView(name, choice);
  for (const [key, color] of Object.entries(WINDOW_COLORS)) await windowColor(key, color);

  await dress(page);
}

/** Прокрутка, тулбар, вкладки и клавиши: то, что стоит вне панелей. */
export async function dress(page) {
  const { setAll, paint, wear, picture, plate } = recipe(page);
  await picture("scrollbar");
  await setAll(SCROLL);
  for (const [images, name, values] of PLATES) await plate(images, name, values);
  // Размер такта, выделение и скорость в транспорте — такие же поля, как вход записи.
  await picture("transport_group_bg");
  await wear(INPUT_LOOK);
  // Нажатая клавиша той же формы, но горит.
  for (const [image, name] of Object.entries(PRESSED)) {
    await picture(image);
    await wear(name);
    await paint("Свой цвет фона", "Акцент");
  }
}
