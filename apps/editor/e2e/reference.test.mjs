// Эталон: снимок программы-образца стоит над холстом, пока по нему собирают тему.
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { openEditor } from "./window.mjs";

const SIZE = [800, 500];
/** Картинка 1×1 для эталона из файла. */
const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYPj/HwADAgH/eL9GtQAAAABJRU5ErkJggg==";

describe("эталон", () => {
  let editor;
  let page;
  const button = (name) => page.getByRole("button", { name, exact: true });
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const dialog = () => page.getByRole("alertdialog", { name: "Цвета со снимка" });
  const pane = () => page.getByRole("region", { name: "Эталон" });
  const picture = () => pane().getByRole("img", { name: "Эталон" });
  const stage = () => page.locator("[data-testid=stage]");
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  /** Вставка одноцветной картинки из буфера, как по Ctrl+V. */
  const paste = (color) =>
    page.evaluate(
      async ([fill, width, height]) => {
        const canvas = new OffscreenCanvas(width, height);
        const pen = canvas.getContext("2d");
        pen.fillStyle = fill;
        pen.fillRect(0, 0, width, height);
        const data = new DataTransfer();
        data.items.add(new File([await canvas.convertToBlob()], "shot.png", { type: "image/png" }));
        document.body.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true }));
      },
      [color, ...SIZE],
    );
  const width = async () => (await picture().boundingBox()).width;

  before(async () => {
    editor = await openEditor();
    page = editor.page;
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
  });

  test("пока эталона не просили, его нет", async () => {
    assert.equal(await pane().count(), 0);
  });

  test("вставленный снимок можно оставить эталоном над холстом", async () => {
    await paste("#204060");
    await dialog().waitFor();
    await dialog().getByRole("button", { name: "Оставить эталоном", exact: true }).click();
    await dialog().waitFor({ state: "hidden" });
    await picture().waitFor();
    const [above, below] = [await pane().boundingBox(), await stage().boundingBox()];
    assert.ok(above.y + above.height <= below.y + 1, "эталон стоит над холстом");
    assert.ok(below.height > 150, "холсту осталось место");
    await page.locator("[data-testid=stage] [data-id]").first().waitFor();
  });

  test("сначала эталон вписан по ширине, потом его можно увеличить", async () => {
    const whole = (await pane().boundingBox()).width;
    assert.ok((await width()) <= whole, "вписан");
    await pane().getByRole("button", { name: "200 %", exact: true }).click();
    await until(async () => Math.round(await width()) === SIZE[0] * 2, "не 200 %");
    await pane().getByRole("button", { name: "100 %", exact: true }).click();
    await until(async () => Math.round(await width()) === SIZE[0], "не 100 %");
    await pane().getByRole("button", { name: "Вписать", exact: true }).click();
    await until(async () => (await width()) <= whole, "не вписан");
  });

  test("новый снимок заменяет эталон, не открывая подбор цветов", async () => {
    const before = await picture().getAttribute("src");
    await paste("#806020");
    await until(async () => (await picture().getAttribute("src")) !== before, "эталон прежний");
    assert.equal(await dialog().count(), 0);
  });

  test("из эталона открывается подбор цветов, и эталон остаётся", async () => {
    await pane().getByRole("button", { name: "Цвета со снимка…", exact: true }).click();
    await dialog().waitFor();
    await dialog().getByRole("button", { name: "Отмена", exact: true }).click();
    await dialog().waitFor({ state: "hidden" });
    await picture().waitFor();
  });

  test("эталон накладывается на холст полупрозрачным и не мешает щелчкам", async () => {
    const over = () => stage().getByRole("img", { name: "Эталон поверх холста" });
    const opacity = () => over().evaluate((node) => Number(getComputedStyle(node).opacity));
    assert.equal(await over().count(), 0);
    await pane().getByRole("button", { name: "Наложить на холст", exact: true }).click();
    await over().waitFor();
    assert.equal(await opacity(), 0.5);
    // Сам эталон в панели не дублируется: она сворачивается до заголовка.
    assert.equal(await picture().count(), 0);
    // Наложенный в своём размере: 100 % снимка.
    assert.ok(Math.abs((await over().boundingBox()).width - SIZE[0]) < 1);
    // Щелчок проходит сквозь эталон к элементу холста.
    await stage().locator('[data-id="mute"]').first().click();
    await page.locator("[data-selected=mute]").waitFor();
    // Прозрачность меняется ползунком.
    const slider = pane().getByRole("slider", { name: "Прозрачность эталона" });
    await slider.evaluate((node) => {
      node.value = "0.8";
      node.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await until(async () => (await opacity()) === 0.8, "прозрачность прежняя");
  });

  test("наложенный эталон двигают мышью, пока включено «Двигать эталон»", async () => {
    const over = () => stage().getByRole("img", { name: "Эталон поверх холста" });
    const hold = pane().getByRole("button", { name: "Двигать эталон", exact: true });
    const was = await over().boundingBox();
    await hold.click();
    await page.mouse.move(was.x + 200, was.y + 100);
    await page.mouse.down();
    await page.mouse.move(was.x + 230, was.y + 115, { steps: 4 });
    await page.mouse.up();
    await until(async () => {
      const now = await over().boundingBox();
      return Math.abs(now.x - was.x - 30) < 1.5 && Math.abs(now.y - was.y - 15) < 1.5;
    }, "эталон не сдвинулся на 30 и 15 точек");
    // Увеличение меняет и наложенный эталон.
    await pane().getByRole("button", { name: "200 %", exact: true }).click();
    await until(async () => Math.abs((await over().boundingBox()).width - SIZE[0] * 2) < 1, "эталон не вырос");
    await pane().getByRole("button", { name: "100 %", exact: true }).click();
    // Без «Двигать эталон» мышь снова работает с холстом.
    await hold.click();
    await stage().locator('[data-id="solo"]').first().click();
    await page.locator("[data-selected=solo]").waitFor();
    // Снять наложение — эталон возвращается в свою панель.
    await pane().getByRole("button", { name: "Наложить на холст", exact: true }).click();
    await over().waitFor({ state: "hidden" });
    await picture().waitFor();
  });

  test("эталон прячется и возвращается с вкладки «Показ»", async () => {
    await pane().getByRole("button", { name: "Скрыть эталон", exact: true }).click();
    await pane().waitFor({ state: "hidden" });
    await tab("Показ");
    const shown = page.locator(".inspector").getByLabel("Эталон над холстом", { exact: true });
    assert.equal(await shown.isChecked(), false);
    await shown.check();
    await picture().waitFor();
    await shown.uncheck();
    await pane().waitFor({ state: "hidden" });
  });

  test("эталон из файла программа помнит до следующего запуска", async () => {
    const data = mkdtempSync(join(tmpdir(), "reaforge-reference-"));
    const file = join(data, "образец.png");
    writeFileSync(file, Buffer.from(DOT, "base64"));
    writeFileSync(join(data, "settings.json"), JSON.stringify({ reference: file }));
    const second = await openEditor({ data });
    try {
      const shown = second.page.getByRole("region", { name: "Эталон" }).getByRole("img", { name: "Эталон" });
      await shown.waitFor();
      assert.match(await shown.getAttribute("src"), /^data:image\/png;base64,/);
      // Запомненный эталон увеличивается так же, как вставленный: картинка в одну точку
      // при 400 % — четыре точки.
      await second.page.getByRole("region", { name: "Эталон" }).getByRole("button", { name: "400 %", exact: true }).click();
      const wide = async () => (await shown.boundingBox()).width;
      for (let attempt = 0; attempt < 60 && Math.abs((await wide()) - 4) > 0.5; attempt += 1) {
        await second.page.waitForTimeout(40);
      }
      assert.ok(Math.abs((await wide()) - 4) < 0.5, `ширина эталона при 400 %: ${await wide()}`);
      // Файл пропал — программа открывается без эталона и без жалоб.
      assert.deepEqual(second.errors, []);
    } finally {
      await second.close();
      rmSync(data, { recursive: true, force: true });
    }
  });

  test("пропавший файл эталона не мешает открыть программу", async () => {
    const data = mkdtempSync(join(tmpdir(), "reaforge-reference-"));
    writeFileSync(join(data, "settings.json"), JSON.stringify({ reference: join(data, "нет.png") }));
    const second = await openEditor({ data });
    try {
      await second.page.locator("[data-testid=stage] [data-id]").first().waitFor();
      assert.equal(await second.page.getByRole("region", { name: "Эталон" }).count(), 0);
      assert.equal(await second.page.getByRole("alert").count(), 0);
      assert.deepEqual(second.errors, []);
    } finally {
      await second.close();
      rmSync(data, { recursive: true, force: true });
    }
  });
});
