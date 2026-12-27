// Раскладка панелей «Студии»: что переложить, собрать и настроить в окне, чтобы
// трек и полоса микшера стояли как в Studio One.
import { recipe } from "./recipe.mjs";
import { structure } from "./structure.mjs";

const hidden = { Показывать: false };
/** Условия правил: панель ниже или уже числа. */
const lower = (height) => ["Высота панели", height];
const narrower = (width) => ["Ширина панели", width];

/** Кнопка в ряду кнопок трека и поле под ними. */
const KEY = { Ширина: 22, Высота: 20 };
const SMALL_KEY = { Ширина: 22, Высота: 18 };
/** Ряд или колонка, занимающие всё место в своей группе. */
const FILLING = { "Забирать свободное место": 1, "Растянуть поперёк": true };
/** Колонка полей под кнопками: чуть больше половины панели. */
const FIELDS = { Промежуток: 4, "Забирать свободное место": 1.3, "Растянуть поперёк": true };
/** Пустое место: невидимая подложка, которая забирает свободную длину ряда. */
const SPACE = { Ширина: 10, Фон: ["Панель", 0], "Забирать свободное место": 1 };
/** Панорама и ширина стерео — тёмные поля с чертой, а не ручки. */
const PAN = { Вид: { option: "Фейдер" }, Ширина: 40, Высота: 14, "Забирать свободное место": 1 };

/**
 * Панель трека. Слева номер; в первой строке кнопки одной группой, эффекты, имя и
 * автоматизация; ниже — колонка полей: громкость, вход, панорама, маршруты.
 */
const TRACK = [
  ["remove", "volume.label"],
  ["rename", "Запись", "Вход"],
  ["rename", "Громкость", "Панорама"],
  ["after", "recarm", "solo"],
  ["after", "recmon", "recarm"],
  ["gather", "Кнопки", ["mute", "solo", "recarm", "recmon"]],
  ["after", "label", "fx"],
  ["after", "folder", "label"],
  ["after", "env", "folder"],
  ["gather", "Поля", ["Панорама", "Вход"], "колонку"],
  ["before", "io", "phase"],
  ["gather", "Маршруты", ["io", "phase"]],
  // Строка, положенная в ряд, встаёт в нём первой: кладём с конца.
  ["into", "Маршруты", "Поля"],
  ["into", "Панорама", "Поля"],
  ["into", "Вход", "Поля"],
  ["into", "volume", "Поля"],
  // Пустое место справа от полей: они занимают чуть больше половины панели.
  ["add", "Подложка"],
  ["into", "custom.fill1", "Строки"],
  ["gather", "Ниже", ["custom.fill1", "Поля"]],
  ["before", "Название", "Ниже"],
  ["before", "Поля", "custom.fill1"],
  // Номер трека стоит слева от обеих строк: прежняя колонка становится рядом.
  ["rename", "Строки", "Трек"],
  ["gather", "Строки", ["Название", "Ниже"], "колонку"],
  ["set", "Трек", { Направление: { option: "Ряд" } }],
  ["into", "trackidx", "Трек"],

  ["set", "Трек", { X: 10, Y: 5, Ширина: 288, Высота: 62, Промежуток: 4 }],
  ["forget", "Трек", "высота < 48"],
  ["rule", "Трек", lower(48), { "Поперёк группы": { option: "По центру" } }],
  ["set", "Строки", { Промежуток: 4, ...FILLING }],
  ["rule", "Строки", lower(48), { Выравнивание: { option: "По центру" } }],
  ["set", "Название", { Промежуток: 5 }],
  ["set", "Кнопки", { Промежуток: 1 }],
  ["set", "Ниже", FILLING],
  ["rule", "Ниже", lower(42), hidden],
  ["set", "Поля", FIELDS],
  ["set", "Вход", { Показывать: true, Высота: 18, Промежуток: 2 }],
  ["forget", "Вход", "Запись включена"],
  ["retune", "Вход", "высота < 72", 66],
  ["set", "Панорама", { Высота: 14, Промежуток: 4 }],
  ["retune", "Панорама", "высота < 48", 92],
  ["set", "Маршруты", { Высота: 18, Промежуток: 2, "Растянуть поперёк": true }],
  ["rule", "Маршруты", lower(114), hidden],

  ["set", "trackidx", { Ширина: 18, Высота: 20 }],
  ["set", "mute", KEY],
  ["set", "solo", KEY],
  ["set", "recarm", KEY],
  ["set", "recmon", KEY],
  ["rule", "recmon", narrower(200), hidden],
  ["set", "fx", { Ширина: 22 }],
  ["set", "env", { Ширина: 22 }],
  ["set", "label", { "Отступ слева": 2 }],
  ["unset", "volume", ["Забирать свободное место"]],
  ["set", "volume", { Высота: 10, "Растянуть поперёк": true }],
  ["set", "recinput", { "Цвет текста": "Текст", "Отступ слева": 6 }],
  ["set", "recmode", SMALL_KEY],
  ["set", "pan", PAN],
  ["set", "width", PAN],
  ["set", "io", SMALL_KEY],
  ["forget", "io", "ширина < 220"],
  ["set", "phase", SMALL_KEY],
  ["set", "meter", { X: 304, Y: 4, Высота: 64 }],
  ["set", "custom.fill1", { ...SPACE, Высота: 10 }],
  ["rule", "custom.fill1", narrower(240), hidden],
  ["set", "custom.stripe", { Ширина: 6 }],
  // Громкость — полоса с заливкой. Место перед ней REAPER закрывает фоном панели,
  // поэтому цветная полоса трека лежит выше всех.
  ["top", "custom.stripe"],
];

