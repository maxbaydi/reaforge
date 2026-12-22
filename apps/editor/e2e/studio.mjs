// Рецепт темы «Студия»: что нажать в окне, чтобы получить её из стартового шаблона.
// Тёмная плоская тема со своими иконками и движками: рисунки лежат в `studio/`.
import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { chooseFile } from "./choose.mjs";
import { dragging } from "./layers.mjs";
import { recipe } from "./recipe.mjs";

/** Папка со своими рисунками темы. */
const DRAWINGS = join(dirname(fileURLToPath(import.meta.url)), "studio");
/** Движки фейдеров микшера: остальные рисунки папки — иконки. */
const THUMBS = { Микшер: "fader.svg", "Мастер в микшере": "fader-master.svg" };
const ICONS = readdirSync(DRAWINGS).filter((name) => !Object.values(THUMBS).includes(name));

/** Шрифт, который REAPER носит с собой: тема написана им. */
export const FONT = "Inter";

/** Цвета палитры: название в окне и значение. */
const PALETTE = {
  Основа: "#2d2c33",
  Панель: "#35373b",
  "Панель выше": "#3d3f43",
  "Панель ниже": "#1e2021",
  Выделение: "#4a4d54",
  Линии: "#1b1d20",
  Поля: "#17191d",
  Кнопки: "#535559",
  Текст: "#e6e7ea",
  "Тихий текст": "#a3a6ad",
  Акцент: "#3876c3",
  Мьют: "#e8694a",
  Соло: "#f0c93f",
  Запись: "#fc6a6c",
  Мониторинг: "#7abccc",
  Эффекты: "#3876c3",
  Автоматизация: "#8ab284",
  "Индикатор: тихо": "#62b4e4",
  "Индикатор: средне": "#62b4e4",
  "Индикатор: громко": "#fc6a6c",
};

/** Общие виды шаблона: что поменять в каждом. Кнопки плоские, без объёма и тени. */
const LOOKS = {
  Кнопка: { "Цвет кнопки": ["Текст", 0.13], Скругление: 2, "Размер иконки": 0.82, Объём: 0, Тень: 0 },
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
};

/** Тонкий фейдер с узким светлым движком: громкость трека, скорость, огибающие. */
const THIN = "Тонкий фейдер";
const THIN_LOOK = {
  Движок: "Яркий текст",
  Жёлоб: "Кнопки",
  Скругление: 1.5,
  "Ширина движка": 0.62,
  "Ширина жёлоба": 2,
  "Вытянутость движка": 0.4,
  Рамка: ["Линии", 0],
  Черта: ["Яркий текст", 0],
  Объём: 0,
  Тень: 1,
};
/** Где ещё стоит тонкий фейдер. */
const THIN_FADERS = [
  ["Транспорт", "rate.fader"],
  ["Огибающие", "fader"],
];

/** Горящая кнопка воспроизведения. */
const PLAYING = "#a2f469";

/** Ширина поля времени: в шаблоне и в этой теме. Чем шире поле, тем крупнее время. */
const TEMPLATE_TIME = 220;
const TIME = 300;

/** Свойства элементов по панелям. */
const PANELS = {
  Треки: { meter: { Ширина: 7 } },
  Микшер: {
    meter: { Ширина: 10 },
    "volume.label": { "Цвет текста": "Яркий текст" },
    // Имя трека написано тёмным по его цвету.
    label: { "Цвет текста": "Панель ниже", Фон: "Цвет трека" },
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

/** Сколько цвета трека в фоне панели: у обычного трека и у выделенного, в процентах. */
const TINTS = { Треки: [28, 62], Микшер: [38, 58] };

/**
 * Порядок слоёв: что перенести, к чему и куда — перед (`before`) или после.
 * Кнопки трека стоят перед именем, в полосе микшера кнопки выше фейдера, а
 * индикатор — слева от него.
 */
const before = 0.2;
const after = 0.8;
const ORDER = {
  Треки: [
    ["folder", "fx", after],
    ["label", "folder", before],
    ["recarm", "solo", after],
  ],
  Микшер: [
    ["Кнопки", "volume.label", before],
    ["Уровень", "volume.label", after],
    ["trackidx", "label", before],
    ["meter", "volume", before],
  ],
  "Мастер в микшере": [
    ["Кнопки", "volume.label", before],
    ["Уровень", "volume.label", after],
    ["meter", "volume", before],
  ],
};

/** Скругление клипа и цвет названия выделенного клипа. */
const CLIP = { Скругление: 3 };
const WINDOW_COLORS = { col_mi_label_sel: "Яркий текст" };

/** Собирает тему в открытом окне. `pid` нужен системным окнам выбора файла. */
export async function build({ page, pid }) {
  const { inspector, button, tab, field, panel, row, layer, paint, set, setAll, rename, look, common, wear, windowColor } =
    recipe(page);
  const { drop } = dragging(page);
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

  await look("Треки", "volume");
  await button("Только здесь").click();
  await rename(THIN);
  await setAll(THIN_LOOK);
  for (const [where, id] of THIN_FADERS) {
    await look(where, id);
    await wear(THIN);
  }

  // Движки фейдеров микшера нарисованы в файлах.
  for (const [where, name] of Object.entries(THUMBS)) {
    await panel(where);
    const fader = stage.locator('[data-id="volume"]').first();
    await redrawn(fader, async () => {
      await fader.click({ button: "right" });
      await page.getByRole("menu").getByRole("menuitem", { name: "Заменить рисунок: движок…", exact: true }).click();
      await chooseFile(pid, join(DRAWINGS, name));
    });
  }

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

  for (const [where, [plain, selected]] of Object.entries(TINTS)) {
    await panel(where);
    await tab("Вид");
    await field("Цвет трека").fill(String(plain));
    await field("У выделенного").fill(String(selected));
  }

  for (const [where, moves] of Object.entries(ORDER)) {
    await panel(where);
    for (const [id, target, place] of moves) await drop(row(id), row(target), place);
  }

  await button("Клипы и цвета окон").click();
  await stage.locator(".clip").first().click();
  await inspector.getByRole("heading", { name: "Клип", exact: true, level: 1 }).waitFor();
  await setAll(CLIP);
  for (const [key, color] of Object.entries(WINDOW_COLORS)) await windowColor(key, color);
}
