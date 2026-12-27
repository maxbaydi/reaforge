// Мелочи, из которых складывается удобство: Esc, место прокрутки, меню рядом с
// предметом, понятный выбор основы.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

describe("удобство окна", () => {
  let data;
  let editor;
  let page;
  const stage = () => page.locator("[data-testid=stage]");
  const piece = (panel, id) => stage().locator(`[data-panel=${panel}]`).first().locator(`[data-id="${id}"]`);
  const button = (name) => page.getByRole("button", { name, exact: true });
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const menu = () => page.getByRole("menu");
  const dialog = () => page.getByRole("alertdialog");
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  const close = async () => {
    await page.keyboard.press("Escape");
    await menu().waitFor({ state: "hidden" });
  };
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  /** Общая площадь двух прямоугольников. */
  const overlap = (a, b) => {
    const side = (from, length, other, size) => Math.min(from + length, other + size) - Math.max(from, other);
    return Math.max(0, side(a.x, a.width, b.x, b.width)) * Math.max(0, side(a.y, a.height, b.y, b.height));
  };

  before(async () => {
    data = dataFolder({ advanced: true, single: false });
    editor = await openEditor({ data: data.path });
    page = editor.page;
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
    data.remove();
  });

  test("основы новой темы видно до выбора, Esc закрывает окно", async () => {
    await button("Новый").click();
    await dialog().waitFor();
    for (const name of ["Из шаблона", "Атриум", "Студия", "Куб", "Из открытой темы"]) {
      const strip = dialog().getByRole("button", { name, exact: true }).locator(".strip i");
      assert.ok((await strip.count()) > 4, `у основы «${name}» не видно цветов`);
    }
    await page.keyboard.press("Escape");
    await dialog().waitFor({ state: "hidden" });
  });

  test("тема на основе готовой получает своё имя", async () => {
    const name = page.getByLabel("Имя темы");
    await button("Новый").click();
    await button("Атриум").click();
    // С чужим именем новую тему легко записать поверх старой.
    await until(async () => (await name.inputValue()) === "Атриум 2", `имя «${await name.inputValue()}»`);
  });

  test("Esc отменяет и вопрос о сохранении", async () => {
    await page.getByLabel("Имя темы").fill("Проба");
    await button("Новый").click();
    await dialog().getByRole("button", { name: "Не сохранять", exact: true }).waitFor();
    await page.keyboard.press("Escape");
    await dialog().waitFor({ state: "hidden" });
    assert.equal(await page.getByLabel("Имя темы").inputValue(), "Проба");
  });

  test("у каждой вкладки своё место прокрутки", async () => {
    const sections = () => page.locator(".inspector .sections");
    const top = () => sections().evaluate((node) => node.scrollTop);
    await piece("Track", "mute").click();
    await tab("Тема");
    await until(async () => (await sections().evaluate((node) => node.scrollHeight)) > 1500, "вкладка коротка");
    const box = await sections().boundingBox();
    await page.mouse.move(box.x + 8, box.y + 200);
    await page.mouse.wheel(0, 700);
    await until(async () => (await top()) > 600, "не прокрутилось");
    const place = await top();
    await tab("Показ");
    await until(async () => (await top()) === 0, "новая вкладка открылась не сначала");
    await tab("Тема");
    await until(async () => Math.abs((await top()) - place) < 2, `место потеряно: ${await top()} вместо ${place}`);
  });

  test("меню не закрывает то, что меняют", async () => {
    for (const [panel, id] of [["Track", "mute"], ["Mixer", "volume"], ["Transport", "play"], ["Mixer", "label"]]) {
      const target = piece(panel, id);
      await target.click({ button: "right" });
      await menu().getByRole("heading", { level: 1 }).waitFor();
      await until(
        async () => overlap(await menu().boundingBox(), await target.boundingBox()) === 0,
        `меню закрыло «${id}»`,
      );
      const box = await menu().boundingBox();
      const [width, height] = await page.evaluate(() => [innerWidth, innerHeight]);
      assert.ok(box.x >= 0 && box.y >= 0 && box.x + box.width <= width && box.y + box.height <= height, id);
      await close();
    }
  });

  test("меню не прыгает под рукой, когда в нём что-то раскрылось", async () => {
    // Внизу окна места под меню меньше всего.
    await piece("Mixer", "mute").click({ button: "right" });
    const title = menu().getByRole("heading", { level: 1 });
    await title.waitFor();
    await page.waitForTimeout(200);
    const top = async () => Math.round((await title.boundingBox()).y);
    const before = await top();
    await menu().getByRole("button", { name: "Все цвета", exact: true }).click();
    await menu().locator(".colors").waitFor();
    assert.equal(await top(), before, "меню сдвинулось, когда раскрылись цвета");
    await menu().getByRole("button", { name: "Текст", exact: true }).first().click();
    await menu().getByRole("button", { name: "Сделать так у всех", exact: true }).waitFor();
    assert.equal(await top(), before, "меню сдвинулось из-за новой строки");
    const box = await menu().boundingBox();
    assert.ok(box.y + box.height <= (await page.evaluate(() => innerHeight)), "меню вышло за окно");
    await close();
    await undo();
  });

  test("меню фона начинается с главного, рисунки — в одной строке", async () => {
    // Слева от индикатора под рядами кнопок у трека свободно.
    await piece("Track", "meter").scrollIntoViewIfNeeded();
    const [board, meter] = [
      await stage().locator("[data-panel=Track]").first().boundingBox(),
      await piece("Track", "meter").boundingBox(),
    ];
    await page.mouse.click(meter.x - 3, board.y + board.height - 3, { button: "right" });
    await menu().getByRole("heading", { name: "Фон панели", exact: true }).waitFor();
    const replace = menu().getByRole("menuitem", { name: /Заменить рисунок/ });
    assert.equal(await replace.count(), 1);
    await replace.click();
    await until(async () => (await replace.count()) > 2, "состояния не раскрылись");
    await close();
  });

  test("выбранный фон дорожки не закрывает клипы", async () => {
    const lane = stage().locator(".row-lane").nth(1);
    const clip = lane.locator(".clip").first();
    await clip.scrollIntoViewIfNeeded();
    const isSeen = () =>
      clip.evaluate((node) => {
        const { x, y, width, height } = node.getBoundingClientRect();
        return node.contains(document.elementFromPoint(x + width / 2, y + height / 2));
      });
    assert.ok(await isSeen());
    const box = await lane.boundingBox();
    await page.mouse.click(box.x + 4, box.y + box.height / 2);
    await stage().locator(".ground[data-chosen=true]").first().waitFor();
    assert.ok(await isSeen(), "клип пропал под фоном дорожки");
  });

  test("длинное название цвета обрезано с многоточием и видно в подсказке", async () => {
    await piece("Track", "meter").click();
    const swatch = page.locator(".inspector").getByRole("button", { name: "Средне", exact: true });
    const name = swatch.locator("span");
    assert.equal(await name.evaluate((node) => getComputedStyle(node).textOverflow), "ellipsis");
    assert.equal(await swatch.getAttribute("title"), "Индикатор: средне");
  });

  test("под указателем подсвечено только то, что выберет щелчок", async () => {
    const framed = () =>
      stage()
        .locator(".spot")
        .evaluateAll((nodes) => nodes.filter((node) => getComputedStyle(node).boxShadow.includes("inset")).length);
    await piece("Track", "mute").hover();
    await page.waitForTimeout(100);
    assert.equal(await framed(), 0, "вместе с треком подсвечено место вокруг");
    await stage().locator(".bar .word").first().hover();
    await until(async () => (await framed()) === 1, "подсвечено не одно место");
  });
});
