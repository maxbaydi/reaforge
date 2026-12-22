// Порядок слоёв: строки списка перетаскиваются, а на холсте ряд встаёт между рядами.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

describe("порядок слоёв", () => {
  let data;
  let editor;
  let page;
  const layers = () => page.getByRole("list", { name: "Слои" });
  const row = (name) => layers().getByRole("button", { name, exact: true }).first();
  const names = async () =>
    (await layers().locator("[data-layer]").allTextContents()).map((name) => name.trim());
  const strip = () => page.locator("[data-testid=stage] [data-panel=Mixer]").first();
  const piece = (id) => strip().locator(`[data-id="${id}"]`);
  const slot = () => layers().locator(".landing:visible");
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true });
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  /** Берёт строку и держит её у другой: `at` — доля высоты, `indent` — отступ слева. */
  const hold = async (from, to, at, indent = 60) => {
    await from.scrollIntoViewIfNeeded();
    const start = await from.boundingBox();
    await page.mouse.move(start.x + 40, start.y + start.height / 2);
    await page.mouse.down();
    await page.mouse.move(start.x + 44, start.y + start.height / 2 + 6);
    await to.scrollIntoViewIfNeeded();
    const line = await to.evaluate((node) => {
      const { x, y, height } = node.closest("li").getBoundingClientRect();
      return { x, y, height };
    });
    await page.mouse.move(line.x + indent, line.y + line.height * at, { steps: 4 });
  };
  const drop = async (...place) => {
    await hold(...place);
    await slot().waitFor();
    await page.mouse.up();
    await slot().waitFor({ state: "hidden" });
  };
  const goes = async (first, second) => {
    const known = await names();
    return known.indexOf(first) < known.indexOf(second);
  };

  before(async () => {
    data = dataFolder({ advanced: true, single: false });
    editor = await openEditor({ data: data.path });
    page = editor.page;
    await piece("mute").click();
    await row("Мьют").waitFor();
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
    data.remove();
  });

  test("ряд переезжает выше соседнего", async () => {
    await until(() => goes("Уровень", "Кнопки"), "список слоёв не заполнился");
    await drop(row("Кнопки"), row("Уровень"), 0.2);
    await until(() => goes("Кнопки", "Уровень"), "порядок прежний");
    const [mute, fader] = await Promise.all(["mute", "volume"].map((id) => piece(id).boundingBox()));
    assert.ok(mute.y + mute.height <= fader.y, "кнопки не поднялись над фейдером");
    // Перенесённое остаётся выделенным, вся правка — один шаг.
    assert.equal(await row("Кнопки").getAttribute("aria-pressed"), "true");
    await undo().click();
    await until(() => goes("Уровень", "Кнопки"), "отмена не вернула порядок");
  });

  test("элемент ложится в другой ряд", async () => {
    await drop(row("Запись"), row("Маршрут"), 0.8);
    const known = await names();
    assert.equal(known[known.indexOf("Маршрут") + 1], "Запись");
    const [record, fx] = await Promise.all(["recarm", "fx"].map((id) => piece(id).boundingBox()));
    assert.ok(record.x < fx.x && Math.abs(record.y - fx.y) < 4, "запись не встала в ряд");
    await undo().click();
  });

  test("у последней строки ряда левый край означает «после ряда»", async () => {
    await drop(row("Мьют"), row("Запись"), 0.8, 8);
    const known = await names();
    assert.equal(known[known.indexOf("Запись") + 1], "Мьют");
    // Мьют вышел из ряда: он ниже соло, а не правее.
    const [mute, solo] = await Promise.all(["mute", "solo"].map((id) => piece(id).boundingBox()));
    assert.ok(mute.y >= solo.y + solo.height - 1, "мьют остался в ряду");
    await undo().click();
  });

  test("несколько строк переезжают вместе", async () => {
    await row("Мьют").click();
    await row("Соло").click({ modifiers: ["Shift"] });
    await drop(row("Соло"), row("Маршруты"), 0.8);
    const known = await names();
    const at = known.indexOf("Маршруты");
    assert.deepEqual(known.slice(at, at + 3), ["Маршруты", "Мьют", "Соло"]);
    await undo().click();
  });

  test("щелчок и возврат на место ничего не меняют", async () => {
    const known = await names();
    await row("Соло").click();
    assert.equal(await row("Соло").getAttribute("aria-pressed"), "true");
    const places = () =>
      strip()
        .locator("[data-id]")
        .evaluateAll((all) => all.map((node) => [node.dataset.id, node.style.left, node.style.top].join()));
    const before = await places();
    await hold(row("Мьют"), row("Уровень"), 0.2);
    await slot().waitFor();
    await page.keyboard.press("Escape");
    await slot().waitFor({ state: "hidden" });
    await page.mouse.up();
    assert.deepEqual(await names(), known);
    assert.deepEqual(await places(), before);
    assert.ok(await undo().isDisabled(), "появился лишний шаг отмены");
    // Ряд нельзя положить в самого себя: места там не показано.
    await hold(row("Кнопки"), row("Соло"), 0.8);
    assert.equal(await slot().count(), 0);
    await page.mouse.up();
    assert.deepEqual(await names(), known);
  });

  test("на холсте ряд встаёт между рядами", async () => {
    await row("Кнопки").click();
    const mute = await piece("mute").boundingBox();
    const fader = await piece("volume").boundingBox();
    await page.mouse.move(mute.x + mute.width / 2, mute.y + mute.height / 2);
    await page.mouse.down();
    await page.mouse.move(mute.x + mute.width / 2, mute.y - 10, { steps: 3 });
    await page.mouse.move(fader.x + fader.width / 2, fader.y + 3, { steps: 6 });
    await page.mouse.up();
    await until(() => goes("Кнопки", "Уровень"), "ряд не встал над фейдером");
    const known = await names();
    // Ряд остался в колонке, а не попал внутрь соседнего.
    assert.equal(known[known.indexOf("Уровень") + 1], "Громкость");
    await undo().click();
  });
});