/** Мастер в треках: то же, без номера, входа и записи. */
const MASTER_TRACK = [
  ["remove", "volume.label"],
  ["after", "mono", "solo"],
  ["gather", "Кнопки", ["mute", "solo", "mono"]],
  ["after", "label", "fx"],
  ["after", "env", "label"],
  ["rename", "Громкость", "Поля"],
  ["unset", "Поля", ["Высота"]],
  ["set", "Поля", { Направление: { option: "Колонка" }, "Поперёк группы": { option: "К началу" }, ...FIELDS }],
  ["forget", "Поля", "высота < 48"],
  ["add", "Подложка"],
  ["into", "custom.fill1", "Строки"],
  ["gather", "Ниже", ["custom.fill1", "Поля"]],
  ["before", "Название", "Ниже"],
  ["before", "Поля", "custom.fill1"],

  ["set", "Строки", { X: 12, Y: 5, Ширина: 278, Высота: 62, Промежуток: 4 }],
  ["set", "Название", { Промежуток: 5 }],
  ["set", "Кнопки", { Промежуток: 1 }],
  ["set", "Ниже", FILLING],
  ["rule", "Ниже", lower(42), hidden],
  ["set", "mute", KEY],
  ["set", "solo", KEY],
  ["set", "mono", KEY],
  ["set", "fx", { Ширина: 22 }],
  ["set", "env", { Ширина: 22 }],
  ["set", "label", { "Отступ слева": 2 }],
  ["unset", "volume", ["Забирать свободное место"]],
  ["set", "volume", { Высота: 10, "Растянуть поперёк": true }],
  ["set", "pan", { Вид: { option: "Фейдер" }, Ширина: 40, Высота: 14, "Растянуть поперёк": true }],
  ["rule", "pan", lower(66), hidden],
  ["set", "io", SMALL_KEY],
  ["forget", "io", "ширина < 200"],
  ["rule", "io", lower(92), hidden],
  ["set", "meter", { X: 296, Y: 4, Высота: 64 }],
  ["set", "custom.fill1", { ...SPACE, Высота: 10 }],
  ["rule", "custom.fill1", narrower(240), hidden],
];

