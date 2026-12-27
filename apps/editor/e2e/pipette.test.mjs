// Пипетка: цвет берётся с любого места экрана — с эталона, с холста, из другой
// программы — и попадает в поле, у которого её нажали.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { openEditor } from "./window.mjs";

describe("пипетка", () => {
  let editor;
  let page;
  const inspector = () => page.locator(".inspector");
  const field = (name) => inspector().getByLabel(name, { exact: true });
  const pipette = (name) => inspector().getByRole("button", { name: `${name}: пипетка`, exact: true });
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  const shows = (name, value) =>
    until(async () => (await field(name).inputValue()) === value, `«${name}» не ${value}`);
  /** Цвет панели на странице: его задаёт палитра. */
  const panel = () => page.locator(".window").evaluate((node) => node.style.getPropertyValue("--theme-panel"));
  /**
   * Подменяет системную пипетку: выбрать точку на экране из теста нельзя. `answer` —
   * цвет под указателем, без него человек нажал Esc.
   */
  const screen = (answer) =>
    page.evaluate((color) => {
      window.EyeDropper = class {
        open() {
          window.pipetteAsked = (window.pipetteAsked ?? 0) + 1;
          return color ? Promise.resolve({ sRGBHex: color }) : Promise.reject(new DOMException("нет", "AbortError"));
        }
      };
    }, answer);

  before(async () => {
    editor = await openEditor();
    page = editor.page;
    await tab("Тема");
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
  });

  test("в окне программы есть системная пипетка", async () => {
    assert.equal(await page.evaluate(() => typeof window.EyeDropper), "function");
  });

  test("пипетка стоит у каждого цвета палитры", async () => {
    for (const name of ["Основа", "Панель", "Акцент", "Мьют"]) await pipette(name).waitFor();
  });

  test("цвет с экрана попадает в поле и в тему одним шагом", async () => {
    const before = await field("Панель").inputValue();
    await screen("#12ab34");
    await pipette("Панель").click();
    await shows("Панель", "#12ab34");
    await until(async () => (await panel()) === "#12ab34", "тема не перекрашена");
    await undo();
    await shows("Панель", before);
  });

  test("цвет, записанный заглавными, понят", async () => {
    const before = await field("Акцент").inputValue();
    await screen("#AABBCC");
    await pipette("Акцент").click();
    await shows("Акцент", "#aabbcc");
    await undo();
    await shows("Акцент", before);
  });

  test("отказ от выбора ничего не меняет", async () => {
    const before = await field("Панель").inputValue();
    await screen(null);
    const asked = await page.evaluate(() => window.pipetteAsked);
    await pipette("Панель").click();
    await until(async () => (await page.evaluate(() => window.pipetteAsked)) === asked + 1, "пипетку не спросили");
    await page.waitForTimeout(200);
    assert.equal(await field("Панель").inputValue(), before);
    assert.equal(await page.getByRole("alert").count(), 0, "отказ — не ошибка");
  });

  test("пипетка есть и у своего цвета элемента", async () => {
    await page.getByRole("navigation", { name: "Панели" }).getByRole("button", { name: "Треки", exact: true }).click();
    await page.locator('.layers [data-layer="label"]').click();
    await tab("Вид");
    await inspector().getByRole("button", { name: "Цвет текста", exact: true }).first().click();
    await screen("#fedcba");
    await pipette("Свой цвет").click();
    await shows("Свой цвет", "#fedcba");
    await undo();
  });

  test("без системной пипетки окно говорит об этом", async () => {
    await tab("Тема");
    const before = await field("Панель").inputValue();
    await page.evaluate(() => {
      window.EyeDropper = undefined;
    });
    await pipette("Панель").click();
    await page.getByRole("alert").filter({ hasText: "Пипетка" }).waitFor();
    assert.equal(await field("Панель").inputValue(), before);
  });
});
