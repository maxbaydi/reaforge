// Цвета со снимка: вставить картинку, получить палитру, уточнить её щелчками.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { openEditor } from "./window.mjs";

/** Полосы снимка: цвет и доля высоты. */
const BANDS = [
  ["#2b2c31", 40],
  ["#34363a", 26],
  ["#e6e7ea", 6],
  ["#f0c93f", 6],
  ["#e8694a", 6],
  ["#367bda", 6],
  ["#c0ffee", 10],
];

describe("цвета со снимка", () => {
  let editor;
  let page;
  const button = (name) => page.getByRole("button", { name, exact: true });
  const dialog = () => page.getByRole("alertdialog", { name: "Цвета со снимка" });
  const field = (name) => page.locator(".inspector").getByLabel(name, { exact: true });
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  /** Вставка картинки из буфера, как по Ctrl+V. */
  const paste = () =>
    page.evaluate(async (bands) => {
      const [width, height] = [800, 500];
      const canvas = new OffscreenCanvas(width, height);
      const pen = canvas.getContext("2d");
      let top = 0;
      for (const [color, share] of bands) {
        pen.fillStyle = color;
        pen.fillRect(0, top, width, (height * share) / 100);
        top += (height * share) / 100;
      }
      const data = new DataTransfer();
      data.items.add(new File([await canvas.convertToBlob()], "shot.png", { type: "image/png" }));
      document.body.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true }));
    }, BANDS);
  /** Цвет, который окно собирается дать назначению. */
  const draft = (role) => dialog().getByRole("button", { name: role, exact: true }).getAttribute("data-color");
  const found = (role, color) =>
    until(async () => (await draft(role)) === color, `«${role}» не ${color}`);
  /** Щелчок по полосе снимка. */
  const pick = async (color) => {
    const box = await dialog().getByRole("img", { name: "Снимок" }).boundingBox();
    const at = BANDS.findIndex(([known]) => known === color);
    const before = BANDS.slice(0, at).reduce((sum, [, share]) => sum + share, 0);
    await page.mouse.click(box.x + box.width / 3, box.y + (box.height * (before + BANDS[at][1] / 2)) / 100);
  };
  const saved = {};

  before(async () => {
    editor = await openEditor();
    page = editor.page;
    await page.getByRole("tab", { name: "Тема", exact: true }).click();
    for (const name of ["Основа", "Соло", "Акцент"]) saved[name] = await field(name).inputValue();
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
  });

  test("окно объясняет, откуда взять снимок", async () => {
    await button("Цвета со снимка…").click();
    await dialog().getByText("Ctrl+V").waitFor();
    await dialog().getByRole("button", { name: "Выбрать файл…", exact: true }).waitFor();
    assert.ok(await dialog().getByRole("button", { name: "Применить", exact: true }).isDisabled());
    await page.keyboard.press("Escape");
    await dialog().waitFor({ state: "hidden" });
  });

  test("вставленный снимок сам даёт палитру", async () => {
    // Указатель уже там, где появится снимок.
    await page.mouse.move(600, 400);
    await paste();
    await dialog().waitFor();
    await found("Основа", "#2b2c31");
    await found("Панель", "#34363a");
    await found("Соло", "#f0c93f");
    await found("Мьют", "#e8694a");
    // Пока указатель не сдвинули, лупе показывать нечего.
    assert.equal(await dialog().locator(".loupe").isVisible(), false, "пустая лупа");
    // Тема ещё прежняя: снимок только примеряют.
    assert.equal(await field("Основа").inputValue(), saved["Основа"]);
  });

  test("щелчок по снимку уточняет цвет и переходит к следующему", async () => {
    await dialog().getByRole("button", { name: "Мьют", exact: true }).click();
    await pick("#c0ffee");
    await found("Мьют", "#c0ffee");
    // Следующее назначение выбрано само.
    await dialog().locator('[aria-pressed=true][aria-label="Соло"]').waitFor();
    await pick("#367bda");
    await found("Соло", "#367bda");
  });

  test("палитра применяется одним шагом", async () => {
    await dialog().getByRole("button", { name: "Применить", exact: true }).click();
    await dialog().waitFor({ state: "hidden" });
    await until(async () => (await field("Основа").inputValue()) === "#2b2c31", "основа прежняя");
    assert.equal(await field("Соло").inputValue(), "#367bda");
    await undo();
    for (const [name, color] of Object.entries(saved)) {
      await until(async () => (await field(name).inputValue()) === color, `«${name}» не вернулся`);
    }
  });

  test("снимок остаётся под рукой", async () => {
    await button("Цвета со снимка…").click();
    await dialog().getByRole("img", { name: "Снимок" }).waitFor();
    await found("Основа", "#2b2c31");
    await dialog().getByRole("button", { name: "Отмена", exact: true }).click();
    await dialog().waitFor({ state: "hidden" });
    assert.equal(await field("Основа").inputValue(), saved["Основа"]);
  });

  test("вставка текста снимком не считается", async () => {
    await page.evaluate(() => {
      const data = new DataTransfer();
      data.setData("text/plain", "#123456");
      document.body.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true }));
    });
    await page.waitForTimeout(300);
    assert.equal(await dialog().count(), 0);
  });
});
