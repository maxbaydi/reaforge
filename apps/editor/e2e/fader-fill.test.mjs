// Заливка фейдера: от начала хода до движка тянется полоса. В REAPER её рисует
// длинный выступ движка; на холсте она обрезана у начала фейдера.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { recipe } from "./recipe.mjs";
import { dataFolder, openEditor } from "./window.mjs";

/** Программа записывает несохранённую тему с задержкой, в миллисекундах. */
const SAVED_AFTER = 1200;
const FILLED = "Заливка до движка";

describe("заливка фейдера", () => {
  let data;
  let editor;
  let page;
  let act;
  const fader = () => page.locator('[data-testid=stage] [data-panel=Track] [data-id="volume"]').first();
  /** Где видна картинка движка: её место за вычетом того, что обрезано. */
  const shown = () =>
    fader().evaluate((element) => {
      const thumb = element.querySelector(".rf-thumb");
      const [own, box] = [element.getBoundingClientRect(), thumb.getBoundingClientRect()];
      const clip = getComputedStyle(thumb).clipPath;
      const inset = clip.startsWith("inset(") ? clip.slice(6, -1).split(" ").map(parseFloat) : [0, 0, 0, 0];
      const scale = box.width / thumb.offsetWidth;
      const hidden = (inset[3] ?? inset[1] ?? inset[0]) * scale;
      return { left: box.left + hidden - own.left, right: box.right - own.left, width: own.width, drawn: box.width };
    });
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(`${message}: ${JSON.stringify(await shown())}`);
  };
  const skins = async () => {
    await page.waitForTimeout(SAVED_AFTER);
    const text = readFileSync(join(data.path, "recovery", "new.reaforge.json"), "utf8");
    return JSON.parse(text).art.skins;
  };

  before(async () => {
    data = dataFolder();
    editor = await openEditor({ data: data.path });
    page = editor.page;
    act = recipe(page);
  });

  after(async () => {
    await editor?.close();
    data?.remove();
  });

  test("обычный движок короче фейдера и ничем не обрезан", async () => {
    await act.look("Треки", "volume");
    const thumb = await shown();
    assert.ok(thumb.drawn < thumb.width, JSON.stringify(thumb));
    assert.ok(thumb.left > 0 && thumb.right < thumb.width, JSON.stringify(thumb));
    assert.equal(await act.field(FILLED).isChecked(), false);
  });

  test("заливка начинается у края фейдера и доходит до движка", async () => {
    await act.set(FILLED, true);
    // Картинка движка теперь длиннее фейдера, а видна только от его начала.
    await until(async () => (await shown()).drawn > (await shown()).width, "заливки нет");
    const thumb = await shown();
    assert.ok(Math.abs(thumb.left) < 1.5, `заливка начинается на ${thumb.left}`);
    assert.ok(thumb.right > thumb.width * 0.3 && thumb.right <= thumb.width + 3, JSON.stringify(thumb));
  });

  test("цвет заливки — настройка того же вида", async () => {
    await act.set("Цвет заливки", "Запись");
    const fill = (await skins()).find((skin) => skin.fader?.filled);
    assert.ok(fill, "вид с заливкой не записан");
    assert.equal(fill.fader.fill, "record");
  });

  test("ширина заливки — отдельная настройка: полоса может быть уже движка", async () => {
    const picture = () => fader().locator(".rf-thumb").evaluate((thumb) => getComputedStyle(thumb).getPropertyValue("--normal"));
    const before = await picture();
    await act.set("Ширина заливки", 0.3);
    await until(async () => (await picture()) !== before, "картинка движка прежняя");
    const fill = (await skins()).find((skin) => skin.fader?.filled);
    assert.equal(fill.fader["fill-width"], 0.3);
    // Клавиши в поле ввода отменяют набор в нём самом: отмена — кнопкой.
    await page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
    await until(async () => (await picture()) === before, "ширина заливки не вернулась");
    assert.equal((await skins()).find((skin) => skin.fader?.filled).fader["fill-width"], 0);
  });

  test("среди картинок элемента движок с заливкой не длиннее остальных", async () => {
    const pictures = act.inspector.locator(".states .rf-picture.rf-handle");
    await pictures.first().waitFor();
    const widths = await pictures.evaluateAll((all) => all.map((picture) => picture.offsetWidth));
    assert.ok(widths.every((width) => width <= 56), `ширины картинок: ${widths}`);
  });

  test("отмена убирает заливку", async () => {
    await page.keyboard.press("Control+z");
    await page.keyboard.press("Control+z");
    await until(async () => (await shown()).drawn < (await shown()).width, "заливка осталась");
    assert.equal(await act.field(FILLED).isChecked(), false);
  });
});
