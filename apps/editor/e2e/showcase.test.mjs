// Показательная тема «Атриум» собирается из шаблона только действиями в окне и
// совпадает с той, что поставляется с программой.
import assert from "node:assert/strict";
import { copyFileSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { build } from "./atrium.mjs";
import { openEditor } from "./window.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const STARTER = join(root, "crates/project/assets/starter.reaforge.json");
const ATRIUM = join(root, "crates/library/assets/atrium.reaforge.json");
/** `UPDATE=1 npm test` записывает собранную тему вместо сравнения. */
const updates = process.env.UPDATE === "1";

test("показательная тема собирается в окне", async () => {
  const folder = mkdtempSync(join(tmpdir(), "reaforge-project-"));
  const file = join(folder, "Атриум.reaforge.json");
  copyFileSync(STARTER, file);
  const editor = await openEditor({ file });
  try {
    await build(editor.page);
    await editor.page.keyboard.press("Control+s");
    await editor.page.getByRole("banner").getByText("Сохранено").waitFor();
    assert.deepEqual(editor.errors, []);
    if (updates) copyFileSync(file, ATRIUM);
    assert.deepEqual(JSON.parse(readFileSync(file, "utf8")), JSON.parse(readFileSync(ATRIUM, "utf8")));
  } finally {
    await editor.close();
    rmSync(folder, { recursive: true });
  }
});
