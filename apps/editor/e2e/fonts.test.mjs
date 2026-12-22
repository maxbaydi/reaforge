// Шрифт темы: один выбор на всё, свой шрифт у надписи, шрифт из файла.
import assert from "node:assert/strict";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";

import { chooseFile } from "./choose.mjs";
import { dataFolder, openEditor } from "./window.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const STARTER = resolve(here, "../../../crates/project/assets/starter.reaforge.json");
/** Шрифт, который есть в любой Windows. */
const SYSTEM_FONT = "C:/Windows/Fonts/georgia.ttf";
const ABSENT = "Нет Такого Шрифта";
/** Шрифт, который REAPER носит с собой. */
const REAPER_FONT = "C:/Program Files/REAPER (x64)/Plugins/Inter-Regular.ttf";

describe("шрифты", () => {
  let data;
  let editor;
  let page;
  let folder;
  const stage = () => page.locator("[data-testid=stage]");
  const piece = (panel, id) => stage().locator(`[data-panel=${panel}]`).first().locator(`[data-id="${id}"]`);
  const inspector = () => page.locator(".inspector");
  const menu = () => page.getByRole("menu");
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const look = (node) =>
    node.evaluate((element) => {
      const { fontFamily, fontSize, fontWeight } = getComputedStyle(element);
      return { face: fontFamily.split(",")[0].replaceAll(/['"]/g, ""), size: fontSize, weight: fontWeight };
    });
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(typeof message === "function" ? await message() : message);
  };
  const faced = (node, face) => until(async () => (await look(node)).face === face, async () => `шрифт «${(await look(node)).face}», а не «${face}»`);
  /** Открывает список шрифтов поля и выбирает по первым буквам. */
  const pick = async (place, name, typed) => {
    await place.getByRole("button", { name, exact: true }).click();
    const search = place.getByLabel("Найти шрифт", { exact: true });
    await search.pressSequentially(typed);
    return search;
  };
  const reopen = async (file) => {
    await editor.close();
    data.forgetEdits();
    editor = await openEditor({ data: data.path, file });
    page = editor.page;
  };

  before(async () => {
    folder = mkdtempSync(join(tmpdir(), "reaforge-fonts-"));
    data = dataFolder({ advanced: false, single: false });
    editor = await openEditor({ data: data.path });
    page = editor.page;
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
    data.remove();
    rmSync(folder, { recursive: true, force: true });
  });

  test("шрифт всей темы меняется одним выбором, без «Дополнительно»", async () => {
    await tab("Тема");
    const search = await pick(inspector(), "Шрифт темы", "georg");
    const found = inspector().getByRole("option", { name: "Georgia", exact: true });
    // Каждый шрифт в списке показан самим собой.
    assert.equal((await look(found)).face, "Georgia");
    await search.press("Enter");
    for (const [panel, id] of [["Track", "label"], ["Mixer", "volume.label"], ["Transport", "bpm.edit"]]) {
      await faced(piece(panel, id), "Georgia");
    }
    // Линейку и названия клипов REAPER пишет тем же шрифтом.
    await faced(stage().locator(".reaper .clip-name").first(), "Georgia");
    assert.equal(await inspector().getByRole("button", { name: "Шрифт темы", exact: true }).innerText(), "Georgia");
    await undo();
    await faced(piece("Track", "label"), "Segoe UI");
  });

  test("у надписи свой шрифт и размер — из меню правой кнопки", async () => {
    await piece("Track", "label").click({ button: "right" });
    const search = await pick(menu(), "Шрифт", "arial bl");
    await search.press("Enter");
    await faced(piece("Track", "label"), "Arial Black");
    await menu().getByLabel("Размер букв", { exact: true }).fill("17");
    await until(async () => (await look(piece("Track", "label"))).size === "17px", "размер не сменился");
    // Остальные надписи остались прежними.
    assert.equal((await look(piece("Track", "volume.label"))).face, "Segoe UI");
    assert.equal((await look(piece("Mixer", "label"))).face, "Segoe UI");
    await menu().getByRole("button", { name: "Этим шрифтом — вся тема", exact: true }).click();
    await faced(piece("Mixer", "volume.label"), "Arial Black");
    await page.keyboard.press("Escape");
  });

  test("время в транспорте набрано шрифтом темы, а размер берёт от поля", async () => {
    await piece("Transport", "status").click();
    await tab("Вид");
    // REAPER подбирает размер сам: настройки, которая ничего не меняет, нет.
    assert.equal(await inspector().getByLabel("Размер букв", { exact: true }).count(), 0);
    await faced(piece("Transport", "status"), "Arial Black");
    const size = async () => parseFloat((await look(piece("Transport", "status"))).size);
    const before = await size();
    await inspector().getByLabel("Высота", { exact: true }).fill("16");
    await until(async () => (await size()) < before - 2, "время не уменьшилось вместе с полем");
    await undo();
  });

  test("шрифт REAPER выбирается, даже если в системе он не установлен", async (context) => {
    if (!existsSync(REAPER_FONT)) return context.skip("REAPER на этом компьютере не установлен");
    await tab("Тема");
    const search = await pick(inspector(), "Шрифт темы", "inter");
    const found = inspector().getByRole("option", { name: "Inter", exact: true });
    assert.ok((await found.innerText()).includes("входит в REAPER"));
    await search.press("Enter");
    await faced(piece("Track", "label"), "Inter");
    await until(() => page.evaluate(() => document.fonts.check("12px Inter")), "Inter на холсте не показан");
    assert.equal(await inspector().getByText("не установлен", { exact: false }).count(), 0);
    await undo();
  });

  test("на пустой поиск окно отвечает словами", async () => {
    await tab("Тема");
    await pick(inspector(), "Шрифт темы", "такого шрифта точно нет");
    await inspector().getByText("Такого шрифта на компьютере нет", { exact: false }).waitFor();
    await page.keyboard.press("Escape");
  });

  test("шрифт берётся из файла", async () => {
    const file = join(folder, "my-font.ttf");
    copyFileSync(SYSTEM_FONT, file);
    await tab("Тема");
    await inspector().getByRole("button", { name: "Шрифт темы", exact: true }).click();
    const [, text] = await Promise.all([
      chooseFile(editor.pid, file),
      inspector().getByRole("button", { name: "Из файла…", exact: true }).click(),
    ]);
    assert.equal(text, undefined);
    await faced(piece("Track", "label"), "Georgia");
    // Файл лежит в проекте: холст покажет шрифт и там, где он не установлен.
    await until(() => page.evaluate(() => [...document.fonts].some((font) => font.family.includes("Georgia"))), "шрифта нет в окне");
    assert.equal(await inspector().getByText("не установлен", { exact: false }).count(), 0);
    assert.equal(await inspector().getByRole("button", { name: "Установить…", exact: true }).count(), 0);
  });

  test("чужой файл шрифтом не становится", async () => {
    const file = join(folder, "not-a-font.ttf");
    writeFileSync(file, "это не шрифт");
    await inspector().getByRole("button", { name: "Шрифт темы", exact: true }).click();
    await Promise.all([
      chooseFile(editor.pid, file),
      inspector().getByRole("button", { name: "Из файла…", exact: true }).click(),
    ]);
    await page.getByRole("alert").filter({ hasText: "not-a-font.ttf" }).waitFor();
    assert.equal((await look(piece("Track", "label"))).face, "Georgia");
  });

  test("о шрифте, которого нет на компьютере, сказано прямо", async () => {
    const project = JSON.parse(readFileSync(STARTER, "utf8"));
    for (const font of project.fonts) font.face = ABSENT;
    const file = join(folder, "absent.reaforge.json");
    writeFileSync(file, JSON.stringify(project));
    await reopen(file);
    await tab("Тема");
    const note = inspector().getByText(`Шрифт «${ABSENT}» не установлен`, { exact: false });
    await note.waitFor();
    // Файла в проекте нет — ставить нечего.
    assert.equal(await inspector().getByRole("button", { name: "Установить…", exact: true }).count(), 0);
    const search = await pick(inspector(), "Шрифт темы", "segoe ui");
    await search.press("Enter");
    await note.waitFor({ state: "detached" });
  });
});
