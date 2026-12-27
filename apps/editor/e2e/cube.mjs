// Рецепт темы «Куб»: что нажать в окне, чтобы получить её из темы «Студия».
// Плоская тёмно-серая тема по образцу Cubase: буквы на кнопках, цветной блок с
// номером трека, бирюзовые индикаторы, имя трека в микшере на его цвете.
import { recipe } from "./recipe.mjs";
import { structure } from "./structure.mjs";

/** Цвета палитры: название в окне и значение. Сняты пипеткой с образца. */
const PALETTE = {
  Основа: "#222629",
  Панель: "#222629",
  "Панель выше": "#2d3033",
  "Панель ниже": "#1a1c1d",
  Выделение: "#4f5152",
  Линии: "#141617",
  Поля: "#1d1f20",
  Кнопки: "#3a3e42",
  Текст: "#d8dadb",
  "Тихий текст": "#8d9194",
  Акцент: "#2f9fc4",
  Мьют: "#dcc53c",
  Соло: "#e0362e",
  Запись: "#e53a30",
  Мониторинг: "#e58f2c",
  Эффекты: "#2f9fc4",
  Автоматизация: "#3bb143",
  "Индикатор: тихо": "#2cd3f8",
  "Индикатор: средне": "#32e0da",
  "Индикатор: громко": "#2ff8a5",
};

/** Общие виды: почти прямые углы, сплошные кнопки. */
const LOOKS = {
  Кнопка: { "Цвет кнопки": ["Кнопки", 1], Скругление: 2, "Размер иконки": 0.74 },
  Транспорт: { Скругление: 2 },
  Строка: { Включено: ["Акцент", 0.55], Пусто: ["Панель ниже", 0.6], Скругление: 1, Обход: ["Панель ниже", 0.6] },
};

const hidden = { Показывать: false };
const lower = (height) => ["Высота панели", height];
const narrower = (width) => ["Ширина панели", width];
/** Кнопка трека. */
const KEY = { Ширина: 20, Высота: 18 };

/**
 * Панель трека. Слева блок в цвет трека с номером; первая строка — мьют, соло, имя,
 * запись и мониторинг; вторая — эффекты, автоматизация, маршруты и громкость.
 */
const TRACK = [
  ["remove", "custom.fill1"],
  ["before", "fx", "io"],
  ["after", "env", "fx"],
  ["before", "Маршруты", "volume"],
  ["beside", "volume", "phase"],
  ["after", "recarm", "folder"],
  ["after", "recmon", "recarm"],

  ["set", "Трек", { X: 0, Ширина: 300, Промежуток: 6 }],
  ["set", "trackidx", { Ширина: 30, Высота: 18, "Цвет текста": "Панель ниже" }],
  ["set", "custom.stripe", { Ширина: 30 }],
  // В «Студии» цветная полоса лежит выше всех; здесь она — блок под номером.
  ["top", "trackidx"],
  ["set", "Название", { Промежуток: 1 }],
  ["set", "Кнопки", { Промежуток: 1 }],
  ["set", "label", { "Отступ слева": 6 }],
  ["set", "mute", KEY],
  ["set", "solo", KEY],
  ["set", "recarm", KEY],
  ["set", "recmon", KEY],
  ["set", "Поля", { "Забирать свободное место": 1 }],
  ["forget", "Маршруты", "высота < 114"],
  ["set", "Маршруты", { Высота: 18, Промежуток: 1 }],
  ["set", "fx", KEY],
  ["set", "env", KEY],
  ["set", "io", KEY],
  ["set", "phase", KEY],
  ["unset", "volume", ["Растянуть поперёк"]],
  ["set", "volume", { Ширина: 60, Высота: 10, "Забирать свободное место": 1 }],
  // На узком треке громкости во второй строке не остаётся места.
  ["rule", "volume", narrower(150), hidden],
  // Вторая строка теперь высотой с кнопку: ей и входу нужен трек повыше.
  ["retune", "Ниже", "высота < 42", 50],
  ["retune", "Вход", "высота < 66", 72],
  ["set", "meter", { Ширина: 5 }],
];

/** Кнопка блока в полосе микшера. */
const CELL = { Ширина: 26, Высота: 18 };
const NARROW = ["Макет «Узкий»"];

/**
 * Полоса микшера сверху вниз: списки, вход, маршруты, блок «мьют, соло, фаза,
 * эффекты», панорама, фейдер с индикатором, громкость числом, автоматизация,
 * запись с мониторингом, номер, имя.
 */
