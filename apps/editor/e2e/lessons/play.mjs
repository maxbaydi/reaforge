// Проигрывает уроки подряд в настоящем окне и отдаёт собранную ими тему.
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

import { dataFolder, openEditor } from "../window.mjs";
import { openFilm } from "./film.mjs";
import { SCENES } from "./story.mjs";

/** Копия несохранённых правок пишется, когда правки на миг стихли. */
const QUIET = 1_500;

/** Проект, который программа держит в копии несохранённых правок. */
async function draft(data, page) {
  await page.waitForTimeout(QUIET);
  const folder = join(data.path, "recovery");
  const [file] = existsSync(folder) ? readdirSync(folder) : [];
  if (!file) throw new Error("копии правок нет");
  return JSON.parse(readFileSync(join(folder, file), "utf8"));
}

/**
 * @param {"english" | "russian"} language
 * @param {{ result?: string, before?: Function, after?: Function }} options снимок REAPER
 *   для последнего урока; что сделать до и после каждого
 */
export async function play(language, { result, before, after } = {}) {
  const data = dataFolder({ language, advanced: false, single: false });
  const editor = await openEditor({ data: data.path });
  try {
    const film = await openFilm(editor.page, language);
    for (const scene of SCENES) {
      try {
        await before?.(scene, film);
        await scene.play(film, result);
        await after?.(scene, film);
      } catch (error) {
        throw new Error(`урок «${scene.name}», ${language}: ${error.message}`, { cause: error });
      }
    }
    if (editor.errors.length > 0) throw new Error(editor.errors.join("\n"));
    return await draft(data, editor.page);
  } finally {
    await editor.close();
    data.remove();
  }
}
