// Уроки руководства: что сказать и что нажать. Идут подряд и вместе собирают одну
// тему.
import { existsSync } from "node:fs";

export const LANGUAGES = ["english", "russian"];

export const TITLE = {
  english: "Your own REAPER theme in two minutes",
  russian: "Своя тема REAPER за две минуты",
  note: { english: "ReaForge: the visual theme editor", russian: "ReaForge: визуальный редактор тем" },
  theme: { english: "Midnight", russian: "Полночь" },
};

/** Короткий показ для первой страницы: сложен из кусков уроков. */
export const TOUR = "tour";

/** Надписи окна, которые нажимает урок. */
const NAMES = {
  new: { english: "New", russian: "Новый" },
  template: { english: "From the template", russian: "Из шаблона" },
  title: { english: "Theme name", russian: "Имя темы" },
  theme: { english: "Theme", russian: "Тема" },
  walnut: { english: "Walnut", russian: "Орех" },
  pine: { english: "Pine", russian: "Хвоя" },
  midnight: { english: "Midnight", russian: "Полночь" },
  screenshot: { english: "Colors from a screenshot…", russian: "Цвета со снимка…" },
  flat: { english: "Flat", russian: "Плоская" },
  radius: { english: "Corner radius", russian: "Скругление" },
  here: { english: "Only here", russian: "Только здесь" },
  accent: { english: "Accent", russian: "Акцент" },
  catalogue: { english: "Choose an icon from the catalogue", russian: "Выбрать иконку из каталога" },
  star: { english: "Star", russian: "Звезда" },
  round: { english: "Round", russian: "Скруглённый" },
  leds: { english: "LEDs", russian: "Светодиоды" },
  slim: { english: "Slim", russian: "Тонкий" },
  picture: { english: "A picture instead of the color", russian: "Рисунок вместо цвета" },
  plate: { english: "Add a background with round corners", russian: "Добавить фон со скруглением" },
  card: { english: "Card", russian: "Карточка" },
  plateColor: { english: "Plate color", russian: "Цвет пластины" },
  selection: { english: "Selection", russian: "Выделение" },
  numbers: { english: "Scale numbers", russian: "Цифры на шкале" },
  apply: { english: "Apply in REAPER", russian: "Применить в REAPER" },
  export: { english: "Export…", russian: "Экспорт…" },
};

/** Холст и настройки справа, без списка слева. */
const WORK = [226, 46, 1054];

/** Окно глазами урока. */
function view(film) {
  const { page } = film;
  const word = (name) => film.word(NAMES[name]);
  const inspector = page.locator(".inspector");
  const stage = page.locator("[data-testid=stage]");
  const named = (role, place = page) => (name) => place.getByRole(role, { name: word(name), exact: true }).first();
  return {
    word,
    stage,
    button: named("button"),
    look: named("button", inspector),
    tab: named("tab"),
    menu: page.getByRole("menu"),
    quick: named("button", page.getByRole("menu")),
    item: named("menuitem"),
    check: named("checkbox", inspector),
    slider: (name, place = inspector) => place.locator(".slider", { hasText: word(name) }).locator("input[type=range]"),
    piece: (panel, id, nth = 0) => stage.locator(`[data-panel=${panel}] [data-id="${id}"]`).nth(nth),
  };
}

/** Место бегунка ползунка: за него и тянут. */
const thumb = (slider) =>
  slider.evaluate((node) => {
    const size = 16;
    const part = (node.value - node.min) / (node.max - node.min);
    return [size / 2 + part * (node.clientWidth - size), node.clientHeight / 2];
  });