const MIXER = [
  ["before", "Кнопки", "Панорама"],
  ["before", "phase", "fx"],
  ["gather", "Фаза и эффекты", ["phase", "fx"]],
  // Строка, положенная под названием ряда, легла бы в него: кладём перед соседом.
  ["before", "Фаза и эффекты", "Запись"],
  ["after", "Запись", "env"],
  ["remove", "custom.fill1"],
  ["before", "volume", "meter"],
  // Цифры шкалы — между фейдером и индикатором, как у образца.
  ["before", "custom.fill2", "meter"],
  ["before", "volume.label", "env"],

  ["set", "Фаза и эффекты", { Промежуток: 1 }],
  ["set", "phase", CELL],
  ["rule", "phase", NARROW, { Ширина: 22 }],
  ["set", "fx", CELL],
  ["rule", "fx", NARROW, { Ширина: 22 }],
  ["set", "Запись", { Промежуток: 1, "Растянуть поперёк": false }],
  ["set", "meter", { Ширина: 16 }],
  ["set", "label", { Высота: 26 }],
  // Цвет трека несёт имя внизу: полоска сверху лишняя.
  ["remove", "custom.stripe"],
];

/** Мастер в микшере: фейдер тоже слева от индикатора. */
const MASTER_MIXER = [
  ["before", "volume", "meter"],
  ["before", "custom.fill2", "meter"],
];

const PANELS = { Треки: TRACK, Микшер: MIXER, "Мастер в микшере": MASTER_MIXER };

/** Свои виды кнопок «Студии»: по элементу, который носит каждый. Их углы и цвет — как у общего. */
const OWN_BUTTONS = [
  ["Треки", "mute"],
  ["Треки", "solo"],
  ["Треки", "recmon"],
  ["Микшер", "mute"],
  ["Микшер", "solo"],
  ["Микшер", "recarm"],
  ["Микшер", "recmon"],
  ["Мастер в микшере", "mono"],
];
/** Широкая кнопка маршрутов микшера несёт иконку, а не букву. */
const ROUTES = ["Микшер", "io", { "Цвет кнопки": ["Кнопки", 1], Скругление: 2, "Размер иконки": 0.74 }];
/** Буква занимает половину высоты кнопки: иконке нужно больше. */
const LETTER_SIZE = 0.52;
const SQUARE = { "Цвет кнопки": ["Кнопки", 1], Скругление: 2, "Размер иконки": LETTER_SIZE };
/** Вид кнопок с буквой, у которых своего вида не было: начинается с эффектов трека. */
const LETTER_LOOK = "Кнопка с буквой";

/** Кто какой вид носит после перестановки: стык с соседом остаётся прямым. */
const WEARS = [
  ["Треки", "env", LETTER_LOOK],
  ["Микшер", "env", LETTER_LOOK],
  ["Мастер в микшере", "env", LETTER_LOOK],
  ["Мастер в треках", "mute", LETTER_LOOK],
  ["Мастер в треках", "solo", LETTER_LOOK],
  ["Мастер в треках", "fx", LETTER_LOOK],
  ["Мастер в треках", "env", LETTER_LOOK],
  ["Мастер в микшере", "mute", LETTER_LOOK],
  ["Мастер в микшере", "solo", LETTER_LOOK],
  ["Мастер в микшере", "fx", LETTER_LOOK],
  ["Треки", "solo", "Кнопка справа"],
  ["Треки", "recarm", "Кнопка слева"],
  ["Микшер", "phase", "Блок: слева снизу"],
  ["Микшер", "fx", "Блок: справа снизу"],
  ["Микшер", "recarm", "Кнопка слева"],
  ["Микшер", "recmon", "Кнопка справа"],
];

/** Буквы вместо иконок. */
const LETTERS = { mute: "M", solo: "S", fx: "e", env: "R" };
/** В блоке микшера буквой обозначена и фаза. */
const MIXER_LETTERS = { phase: "ø" };

/** Поля — почти прямоугольные; черта панорамы светлая. */
const FIELDS = [
  ["Треки", "recinput", { Скругление: 2 }],
  ["Треки", "pan", { Движок: "Текст", Скругление: 0 }],
];
const LETTERED = ["Треки", "Микшер", "Мастер в треках", "Мастер в микшере"];

/** Панели не красятся в цвет трека: его несут блок с номером и имя в микшере. */
const TINTS = { Треки: [0, 0, 0], Микшер: [0, 0, 0] };
/** Выделенный трек — светло-серый, надписи на нём тёмные. */
const SELECTED = "#9c9e9d";
const DARK_WHEN_SELECTED = ["label", "trackidx"];

/** Громкость трека — тонкая линия с круглой точкой. */
const DOT = {
  Движок: "Яркий текст",
  "Вытянутость движка": 1,
  "Ширина движка": 0.9,
  "Ширина жёлоба": 2,
  "Заливка до движка": false,
};

const CLIP = { Скругление: 2, "Осветление выделенного": 0.2 };

const SOLID = { Сегменты: 0, Деления: false };