/** Кнопка блока в полосе микшера, поле во всю её ширину и значок у фейдера. */
const CELL = { Ширина: 26, Высота: 18 };
const FIELD = { Ширина: 60, Высота: 16, "Растянуть поперёк": true };
const SIGN = { Ширина: 18, Высота: 18 };
const NARROW = ["Макет «Узкий»"];
/** Блок кнопок стоит посередине полосы и берёт ширину по своим кнопкам. */
const BLOCK = { Направление: { option: "Колонка" }, Промежуток: 1, "Растянуть поперёк": false };
const SIGNS = { Ширина: 18, Промежуток: 2, "Растянуть поперёк": true };
/** Пустое место слева от индикатора: там стоят цифры шкалы. */
const SCALE_ROOM = { Ширина: 12, Фон: ["Панель", 0] };
/** Цифры шкалы стоят слева от индикатора, как у образца. */
const SCALE = { "Цифры рядом": { option: "Слева" }, "Место под цифры": 14, "Размер букв": 8, "Цвет текста": "Текст" };
const MIXER_PAN = { Вид: { option: "Фейдер" }, Высота: 14, "Забирать свободное место": 1 };

/**
 * Полоса микшера сверху вниз: эффекты и посылы, вход, маршруты, панорама, блок из
 * четырёх кнопок, громкость числом, индикатор с фейдером и значками, автоматизация,
 * номер, имя.
 */
const MIXER = [
  ["add", "Вход записи"],
  ["before", "recinput", "Маршрут"],
  ["after", "io", "recinput"],
  ["add", "Мониторинг"],
  ["after", "recmon", "recarm"],
  ["gather", "Мьют и соло", ["mute", "solo"]],
  ["gather", "Запись", ["recarm", "recmon"]],
  ["before", "Кнопки", "Уровень"],
  ["before", "volume.label", "Уровень"],
  ["before", "meter", "volume"],
  ["after", "fx", "volume"],
  ["add", "Фаза"],
  ["after", "phase", "fx"],
  ["gather", "Значки", ["fx", "phase"], "колонку"],
  ["add", "Подложка"],
  ["after", "custom.fill1", "fx"],
  // Место под цифры шкалы слева от индикатора.
  ["add", "Подложка"],
  ["before", "custom.fill2", "meter"],
  ["before", "env", "label"],
  ["add", "Режим записи"],
  ["after", "recmode", "trackidx"],
  ["gather", "Номер", ["trackidx", "recmode"]],
  ["before", "Номер", "label"],

  ["set", "Полоса", { Y: 6 }],
  ["set", "recinput", { ...FIELD, "Цвет текста": "Текст", Выравнивание: { option: "По центру" } }],
  ["rule", "recinput", lower(300), hidden],
  ["set", "io", FIELD],
  ["rule", "io", lower(280), hidden],
  ["set", "Панорама", { Высота: 14, Промежуток: 3 }],
  ["forget", "pan", "«Узкий»"],
  ["set", "pan", { ...MIXER_PAN, Ширина: 30 }],
  ["forget", "width", "«Узкий»"],
  ["set", "width", { ...MIXER_PAN, Ширина: 24 }],
  ["unset", "Кнопки", ["Высота"]],
  ["set", "Кнопки", BLOCK],
  ["set", "Мьют и соло", { Промежуток: 1 }],
  ["set", "Запись", { Промежуток: 1 }],
  ["rule", "Запись", lower(200), hidden],
  ["set", "mute", CELL],
  ["rule", "mute", NARROW, { Ширина: 22 }],
  ["set", "solo", CELL],
  ["rule", "solo", NARROW, { Ширина: 22 }],
  ["forget", "recarm", "«Узкий»"],
  ["set", "recarm", CELL],
  ["rule", "recarm", NARROW, { Ширина: 22 }],
  ["set", "recmon", CELL],
  ["rule", "recmon", NARROW, { Ширина: 22 }],
  ["set", "volume", { Ширина: 22 }],
  ["set", "custom.fill2", SCALE_ROOM],
  ["rule", "custom.fill2", NARROW, hidden],
  ["set", "meter", SCALE],
  // В узкой полосе цифрам нет места.
  ["rule", "meter", NARROW, { "Цифры рядом": { option: "Нет" } }],
  ["set", "Значки", SIGNS],
  ["rule", "Значки", NARROW, hidden],
  ["rule", "Значки", lower(240), hidden],
  ["set", "fx", SIGN],
  ["set", "phase", SIGN],
  ["set", "custom.fill1", { ...SPACE, Высота: 4 }],
  ["forget", "env", "«Узкий»"],
  ["set", "env", FIELD],
  ["rule", "env", lower(260), hidden],
  ["set", "Номер", { Высота: 16, Промежуток: 2, "Растянуть поперёк": true }],
  ["rule", "Номер", lower(200), hidden],
  ["set", "trackidx", { Ширина: 20, Высота: 16, "Забирать свободное место": 1, "Растянуть поперёк": false }],
  ["set", "trackidx", { Выравнивание: { option: "К началу" }, "Отступ слева": 3 }],
  ["set", "recmode", { Ширина: 18, Высота: 16 }],
  ["rule", "recmode", NARROW, hidden],
  // Полоска цвета трека — сверху: внизу цветом залито имя.
  ["set", "custom.stripe", { "По высоте": { option: "Прижат сверху" }, Y: 0, Высота: 2 }],
  // Заливка фейдера уходит вниз за его край: всё, что под ним, лежит выше.
  ["top", "trackidx"],
  ["top", "label"],
];

