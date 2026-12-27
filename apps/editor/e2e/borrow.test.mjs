// Рисунок элемента из темы, установленной в REAPER: тот же элемент из каждой темы
// стоит рядом, щелчок берёт его в свою тему.
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { button as strip, installTheme, png } from "./themes.mjs";
import { openEditor } from "./window.mjs";

const RED = [
  [200, 40, 40],
  [230, 80, 80],
  [150, 20, 20],
];
const BLUE = [
  [40, 40, 200],
  [80, 80, 230],
  [20, 20, 150],
];

describe("рисунок из темы REAPER", () => {
  let editor;
  let page;
  let themes;
  const item = (name) => page.getByRole("menuitem", { name });
  const dialog = () => page.getByRole("alertdialog", { name: "Взять из темы REAPER" });
  const offer = (name) => dialog().getByRole("button", { name, exact: true });
  const piece = (id) => `[data-testid=stage] [data-id="${id}"]`;
  const picture = (selector) =>
    page.locator(selector).first().evaluate((node) => getComputedStyle(node).getPropertyValue("--normal"));
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  const ask = async (id) => {
    await page.locator(piece(id)).click({ button: "right" });
    await item("Взять из темы REAPER…").click();
    await dialog().waitFor();
  };

  before(async () => {
    themes = mkdtempSync(join(tmpdir(), "reaforge-themes-"));
    installTheme(themes, "Красная", {
      "Red/track_mute_off.png": strip(20, 18, RED),
      "Red/track_mute_on.png": strip(20, 18, RED),
    });
    installTheme(themes, "Синяя", {
      "Blue/200/track_mute_off.png": strip(40, 36, BLUE),
      "Blue/200/tcp_volthumb.png": png(40, 24, () => [40, 40, 200, 255]),
      "Blue/200/tcp_volbg.png": png(60, 12, () => [20, 20, 90, 255]),
    });
    installTheme(themes, "Без кнопок", { "Other/track_fx_norm.png": png(4, 4, () => [0, 0, 0, 255]) });
    editor = await openEditor({ themes });
    page = editor.page;
    await page.getByRole("navigation", { name: "Панели" }).getByRole("button", { name: "Треки", exact: true }).click();
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
    rmSync(themes, { recursive: true, force: true });
  });

  test("«Взять из темы REAPER» есть в меню кнопки, фейдера, индикатора и фона панели", async () => {
    for (const id of ["mute", "volume", "meter"]) {
      await page.locator(piece(id)).click({ button: "right" });
      await item("Взять из темы REAPER…").waitFor();
      await page.keyboard.press("Escape");
      await page.getByRole("menu").waitFor({ state: "hidden" });
    }
    // Свободное место панели — её фон.
    const board = await page.locator("[data-testid=stage] [data-panel=Track]").first().boundingBox();
    const meter = await page.locator(piece("meter")).boundingBox();
    await page.mouse.click(meter.x - 3, board.y + board.height - 3, { button: "right" });
    await item("Взять из темы REAPER…").waitFor();
    await page.keyboard.press("Escape");
    await page.getByRole("menu").waitFor({ state: "hidden" });
  });

  test("фейдер берётся целиком: жёлоб и движок", async () => {
    const thumb = `${piece("volume")} .rf-thumb`;
    const before = await picture(thumb);
    await ask("volume");
    assert.equal(await offer("Красная").count(), 0, "в красной теме фейдера нет");
    assert.equal(await offer("Синяя").getByRole("img").count(), 2);
    await offer("Синяя").click();
    await dialog().waitFor({ state: "hidden" });
    await until(async () => (await picture(thumb)) !== before, "движок прежний");
    await undo();
    await until(async () => (await picture(thumb)) === before, "движок не вернулся");
  });

  test("рядом стоят только темы, в которых такая кнопка есть", async () => {
    await ask("mute");
    await offer("Красная").waitFor();
    await offer("Синяя").waitFor();
    assert.equal(await offer("Без кнопок").count(), 0);
    // У каждой темы виден сам рисунок.
    assert.ok((await offer("Красная").getByRole("img").count()) > 0);
    await dialog().getByRole("button", { name: "Отмена", exact: true }).click();
    await dialog().waitFor({ state: "hidden" });
  });

  test("отказ ничего не меняет", async () => {
    const before = await picture(piece("mute"));
    await ask("mute");
    await page.keyboard.press("Escape");
    await dialog().waitFor({ state: "hidden" });
    assert.equal(await picture(piece("mute")), before);
  });

  test("щелчок по теме берёт её кнопку, отмена возвращает прежнюю одним шагом", async () => {
    const before = await picture(piece("mute"));
    await ask("mute");
    await offer("Красная").click();
    await dialog().waitFor({ state: "hidden" });
    await until(async () => (await picture(piece("mute"))) !== before, "кнопка прежняя");
    const red = await picture(piece("mute"));
    // Взятое можно сменить другой темой и вернуть обычный вид.
    await ask("mute");
    await offer("Синяя").click();
    await until(async () => ![before, red].includes(await picture(piece("mute"))), "кнопка не сменилась");
    await page.locator(piece("mute")).click({ button: "right" });
    await item("Вернуть обычную иконку").waitFor();
    await page.keyboard.press("Escape");
    await undo();
    await until(async () => (await picture(piece("mute"))) === red, "вернулась не красная");
    await undo();
    await until(async () => (await picture(piece("mute"))) === before, "вернулась не прежняя");
  });

  test("кнопка, которой нет ни в одной теме, говорит об этом", async () => {
    await ask("solo");
    await dialog().getByText("Ни в одной установленной теме такого рисунка нет").waitFor();
    await dialog().getByRole("button", { name: "Отмена", exact: true }).click();
    await dialog().waitFor({ state: "hidden" });
  });
});
