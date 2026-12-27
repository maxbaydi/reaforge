// Действия, из которых сложены рецепты готовых тем: то же, что нажимает в окне
// пользователь.

/** Страница картинок, которые стоят вне панелей. */
const WINDOWS = "Кнопки и фоны окон";

/** Действия в открытом окне редактора. */
export function recipe(page) {
  const inspector = page.locator(".inspector");
  const button = (name) => page.getByRole("button", { name, exact: true });
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const field = (name) => inspector.getByLabel(name, { exact: true });
  /** Панель без выделения: щелчок по её имени снимает его. */
  const panels = page.getByRole("navigation", { name: "Панели" });
  const panel = (name) => panels.getByRole("button", { name, exact: true }).click();
  /** Строка списка слоёв. */
  const row = (id) => page.locator(`.layers [data-layer="${id}"]`);
  const layer = async (id) => {
    await row(id).click();
    // Выбор доходит до окна не сразу. Пока строка не отмечена, поля справа показывают
    // прежний элемент, и набранное число склеилось бы с его значением.
    await page.locator(`.layers [data-layer="${id}"][aria-pressed=true]`).waitFor();
  };

  /**
   * Цвет палитры по названию или свой по коду; если нужно — с непрозрачностью от
   * 0 до 1.
   */
  const paint = async (name, value, place = inspector) => {
    const [color, opacity] = [value].flat();
    const swatch = place.getByRole("button", { name, exact: true }).first();
    await swatch.click();
    const colors = place.locator(".colors");
    if (color.startsWith("#")) await colors.getByLabel("Свой цвет", { exact: true }).fill(color);
    else await colors.getByRole("button", { name: color, exact: true }).click();
    if (opacity !== undefined) {
      const percent = String(Math.round(opacity * 100));
      await colors.getByLabel("Непрозрачность", { exact: true }).fill(percent);
    }
    await swatch.click();
    await colors.waitFor({ state: "detached" });
  };
  /** Значение поля: флажок, число, цвет или `{ option }` — строка выпадающего списка. */
  const set = async (name, value) => {
    if (typeof value === "boolean") return field(name).setChecked(value);
    if (typeof value === "number") return field(name).fill(String(value));
    if (value.option) return field(name).selectOption({ label: value.option });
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
  /** Вкладка «Вид» элемента панели. */
  const look = async (where, id) => {
    await panel(where);
    await layer(id);
    await tab("Вид");
  };
  /** Общий вид темы из списка «Виды темы»: он открыт, пока ничего не выделено. */
  const common = async (name) => {
    const looks = inspector.locator("section", { hasText: "Виды темы" });
    await looks.getByRole("button", { name, exact: true }).click();
    await inspector.getByRole("heading", { name: `Вид «${name}»` }).waitFor();
  };
  /** Вид темы, которым рисуется выбранное. */
  const wear = (name) => inspector.locator(".looks").getByRole("button", { name, exact: true }).click();
  /** Цвет окна по его ключу на странице «Клипы и цвета окон». */
  const windowColor = async (key, color) => {
    await field("Найти цвет").fill(key);
    // Пока поиск не сработал, справа открыт вид клипа, и строка цвета называется иначе.
    await inspector.getByRole("heading", { name: "Клип", exact: true, level: 1 }).waitFor({ state: "hidden" });
    const found = inspector.locator(`[data-color=${key}]`);
    await paint((await found.locator(".swatch").getAttribute("aria-label")) ?? "", color, found);
  };
  /** Настройка самого REAPER в списке «В самом REAPER»: он открыт вместе с видом клипа. */
  const reaperView = (name, choice) =>
    inspector.getByRole("group", { name, exact: true }).getByRole("button", { name: choice, exact: true }).click();
  /** Картинка вне панелей: фон, клавиша или полоса прокрутки. */
  const picture = async (name) => {
    await panel(WINDOWS);
    const tile = (state) => page.locator(`.windows [data-image="${name}"]${state}`);
    await tile("").click();
    await tile("[aria-pressed=true]").waitFor();
    await tab("Вид");
  };
  /** Новый вид фона для этой картинки; остальные названные носят его же. */
  const plate = async ([first, ...rest], name, values) => {
    await picture(first);
    await button("Добавить фон со скруглением").click();
    await rename(name);
    await setAll(values);
    for (const image of rest) {
      await picture(image);
      await wear(name);
    }
  };
  return {
    inspector, button, tab, field, panel, row, layer, paint, set, setAll, rename, look, common, wear, windowColor,
    reaperView, picture, plate,
  };
}
