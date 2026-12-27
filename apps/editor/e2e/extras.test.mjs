// Картинки, которые REAPER обычно рисует сам: фон тулбара, вкладки, клавиши,
// прокрутка, окно маршрутов. Их меняют там же, где видят.
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { recipe } from "./recipe.mjs";
import { button as strip, installTheme, png } from "./themes.mjs";
import { dataFolder, openEditor } from "./window.mjs";

const RED = [200, 40, 40, 255];
const BLUE = [40, 40, 200, 255];
const GREEN = [30, 160, 60, 255];
const plain = (width, height, color) => png(width, height, () => color);

describe("картинки вне панелей", () => {
  let data;
  let themes;
  let editor;
  let page;
  let act;
  const stage = () => page.locator("[data-testid=stage]");
  const item = (name) => page.getByRole("menuitem", { name, exact: true });
  const menu = () => page.getByRole("menu");
  const tile = (name) => page.locator(`.windows [data-image="${name}"]`);
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const subject = (name) => act.inspector.getByRole("heading", { name, exact: true, level: 1 }).waitFor();
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  /** Цвет точки места на холсте: доля его ширины и высоты. */
  const color = async (place, x, y) => {
    const shot = (await place.screenshot()).toString("base64");
    return page.evaluate(
      async ([shot, x, y]) => {
        const image = new Image();
        image.src = `data:image/png;base64,${shot}`;
        await image.decode();
        const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d");
        canvas.drawImage(image, 0, 0);
        return [...canvas.getImageData(image.width * x, image.height * y, 1, 1).data];
      },
      [shot, x, y],
    );
  };
  const near = (got, wanted) => got.every((part, at) => Math.abs(part - wanted[at]) <= 6);
  const painted = (place, wanted, [x, y], message) => until(async () => near(await color(place, x, y), wanted), message);
  /** Берёт рисунок этого места из установленной темы. */
  const borrow = async () => {
    await item("Взять из темы REAPER…").click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Чужая", exact: true }).click();
    await page.getByRole("alertdialog").waitFor({ state: "hidden" });
  };

  before(async () => {
    themes = mkdtempSync(join(tmpdir(), "reaforge-themes-"));
    installTheme(themes, "Чужая", {
      "Any/toolbar_bg.png": plain(60, 20, RED),
      "Any/tab_down_sel.png": plain(40, 20, GREEN),
      "Any/piano_white_key.png": plain(60, 20, BLUE),
      "Any/piano_white_key_sel.png": plain(60, 20, GREEN),
      "Any/gen_mute_off.png": strip(20, 20, [RED, RED, RED].map((color) => color.slice(0, 3))),
    });
    data = dataFolder({ advanced: false, single: false });
    editor = await openEditor({ data: data.path, themes });
    page = editor.page;
    act = recipe(page);
  });

  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
    data.remove();
    rmSync(themes, { recursive: true, force: true });
  });

  test("фон тулбара меняют рисунком прямо на холсте и возвращают обратно", async () => {
    const toolbar = stage().locator(".reaper .toolbar");
    const free = { position: { x: 6, y: 72 } };
    await toolbar.click(free);
    // Пока рисунка нет, место красится цветом, и правка предлагает рисунок.
    await act.inspector.getByRole("button", { name: "Рисунок вместо цвета", exact: true }).waitFor();
    const before = await color(toolbar, 0.98, 0.95);
    await toolbar.click({ button: "right", ...free });
    await borrow();
    await subject("Фон тулбара");
    await painted(toolbar, RED, [0.98, 0.95], "фон тулбара не сменился");
    // Кнопки остаются поверх рисунка и по-прежнему нажимаются.
    await stage().locator("[data-image=toolbar_save]").click();
    await subject("Сохранить");
    await toolbar.click(free);
    await subject("Фон тулбара");
    await toolbar.click({ button: "right", ...free });
    await item("Вернуть обычный рисунок").click();
    await painted(toolbar, before, [0.98, 0.95], "прежний фон не вернулся");
  });

  test("вкладка получает свой рисунок, соседняя остаётся прежней", async () => {
    const tabs = stage().locator(".reaper .docker .tab");
    const other = await color(tabs.nth(1), 0.05, 0.5);
    await tabs.first().click({ button: "right", position: { x: 3, y: 8 } });
    await borrow();
    await subject("Вкладка внизу, выделено");
    await painted(tabs.first(), GREEN, [0.05, 0.5], "вкладка не сменилась");
    assert.ok(near(await color(tabs.nth(1), 0.05, 0.5), other), "соседняя вкладка изменилась");
    await undo();
  });

  test("белые клавиши рисуются по отдельности, чёрные остаются поверх", async () => {
    const piano = stage().locator(".midi-editor .piano").first();
    assert.equal(await piano.locator(".white-key").count(), 0, "без рисунка клавиши — один фон");
    await piano.click({ button: "right", position: { x: 80, y: 4 } });
    await borrow();
    await subject("Белая клавиша");
    // На холсте 14 полутонов: восемь белых клавиш, крайние видны не целиком.
    await until(async () => (await piano.locator(".white-key").count()) >= 8, "клавиш нет");
    const boxes = await piano.locator(".white-key").evaluateAll((keys) =>
      keys.map((key) => key.getBoundingClientRect()).map(({ y, height }) => ({ y, height })),
    );
    boxes.sort((one, other) => one.y - other.y);
    for (const [above, below] of boxes.slice(1).map((box, at) => [boxes[at], box])) {
      assert.ok(Math.abs(above.y + above.height - below.y) < 1, "между клавишами щель");
    }
    await painted(piano, BLUE, [0.9, 0.5], "белая клавиша не сменилась");
    await piano.locator(".black-key").first().click();
    await undo();
    await until(async () => (await piano.locator(".white-key").count()) === 0, "клавиши не вернулись");
  });

  test("прокрутка аранжировки и редактора MIDI правятся отдельно", async () => {
    const thumb = (name) => stage().locator(`.scroll.across[data-image=${name}] .thumb .body`).first();
    const image = (name) => thumb(name).evaluate((node) => getComputedStyle(node).backgroundImage);
    await stage().locator(".scroll.across[data-image=scrollbar_2]").click();
    await subject("Прокрутка аранжировки");
    const [arrange, midi] = [await image("scrollbar_2"), await image("scrollbar_3")];
    await stage().locator(".scroll.across[data-image=scrollbar_2]").click({ button: "right" });
    await menu().getByRole("button", { name: "Акцент", exact: true }).first().click();
    await page.keyboard.press("Escape");
    await menu().waitFor({ state: "hidden" });
    await until(async () => (await image("scrollbar_2")) !== arrange, "прокрутка аранжировки прежняя");
    assert.equal(await image("scrollbar_3"), midi, "прокрутка MIDI изменилась тоже");
    // Форма — среди главных настроек.
    for (const name of ["Ползунок", "Дорожка", "Скругление", "Отступ от края"]) {
      assert.ok((await act.inspector.getByLabel(name, { exact: true }).count()) >= 1, name);
    }
    await undo();
    await until(async () => (await image("scrollbar_2")) === arrange, "отмена не вернула прокрутку");
  });

  test("кнопка окна маршрутов видна под холстом и меняется", async () => {
    const mute = tile("gen_mute_off");
    // Пока её не меняли, REAPER берёт кнопку трека — она здесь и показана.
    assert.match(await mute.getAttribute("title"), /REAPER/);
    await mute.click({ button: "right" });
    await item("Заменить иконку…").waitFor();
    await borrow();
    await subject("Мьют, выключено");
    await until(async () => !/REAPER/.test(await mute.getAttribute("title")), "кнопка прежняя");
    await undo();
  });

  test("метка выделенного клипа встаёт на его угол", async () => {
    const mark = stage().locator(".selected-mark");
    assert.equal(await mark.count(), 0);
    await tile("item_seldot").click({ button: "right" });
    await menu().getByRole("button", { name: "Акцент", exact: true }).first().click();
    await page.keyboard.press("Escape");
    await menu().waitFor({ state: "hidden" });
    await mark.first().waitFor();
    await act.button("Вернуть, как рисует REAPER").click();
    await until(async () => (await mark.count()) === 0, "метка осталась");
  });

  test("фон группы транспорта ложится под его надписи", async () => {
    const rate = stage().locator('[data-panel=Transport] [data-id="rate"]').first();
    const has = async () => (await rate.locator("> .rf-image").count()) === 1;
    assert.equal(await has(), false);
    await tile("transport_group_bg").click({ button: "right" });
    await menu().getByRole("button", { name: "Акцент", exact: true }).first().click();
    await page.keyboard.press("Escape");
    await until(has, "фона нет");
    await undo();
  });

  test("под мышью плитки стоят на месте", async () => {
    const places = () =>
      page.locator(".windows .tile").evaluateAll((tiles) =>
        tiles.map((tile) => tile.getBoundingClientRect()).map(({ x, y, width }) => [x, y, width].map(Math.round)),
      );
    await tile("piano_white_key_sel").scrollIntoViewIfNeeded();
    const before = await places();
    for (const name of ["piano_white_key", "piano_white_key_sel", "piano_black_key"]) {
      await tile(name).hover();
      assert.deepEqual(await places(), before, name);
    }
  });

  test("вид открытой вкладки не достаётся закрытой", async () => {
    await tile("tab_down_sel").click();
    await act.button("Добавить фон со скруглением").click();
    await act.button("Вернуть, как рисует REAPER").waitFor();
    await tile("tab_down").click();
    await subject("Вкладка внизу");
    await act.button("Добавить фон со скруглением").waitFor();
    await undo();
  });

  test("редкие картинки свёрнуты, а поиск находит любую", async () => {
    assert.equal(await tile("tcp_infoblock_mute").isVisible(), false);
    await page.locator(".windows summary", { hasText: "Сведения о треке" }).click();
    await tile("tcp_infoblock_mute").waitFor({ state: "visible" });
    await page.getByLabel("Найти элемент", { exact: true }).fill("чёрная клавиша");
    await page.keyboard.press("Enter");
    await subject("Чёрная клавиша");
    await page.getByLabel("Найти элемент", { exact: true }).fill("");
  });
});
