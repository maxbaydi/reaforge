// Набор в полях: окно получает правки с опозданием, и запоздавшая запись не должна
// стирать то, что уже набрано дальше.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { openEditor } from "./window.mjs";

/** Между буквами, в миллисекундах: так набирают быстро. */
const FAST = 30;
/** Во столько раз страница медленнее: на слабом компьютере записи опаздывают. */
const SLOW = 14;

describe("набор в полях", () => {
  let editor;
  let page;
  let slowdown;
  const button = (name) => page.getByRole("button", { name, exact: true });
  const field = (name) => page.getByLabel(name, { exact: true });
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  /** Набирает вместо прежнего и ждёт, пока окно догонит. */
  const type = async (input, text) => {
    await input.click();
    await page.keyboard.press("Control+a");
    await slowdown(SLOW);
    await page.keyboard.type(text, { delay: FAST });
    await page.waitForTimeout(300);
    await slowdown(1);
    return input.inputValue();
  };

  before(async () => {
    editor = await openEditor();
    page = editor.page;
    const session = await page.context().newCDPSession(page);
    slowdown = (rate) => session.send("Emulation.setCPUThrottlingRate", { rate });
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
  });

  test("поиск не теряет букв", async () => {
    const finder = field("Найти элемент");
    for (const words of ["мьют микшер", "громкость мастера", "toolbar save mute solo"]) {
      assert.equal(await type(finder, words), words);
    }
    // Очистка приходит не из поля, поэтому видна в нём сразу.
    await finder.press("Escape");
    await until(async () => (await finder.inputValue()) === "", "Esc не очистил поле");
    await type(finder, "соло");
    await button("Очистить поиск").click();
    await until(async () => (await finder.inputValue()) === "", "крестик не очистил поле");
  });

  test("имя темы набирается целиком и отменяется", async () => {
    const name = field("Имя темы");
    const before = await name.inputValue();
    const typed = "Северное сияние над студией";
    assert.equal(await type(name, typed), typed);
    await name.press("Enter");
    await button("Отменить").click();
    await until(async () => (await name.inputValue()) === before, "прежнее имя не вернулось");
    await button("Повторить").click();
    await until(async () => (await name.inputValue()) === typed, "новое имя не вернулось");
    await button("Отменить").click();
  });

  test("число можно набрать с нулём после точки", async () => {
    await page.locator('[data-testid=stage] [data-id="mute"]').click();
    const width = field("Ширина");
    const before = await width.inputValue();
    // «30.» — ещё не число, и браузер сообщает о пустом поле. Перерисовка в этот
    // миг не должна вернуть «30»: точка пропала бы.
    for (const number of ["30.05", "29.75", "30.05", "28.5", "30.05", "31"]) {
      assert.equal(await type(width, number), number);
    }
    // Пустое поле — ещё не число: элемент остаётся прежним, а поле — вспоминает.
    await width.click();
    await page.keyboard.press("Control+a");
    await page.keyboard.press("Delete");
    assert.equal(await width.inputValue(), "");
    await width.press("Tab");
    await until(async () => (await width.inputValue()) === "31", "число не вернулось");
    // Всё, что набрано, пока поле не покинули, — один шаг отмены.
    await button("Отменить").click();
    await until(async () => (await width.inputValue()) === before, "прежняя ширина не вернулась");
  });

  test("число за пределами заменяется ближайшим", async () => {
    const radius = field("Скругление");
    await type(radius, "99");
    const most = await radius.getAttribute("max");
    await until(async () => (await radius.inputValue()) === most, "предел не действует");
    await button("Отменить").click();
  });

  test("поле показывает то, что выбрано", async () => {
    const width = field("Ширина");
    const mute = await width.inputValue();
    await page.locator('[data-testid=stage] [data-id="label"]').click();
    await until(async () => (await width.inputValue()) !== mute, "ширина прежнего элемента");
    await page.locator('[data-testid=stage] [data-id="mute"]').click();
    await until(async () => (await width.inputValue()) === mute, "ширина не вернулась");
  });

  test("ползунок не отскакивает из-под мыши", async () => {
    const slider = field("Скругление, ползунок");
    const box = await slider.boundingBox();
    const [y, from, to] = [box.y + box.height / 2, box.x + 12, box.x + box.width - 30];
    // Каждую запись в ползунок, пока его ведут, считает страница.
    await slider.evaluate((node) => {
      const own = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value");
      window.writes = 0;
      Object.defineProperty(node, "value", {
        configurable: true,
        get: () => own.get.call(node),
        set: (value) => {
          window.writes += 1;
          own.set.call(node, value);
        },
      });
    });
    await slowdown(SLOW);
    await page.mouse.move(from, y);
    await page.mouse.down();
    await page.mouse.move(to, y, { steps: 25 });
    await page.mouse.up();
    await page.waitForTimeout(300);
    await slowdown(1);
    assert.equal(await page.evaluate(() => window.writes), 0, "ползунок переписан во время движения");
    assert.equal(await slider.inputValue(), await field("Скругление").inputValue());
    assert.ok(Number(await slider.inputValue()) > 5);
    await slider.evaluate((node) => delete node.value);
  });

  test("число рядом с ползунком набирается целиком", async () => {
    await page.getByRole("navigation", { name: "Панели" }).getByRole("button", { name: "Транспорт", exact: true }).click();
    await page.getByRole("tab", { name: "Показ", exact: true }).click();
    const width = page.locator(".inspector").getByLabel("Ширина", { exact: true });
    // Первая цифра меньше наименьшей ширины, но это ещё не всё число.
    assert.equal(await type(width, "770"), "770");
    assert.equal(await type(width, "5"), "5");
    // Набор закончен: слишком малое число заменяется наименьшим.
    await width.press("Tab");
    const least = await width.getAttribute("min");
    await until(async () => (await width.inputValue()) === least, "наименьшая ширина не действует");
  });
});
