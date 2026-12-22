// Действия, из которых сложены рецепты готовых тем: то же, что нажимает в окне
// пользователь.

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
  return { inspector, button, tab, field, panel, row, layer, paint, set, setAll, rename, look, common, wear, windowColor };
}
