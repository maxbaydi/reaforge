// Свой цвет: код на виду, площадка с оттенком, точная непрозрачность. И ползунки,
// которые показывают то же число, что и поле рядом.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { openEditor } from "./window.mjs";

describe("свой цвет", () => {
  let editor;
  let page;
  const inspector = () => page.locator(".inspector");
  const field = (name) => inspector().getByLabel(name, { exact: true });
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const piece = (id) => page.locator(`[data-testid=stage] [data-id="${id}"]`);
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
  const picker = () => inspector().locator(".picker");
  /** Точка площадки: доли её ширины и высоты. */
  const spot = async (x, y) => {
    const box = await picker().locator(".tones").boundingBox();
    return [box.x + box.width * x, box.y + box.height * y];
  };

  before(async () => {
    editor = await openEditor();
    page = editor.page;
    await tab("Тема");
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
  });

  test("код цвета виден сразу и правится на месте", async () => {
    const before = await field("Панель").inputValue();
    assert.match(before, /^#[0-9a-f]{6}$/);
    // Код копируют и с решёткой, и без неё.
    await field("Панель").fill("334455");
    await until(async () => (await panel()) === "#334455", "панель прежняя");
    await field("Панель").press("Enter");
    await field("Панель").fill("#A1b2C3");
    await until(async () => (await panel()) === "#a1b2c3", "заглавные буквы не поняты");
    await field("Панель").press("Tab");
    // Недописанный код ничего не портит, а поле вспоминает прежний.
    await field("Панель").fill("#12z");
    await field("Панель").press("Tab");
    await shows("Панель", "#a1b2c3");
    assert.equal(await panel(), "#a1b2c3");
    await undo();
    await undo();
    await shows("Панель", before);
  });

  test("код набирается по буквам и не перебивается", async () => {
    await field("Акцент").click();
    await page.keyboard.press("Control+a");
    // «#ff8» — тоже цвет, и окно не должно дописывать его за пользователя.
    await page.keyboard.type("#ff8800", { delay: 40 });
    assert.equal(await field("Акцент").inputValue(), "#ff8800");
    await page.keyboard.press("Enter");
    await undo();
  });

  test("щелчок по названию цвета выделяет код: его сразу заменяют набором", async () => {
    const before = await field("Акцент").inputValue();
    await inspector().locator(".field.color").getByText("Акцент", { exact: true }).click();
    await until(
      () =>
        field("Акцент").evaluate(
          (node) => node === document.activeElement && node.selectionEnd - node.selectionStart === node.value.length,
        ),
      "код не выделен",
    );
    await page.keyboard.type("#10a0f0", { delay: 20 });
    assert.equal(await field("Акцент").inputValue(), "#10a0f0");
    await page.keyboard.press("Enter");
    await undo();
    await shows("Акцент", before);
  });

  test("цвет выбирается мышью на площадке", async () => {
    const before = await field("Панель").inputValue();
    await field("Панель").fill("#406080");
    await field("Панель").press("Enter");
    await inspector().getByRole("button", { name: "Панель: выбрать цвет", exact: true }).click();
    await picker().waitFor();
    // Справа сверху — чистый цвет того же оттенка, внизу — чёрный.
    await page.mouse.move(...(await spot(0.5, 0.5)));
    await page.mouse.down();
    await page.mouse.move(...(await spot(1, 0)), { steps: 6 });
    await until(async () => (await panel()) === "#0080ff", `не чистый цвет: ${await panel()}`);
    // За краем площадки цвет держится у края, пока кнопка нажата.
    await page.mouse.move(...(await spot(1.3, 1.4)), { steps: 6 });
    await until(async () => (await panel()) === "#000000", "низ площадки не чёрный");
    // У чёрного нет оттенка, но площадка его помнит.
    await page.mouse.move(...(await spot(1, 0)), { steps: 4 });
    await until(async () => (await panel()) === "#0080ff", "оттенок забыт");
    await page.mouse.up();
    await page.mouse.move(...(await spot(0.2, 0.8)), { steps: 3 });
    assert.equal(await panel(), "#0080ff", "кнопка отпущена, а цвет меняется");
    // Вся протяжка — один шаг отмены.
    await undo();
    await shows("Панель", "#406080");
    await undo();
    await shows("Панель", before);
  });

  test("оттенок меняется отдельно", async () => {
    await field("Панель").fill("#804040");
    await field("Панель").press("Enter");
    await picker().getByLabel("Оттенок", { exact: true }).fill("120");
    await until(async () => (await panel()) === "#408040", `не зелёный: ${await panel()}`);
    await shows("Панель", "#408040");
    await inspector().getByRole("button", { name: "Панель: выбрать цвет", exact: true }).click();
    await picker().waitFor({ state: "hidden" });
    await undo();
    await undo();
  });

  test("ползунки стоят там же, где число", async () => {
    await piece("mute").click();
    await tab("Вид");
    await field("Скругление").waitFor();
    const pairs = await inspector()
      .locator(".slider")
      .evaluateAll((rows) =>
        rows.map((row) => {
          const [slider, number] = row.querySelectorAll("input");
          return [number.ariaLabel, Number(slider.value), Number(number.value)];
        }),
      );
    assert.ok(pairs.length > 5, "ползунков мало");
    for (const [name, slider, number] of pairs) {
      assert.ok(Math.abs(slider - number) < 0.011, `«${name}»: ползунок ${slider}, а число ${number}`);
    }
  });

  test("непрозрачность задаётся числом", async () => {
    await piece("label").click();
    await inspector().getByRole("button", { name: "Цвет текста", exact: true }).click();
    const colors = inspector().locator(".colors");
    assert.equal(await colors.getByLabel("Непрозрачность", { exact: true }).inputValue(), "100");
    assert.equal(await colors.getByLabel("Непрозрачность, ползунок", { exact: true }).inputValue(), "100");
    await colors.getByLabel("Непрозрачность", { exact: true }).fill("50");
    const alpha = () =>
      piece("label").first().evaluate((node) => getComputedStyle(node).color.match(/[\d.]+/g).map(Number)[3] ?? 1);
    await until(async () => Math.abs((await alpha()) - 0.5) < 0.01, `непрозрачность ${await alpha()}`);
    // Свой цвет сохраняет непрозрачность.
    await colors.getByLabel("Свой цвет", { exact: true }).fill("#00ff00");
    await until(async () => (await alpha()) < 0.6, "непрозрачность потеряна");
    await undo();
    await undo();
  });
});
