// Готовые темы собираются только действиями в окне и совпадают с теми, что
// поставляются с программой: «Атриум» и «Студия» — из шаблона, «Куб» — из «Студии».
import assert from "node:assert/strict";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { build as buildAtrium } from "./atrium.mjs";
import { build as buildCube } from "./cube.mjs";
import { build as buildStudio } from "./studio.mjs";
import { openEditor } from "./window.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const STARTER = join(root, "crates/project/assets/starter.reaforge.json");
const asset = (name) => join(root, "crates/library/assets", `${name}.reaforge.json`);
/** Шрифт «Студии» REAPER носит с собой: редактор читает его из папки REAPER. */
const REAPER_FONT = "C:/Program Files/REAPER (x64)/Plugins/Inter-Regular.ttf";
/** `UPDATE=1 npm test` записывает собранную тему вместо сравнения. */
const updates = process.env.UPDATE === "1";

/** Собирает тему из шаблона или другой темы и сравнивает с той, что входит в программу. */
async function rebuilt(name, build, base = STARTER) {
  const folder = mkdtempSync(join(tmpdir(), "reaforge-project-"));
  const file = join(folder, "Тема.reaforge.json");
  copyFileSync(base, file);
  const editor = await openEditor({ file });
  try {
    await build(editor);
    await editor.page.keyboard.press("Control+s");
    await editor.page.getByRole("banner").getByText("Сохранено").waitFor();
    assert.deepEqual(editor.errors, []);
    if (updates) copyFileSync(file, asset(name));
    assert.deepEqual(JSON.parse(readFileSync(file, "utf8")), JSON.parse(readFileSync(asset(name), "utf8")));
  } finally {
    await editor.close();
    rmSync(folder, { recursive: true });
  }
}

test("показательная тема собирается в окне", () => rebuilt("atrium", ({ page }) => buildAtrium(page)));

test("тема «Студия» собирается в окне", async (context) => {
  // Свои рисунки выбираются в системном окне Windows, а шрифт берётся у REAPER.
  if (process.platform !== "win32") return context.skip("окно выбора файла проверяется в Windows");
  if (!existsSync(REAPER_FONT)) return context.skip("REAPER на этом компьютере не установлен");
  await rebuilt("studio", buildStudio);
});

test("тема «Куб» собирается в окне из «Студии»", async (context) => {
  // Буквы на кнопках пишутся шрифтом, который REAPER носит с собой.
  if (!existsSync(REAPER_FONT)) return context.skip("REAPER на этом компьютере не установлен");
  await rebuilt("cube", buildCube, asset("studio"));
});