export const SCENES = [
  {
    name: "start",
    title: { english: "Start a theme", russian: "Начать тему" },
    async play(film) {
      const ui = view(film);
      await film.card(TITLE, TITLE.note, 2.4);
      await film.say({ english: "Press New and pick a base for your theme", russian: "Нажмите «Новый» и выберите основу темы" });
      await film.hold(1.2);
      await film.click(ui.button("new"));
      await film.hold(0.8);
      const choice = film.page.getByRole("alertdialog").getByRole("button", { name: ui.word("template") });
      await film.say({
        english: "The template is simple: every panel is already in place",
        russian: "Шаблон — самый простой: все панели уже на местах",
      });
      await film.move(choice);
      await film.hold(1.6);
      await film.press();
      await film.hold(0.6);
      await film.say({ english: "Give it a name: REAPER will show it", russian: "Назовите тему: под этим именем её покажет REAPER" });
      await film.click(film.page.getByLabel(ui.word("title"), { exact: true }));
      await film.key("Control+a");
      await film.type(film.word(TITLE.theme));
      await film.key("Enter");
      await film.hold(1.6);
    },
  },
  {
    name: "palette",
    title: { english: "Set the colors", russian: "Задать цвета" },
    async play(film) {
      const ui = view(film);
      await film.say({ english: "Theme → Palette repaints the whole window", russian: "«Тема» → «Палитра» перекрашивает всё окно" });
      await film.click(ui.tab("theme"));
      await film.hold(0.8);
      await film.glimpse(async () => {
        for (const name of ["walnut", "pine", "midnight"]) {
          await film.click(ui.look(name));
          await film.hold(1);
        }
      });
      await film.say({
        english: "Or take the colors from a screenshot of any program",
        russian: "Или возьмите цвета со снимка любой программы",
      });
      await film.move(ui.button("screenshot"));
      await film.hold(2);
    },
  },
  {
    name: "shape",
    title: { english: "Change the buttons", russian: "Изменить кнопки" },
    async play(film) {
      const ui = view(film);
      await film.say({ english: "Click any part: its settings open on the right", russian: "Нажмите любую часть: справа откроются её настройки" });
      await film.zoom(WORK);
      await film.click(ui.piece("Track", "mute", 1));
      await film.hold(1.2);
      await film.say({ english: "Pick a ready look…", russian: "Выберите готовый вид…" });
      await film.click(ui.look("flat"));
      await film.hold(1);
      await film.say({ english: "…or drag the sliders: all buttons follow", russian: "…или тяните ползунки: меняются все кнопки сразу" });
      const radius = ui.slider("radius");
      await film.glimpse(async () => {
        await film.drag(radius, [52, 0], { at: await thumb(radius) });
        await film.hold(0.8);
      });
      await film.hold(0.6);
      await film.say({ english: "“Only here” is for a single button", russian: "«Только здесь» — чтобы изменить одну кнопку" });
      await film.move(ui.button("here"));
      await film.hold(1.8);
    },
  },
  {
    name: "quick",
    title: { english: "Right-click", russian: "Правая кнопка" },
    async play(film) {
      const ui = view(film);
      await film.say({ english: "Right-click a part: colors and shape are right there", russian: "Правая кнопка: цвета и форма прямо на месте" });
      await film.glimpse(async () => {
        await film.rightClick(ui.piece("Track", "env", 1));
        await film.hold(1);
        await film.click(ui.quick("accent"));
        await film.hold(1);
      });
      await film.say({ english: "The icon changes here too: catalogue or your own file", russian: "Здесь же меняется иконка: из каталога или своим файлом" });
      await film.click(ui.item("catalogue"));
      await film.hold(1);
      await film.click(ui.button("star"));
      await film.hold(1.8);
    },
  },
  {
    name: "layout",
    title: { english: "Move and resize", russian: "Двигать и тянуть" },
    async play(film) {
      const ui = view(film);
      await film.say({ english: "Drag a part to move it: every track changes at once", russian: "Тяните часть мышью: она переедет на всех треках сразу" });
      await film.zoom([226, 90, 700]);
      await film.glimpse(async () => {
        await film.drag(ui.piece("Track", "recarm", 1), [54, 0]);
        await film.hold(0.8);
      });
      await film.hold(0.8);
      await film.say({ english: "Pull a handle to resize", russian: "За маркер меняется размер" });
      await film.click(ui.piece("Track", "meter", 1));
      await film.hold(0.6);
      await film.drag(film.page.locator('[data-grip="Start-Middle"]').first(), [7, 0], { key: "Alt" });
      await film.hold(1.6);
    },
  },
  {
    name: "clips",
    title: { english: "Shape the clips", russian: "Оформить клипы" },
    async play(film) {
      const ui = view(film);
      await film.say({ english: "Click a clip: shape, colors, border", russian: "Нажмите клип: форма, цвета, рамка" });
      await film.zoom(WORK);
      await film.click(ui.stage.locator(".clip").last(), [30, 40]);
      await film.hold(1);
      await film.click(ui.look("round"));
      await film.hold(1);
      const radius = ui.slider("radius");
      await film.drag(radius, [24, 0], { at: await thumb(radius) });
      await film.hold(1.6);
    },
  },
  {
    name: "mixer",
    title: { english: "Tune the mixer", russian: "Настроить микшер" },
    async play(film) {
      const ui = view(film);
      await film.say({ english: "The mixer is below: scroll down", russian: "Микшер ниже: прокрутите холст" });
      await film.move([520, 420]);
      await film.scroll(460);
      await film.say({ english: "Meters: segments, scale and colors", russian: "Индикаторы: сегменты, шкала и цвета" });
      await film.click(ui.piece("Mixer", "meter", 1));
      await film.hold(0.8);
      await film.click(ui.look("leds"));
      await film.hold(1);
      await film.click(ui.check("numbers"));
      await film.hold(1.6);
      await film.say({ english: "Faders have ready looks too", russian: "У фейдеров тоже есть готовые виды" });
      await film.click(ui.piece("Mixer", "volume", 1));
      await film.hold(0.6);
      await film.click(ui.look("slim"));
      await film.hold(1.8);
    },
  },
  {
    name: "windows",
    title: { english: "Toolbar, tabs, piano keys", russian: "Тулбар, вкладки, клавиши" },
    async play(film) {
      const ui = view(film);
      await film.move([520, 300]);
      await film.say({ english: "Toolbar, tabs, piano keys: click the spot…", russian: "Тулбар, вкладки, клавиши MIDI: нажмите место…" });
      await film.scroll(-2000);
      await film.click(ui.stage.locator(".spot.toolbar"), [290, 14]);
      await film.hold(1);
      await film.say({ english: "…and put a picture instead of the color", russian: "…и поставьте рисунок вместо цвета" });
      await film.click(ui.button("picture"));
      await film.hold(0.8);
      await film.click(ui.button("plate"));
      await film.hold(0.6);
      await film.click(ui.look("card"));
      await film.hold(1);
      await film.click(ui.look("plateColor"));
      await film.hold(0.6);
      await film.click(ui.look("selection"));
      await film.hold(0.8);
      await film.click(ui.look("plateColor"));
      await film.hold(1.6);
    },
  },
  {
    name: "apply",
    title: { english: "Turn it on in REAPER", russian: "Включить в REAPER" },
    async play(film, result) {
      const ui = view(film);
      await film.say({ english: "Open REAPER and press “Apply in REAPER”", russian: "Откройте REAPER и нажмите «Применить в REAPER»" });
      await film.zoom();
      await film.move(ui.button("apply"));
      await film.hold(2);
      if (result && existsSync(result)) {
        // Подпись говорит о снимке: появляется вместе с ним.
        await film.say({ english: "This is REAPER itself with the theme from this video", russian: "Это сам REAPER с темой из этого видео" }, 0);
        await film.glimpse(() => film.still(result, 4));
      }
      await film.say({
        english: "“Export…” makes one .ReaperThemeZip file to share",
        russian: "«Экспорт…» — один файл .ReaperThemeZip, чтобы поделиться",
      });
      await film.move(ui.button("export"));
      await film.hold(2.4);
    },
  },
];
