// Всё, что просит выбрать файл, — через настоящее системное окно выбора.
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { chooseFile } from "./choose.mjs";
import { dataFolder, openEditor } from "./window.mjs";

const square = (color) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M2 2h12v12H2z" fill="${color}"/></svg>`;

describe("выбор файла", { skip: process.platform !== "win32" && "окно выбора проверяется в Windows" }, () => {
  let data;
  let editor;
  let page;
  const folder = mkdtempSync(join(tmpdir(), "reaforge-files-"));
  const file = (name) => join(folder, name);
  const stage = () => page.locator("[data-testid=stage]");
  const piece = (panel, id) => stage().locator(`[data-panel=${panel}]`).first().locator(`[data-id="${id}"]`);
  /** Рисунок со всеми частями: у кнопки он в свойстве `--normal`, у движка — в фоне. */
  const drawing = (node) =>
    node.evaluate((element) =>
      [element, ...element.querySelectorAll("*")]
        .map((part) => getComputedStyle(part))
        .map((style) => style.backgroundImage + style.getPropertyValue("--normal"))
        .join(),
    );
  const button = (name) => page.getByRole("button", { name, exact: true });
  /** Кнопка верхней строки: на холсте есть тулбар с такими же названиями. */
  const top = (name) => page.getByRole("banner").getByRole("button", { name, exact: true });
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 75; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  /** Строка меню правой кнопки, после которой открывается окно выбора. */
  const replace = async (target, item, name) => {
    const before = await drawing(target);
    await target.click({ button: "right" });
    await page.getByRole("menu").getByRole("menuitem", { name: item, exact: true }).click();
    await chooseFile(editor.pid, file(name));
    await until(async () => (await drawing(target)) !== before, `«${item}» ничего не поменяло`);
  };

  before(async () => {
    writeFileSync(file("mine.svg"), square("currentColor"));
    writeFileSync(file("thumb.svg"), square("#51b2c6"));
    writeFileSync(file("play.svg"), square("currentColor"));
    writeFileSync(file("stop.svg"), square("currentColor"));
    data = dataFolder({ advanced: true, single: false });
    editor = await openEditor({ data: data.path });
    page = editor.page;
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
    data.remove();
    rmSync(folder, { recursive: true, force: true });
  });

  test("иконка кнопки меняется из меню", async () => {
    await replace(piece("Track", "mute"), "Заменить иконку…", "mine.svg");
  });

  test("движок фейдера меняется из меню", async () => {
    await replace(piece("Mixer", "volume"), "Заменить рисунок: движок…", "thumb.svg");
  });

  test("кнопка целиком меняется из меню", async () => {
    await replace(piece("Transport", "stop"), "Заменить кнопку рисунком…", "thumb.svg");
  });

  test("набор иконок берётся из папки", async () => {
    await page.getByRole("tab", { name: "Тема", exact: true }).click();
    const play = piece("Transport", "play");
    const before = await drawing(play);
    await button("Свои файлы…").click();
    await chooseFile(editor.pid, folder, '"play.svg" "stop.svg"');
    await until(async () => (await drawing(play)) !== before, "набор не встал");
    await page.getByText("Заменено иконок: 2").waitFor();
  });

  test("сохранение и открытие доходят до конца и из вопроса", async () => {
    const name = page.getByLabel("Имя темы");
    await name.fill("Первая");
    await name.press("Enter");
    await top("Сохранить").click();
    await chooseFile(editor.pid, file("first.reaforge.json"));
    await page.getByText("Сохранено", { exact: true }).waitFor();
    assert.equal(JSON.parse(readFileSync(file("first.reaforge.json"), "utf8")).name, "Первая");

    await name.fill("Вторая");
    await name.press("Enter");
    await top("Открыть").click();
    await button("Не сохранять").click();
    await chooseFile(editor.pid, file("first.reaforge.json"));
    await until(async () => (await name.inputValue()) === "Первая", "проект не открылся");
  });
});