/** Полосы прокрутки толще, чем у «Студии», и почти прямоугольные. */
const SCROLL = { Скругление: 2, "Отступ от края": 4 };
/** Вкладки с прямыми углами, клавиши плоские. */
const PICTURES = {
  tab_down: { Скругление: 0, "Отступ от края": 0 },
  tab_down_sel: { "Цвет пластины": "Кнопки", Скругление: 0, "Отступ от края": 0, Объём: 0 },
  toolbar_bg: { "Цвет пластины": "Панель", Объём: 0 },
  piano_white_key: { "Цвет пластины": "#e4e6e7", Скругление: 0, Рамка: "#9c9e9d", Объём: 0 },
  piano_black_key: { "Цвет пластины": "#2d3033", Скругление: 0, Объём: 0.2 },
};

/**
 * Метка заглушённого трека. Надпись REAPER в индикатор этой ширины не входит и
 * обрезается, поэтому вместо неё — квадратик цвета мьюта.
 */
const MUTED = [["meter_mute"], "Метка", { "Цвет пластины": "Мьют", Скругление: 2, "Толщина рамки": 0, "Отступ от края": 2, Объём: 0 }];

/** Собирает тему в открытом окне: в нём открыта «Студия». */
export async function build({ page }) {
  const { inspector, button, tab, field, panel, layer, paint, setAll, rename, look, common, wear, picture, plate } = recipe(page);
  const stage = page.locator("[data-testid=stage]");
  const actions = structure(page);

  await page.getByLabel("Имя темы").fill("Куб");
  await tab("Тема");
  for (const [name, color] of Object.entries(PALETTE)) await field(name).fill(color);

  await tab("Вид");
  await panel("Треки");
  await tab("Вид");
  for (const [name, values] of Object.entries(LOOKS)) {
    await common(name);
    await setAll(values);
  }

  for (const [where, steps] of Object.entries(PANELS)) {
    await panel(where);
    for (const [action, ...details] of steps) {
      try {
        await actions[action](...details);
      } catch (error) {
        throw new Error(`${where}, шаг ${JSON.stringify([action, ...details])}: ${error.message}`, { cause: error });
      }
    }
  }

  for (const [where, id] of OWN_BUTTONS) {
    await look(where, id);
    await setAll(SQUARE);
  }
  {
    const [where, id, values] = ROUTES;
    await look(where, id);
    await setAll(values);
  }
  await look("Треки", "fx");
  await button("Только здесь").click();
  await rename(LETTER_LOOK);
  await setAll({ "Размер иконки": LETTER_SIZE });
  for (const [where, id, name] of WEARS) {
    await look(where, id);
    await wear(name);
  }
  const letter = async (where, id, text) => {
    await look(where, id);
    await button("Иконка").click();
    await field("Надпись").fill(text);
    await button("Иконка").filter({ hasText: `«${text}»` }).waitFor();
    await button("Иконка").click();
  };
  for (const where of LETTERED) {
    for (const [id, text] of Object.entries(LETTERS)) await letter(where, id, text);
  }
  for (const [id, text] of Object.entries(MIXER_LETTERS)) await letter("Микшер", id, text);
  for (const [where, id, values] of FIELDS) {
    await look(where, id);
    await setAll(values);
  }
  await look("Треки", "volume");
  await setAll(DOT);
  // У образца под движком микшера заливки нет.
  await look("Микшер", "volume");
  await setAll({ "Заливка до движка": false });

  for (const [where, [plain, selected, shade]] of Object.entries(TINTS)) {
    await panel(where);
    await tab("Вид");
    await field("Цвет трека").fill(String(plain));
    await field("У выделенного").fill(String(selected));
    await field("Затемнение под цветом").fill(String(shade));
  }
  await panel("Треки");
  await tab("Вид");
  await button("Выделено").click();
  await paint("Свой цвет фона", SELECTED);
  for (const id of DARK_WHEN_SELECTED) {
    await layer(id);
    await tab("Свойства");
    await button("Выделен").click();
    await paint("Цвет текста", "Панель ниже");
  }

  await button("Клипы и цвета окон").click();
  await stage.locator(".clip").first().click();
  await inspector.getByRole("heading", { name: "Клип", exact: true, level: 1 }).waitFor();
  await setAll(CLIP);

  // Индикаторы образца сплошные, а панорама — простая полоска.
  await panel("Треки");
  await tab("Вид");
  await common("Индикатор");
  await setAll(SOLID);
  await panel("Микшер");
  await stage.locator('[data-id="pan"]').first().click({ button: "right" });
  await page.getByRole("menu").getByRole("menuitem", { name: "Вернуть обычный рисунок", exact: true }).click();

  await picture("scrollbar");
  await setAll(SCROLL);
  for (const [name, values] of Object.entries(PICTURES)) {
    await picture(name);
    await setAll(values);
  }
  await plate(...MUTED);
}