/** Мастер в микшере: под мьютом и соло — широкая кнопка «моно». */
const MASTER_MIXER = [
  ["before", "io", "Маршрут"],
  ["after", "mono", "solo"],
  ["gather", "Мьют и соло", ["mute", "solo"]],
  ["before", "Кнопки", "Уровень"],
  ["before", "volume.label", "Уровень"],
  ["before", "meter", "volume"],
  ["after", "fx", "volume"],
  ["add", "Подложка"],
  ["after", "custom.fill1", "fx"],
  ["set", "fx", SIGN],
  ["set", "custom.fill1", { ...SPACE, Высота: 4 }],
  ["gather", "Значки", ["fx", "custom.fill1"], "колонку"],
  ["add", "Подложка"],
  ["before", "custom.fill2", "meter"],
  ["before", "env", "Название"],

  ["set", "Полоса", { Y: 6 }],
  ["set", "io", FIELD],
  ["rule", "io", lower(280), hidden],
  ["set", "Панорама", { Высота: 14 }],
  ["set", "pan", { ...MIXER_PAN, Ширина: 30 }],
  ["unset", "Кнопки", ["Высота"]],
  ["set", "Кнопки", BLOCK],
  ["set", "Мьют и соло", { Промежуток: 1 }],
  ["set", "mute", CELL],
  ["set", "solo", CELL],
  ["set", "mono", { Ширина: 53, Высота: 18 }],
  ["rule", "mono", lower(200), hidden],
  ["set", "volume", { Ширина: 26 }],
  ["set", "custom.fill2", SCALE_ROOM],
  ["set", "meter", SCALE],
  ["set", "Значки", SIGNS],
  ["rule", "Значки", lower(240), hidden],
  ["set", "env", FIELD],
  ["rule", "env", lower(260), hidden],
  ["top", "menubutton"],
  ["top", "label"],
];

/** Огибающие: тонкий фейдер под названием, с тем же отступом, что и поля трека. */
const ENVELOPE = [
  ["set", "Строки", { X: 32, Ширина: 284 }],
  ["set", "fader", { Высота: 10 }],
];

const PANELS = {
  Треки: TRACK,
  "Мастер в треках": MASTER_TRACK,
  Микшер: MIXER,
  "Мастер в микшере": MASTER_MIXER,
  Огибающие: ENVELOPE,
};

/** Перестраивает панели в открытом окне. */
export async function arrange(page) {
  const { panel } = recipe(page);
  const actions = structure(page);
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
}
