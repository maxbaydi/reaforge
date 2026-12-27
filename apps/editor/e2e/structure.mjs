// Действия со строением панели: добавить и убрать элемент, собрать ряд, переложить
// строку списка слоёв, задать правило. Из них сложены раскладки готовых тем.
import { OWN, dragging } from "./layers.mjs";
import { recipe } from "./recipe.mjs";

/** Доля высоты строки слоя: перед ней, внутрь ряда, после неё. */
const BEFORE = 0.2;
const INSIDE = 0.5;
const AFTER = 0.8;

/** Действия со строением открытой панели. */
export function structure(page) {
  const { inspector, button, tab, field, row, layer, setAll } = recipe(page);
  const { drop } = dragging(page);
  const side = (name) => page.getByRole("tab", { name, exact: true }).click();

  /** Добавляет элемент из вкладки «Добавить»: он встаёт на панель выбранным. */
  const add = async (name) => {
    await side("Добавить");
    await page.locator(".addition").getByText(name, { exact: true }).click();
    await side("Слои");
  };
  const remove = async (id) => {
    await row(id).click({ button: "right" });
    await page.getByRole("menu").getByRole("menuitem", { name: "Удалить с панели" }).click();
    await row(id).waitFor({ state: "detached" });
  };
  /** Имя выбранного ряда. */
  const name = async (id) => {
    await tab("Свойства");
    await field("Имя группы").fill(id);
    await field("Имя группы").press("Enter");
    await row(id).waitFor();
  };
  const rename = async (old, id) => {
    await layer(old);
    await name(id);
  };
  /**
   * Собирает строки в ряд или колонку с таким именем: они должны лежать в одном
   * месте.
   */
  const gather = async (id, ids, flow = "ряд") => {
    const [first, ...rest] = ids;
    await row(first).click();
    for (const other of rest) await row(other).click({ modifiers: ["Control"] });
    await button(`Собрать в ${flow}`).click();
    await name(id);
  };
  /** Убирает правило выбранного элемента по его названию в списке правил. */
  const forget = async (title) => {
    await button(title).click();
    await button("Удалить правило").click();
    await button(title).waitFor({ state: "detached" });
  };
  const before = (id, target) => drop(row(id), row(target), BEFORE);
  const after = (id, target) => drop(row(id), row(target), AFTER);
  /** Кладёт строку после другой в её же ряд, даже если та в нём последняя. */
  const beside = (id, target) => drop(row(id), row(target), AFTER, OWN);
  /** Кладёт строку в конец ряда. */
  const into = (id, group) => drop(row(id), row(group), INSIDE);
  /**
   * Правило выбранного элемента: условие и свойства при нём. Условие — название
   * в списке «Если» и, если нужно, число (тогда «меньше числа») либо «да» или
   * «нет»; у макета уточнять нечего.
   */
  const rule = async ([what, value], values) => {
    await button("Добавить правило").click();
    await field("Если").selectOption({ label: what });
    if (typeof value === "number") {
      await field("Сравнение").selectOption({ label: "<" });
      await field("Число").fill(String(value));
    } else if (value) {
      await field("Состояние").selectOption({ label: value });
    }
    await setAll(values);
  };
  /** Свойства слоя на вкладке «Свойства». */
  const set = async (id, values) => {
    await layer(id);
    await tab("Свойства");
    await setAll(values);
  };
  /** Убирает значения свойств слоя: дальше их считает ряд или шаблон. */
  const unset = async (id, names) => {
    await layer(id);
    await tab("Свойства");
    for (const name of names) {
      const property = inspector.locator(".property", { has: page.getByLabel(name, { exact: true }) });
      // Крестик появляется, когда на поле наводят указатель.
      await property.hover();
      await property.getByRole("button", { name: "Убрать значение", exact: true }).click();
    }
  };
  /** Число в готовом правиле слоя: правило находят по его названию. */
  const retune = async (id, title, number) => {
    await layer(id);
    await tab("Свойства");
    await button(title).click();
    await field("Число").fill(String(number));
  };
  /** Кладёт слой выше всех остальных: кнопка на панели действий. */
  const top = async (id) => {
    await layer(id);
    await page.getByRole("toolbar", { name: "Действия" }).getByRole("button", { name: "На самый верх", exact: true }).click();
  };
  const ruleOf = async (id, condition, values) => {
    await layer(id);
    await tab("Свойства");
    await rule(condition, values);
  };
  const forgetOf = async (id, title) => {
    await layer(id);
    await tab("Свойства");
    await forget(title);
  };
  return { add, remove, rename, gather, before, after, beside, into, set, unset, retune, top, rule: ruleOf, forget: forgetOf };
}
