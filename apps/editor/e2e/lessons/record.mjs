// Снимает уроки: анимации для страниц и видео целиком, в docs/media.
//
//   node lessons/record.mjs                       всё; нужен ffmpeg
//   node lessons/record.mjs theme <файл>          тема, которую собирают уроки: с неё
//                                                 делается снимок REAPER
//   node lessons/record.mjs draft <папка>         черновик в другую папку
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { cut, film, gif, montage, poster } from "./encode.mjs";
import { play } from "./play.mjs";
import { LANGUAGES, SCENES, TOUR } from "./story.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const media = resolve(here, "../../../../docs/media");
/** REAPER с темой из уроков. */
const result = join(media, "reaper-midnight.png");
/** Секунда видео, с которой берётся обложка: заставка видна целиком. */
const COVER = 1.5;
/** Окон на язык: уроки делятся между ними, чужие проигрываются без съёмки. */
const CREWS = 3;
const code = (language) => language.slice(0, 2);

const chapter = (scene, language) => `${SCENES.indexOf(scene) + 1}/${SCENES.length}  ${scene.title[language]}`;

/** Снимает уроки одного языка; возвращает куски для короткого показа. */
async function shoot(language, folder) {
  const file = (scene) => join(folder, `${scene.name}-${code(language)}.mkv`);
  const pieces = new Map();
  const crew = async (number) => {
    let reel = null;
    const scenes = play(language, {
      result,
      before(scene, lens) {
        const isOwn = SCENES.indexOf(scene) % CREWS === number;
        reel = isOwn ? film(file(scene)) : null;
        lens.roll(reel);
      },
      async after(scene, lens) {
        if (!reel) return;
        pieces.set(scene, lens.glimpses().map(([from, to]) => ({ file: file(scene), from, to })));
        await reel.close(lens.captions(chapter(scene, language)));
        reel = null;
      },
    });
    try {
      await scenes;
    } catch (error) {
      await reel?.drop();
      throw error;
    }
  };
  // Дождаться всех: пока чужая съёмка идёт, папку не убрать.
  const crews = await Promise.allSettled(Array.from({ length: CREWS }, (_, number) => crew(number)));
  const failed = crews.find(({ status }) => status === "rejected");
  if (failed) throw failed.reason;
  return SCENES.flatMap((scene) => pieces.get(scene));
}

async function record(target) {
  if (!existsSync(result)) throw new Error(`нет снимка REAPER: ${result}`);
  mkdirSync(target, { recursive: true });
  const folder = mkdtempSync(join(tmpdir(), "reaforge-lessons-"));
  try {
    for (const language of LANGUAGES) {
      const pieces = await shoot(language, folder);
      const name = (scene) => `${scene}-${code(language)}`;
      const tour = join(folder, `${name(TOUR)}.mkv`);
      await cut(pieces, tour);
      const reels = SCENES.map((scene) => scene.name);
      await Promise.all([
        ...[...reels, TOUR].map((scene) => gif(join(folder, `${name(scene)}.mkv`), join(target, `${name(scene)}.gif`))),
        montage(reels.map((scene) => join(folder, `${name(scene)}.mkv`)), join(target, `${name("tutorial")}.mp4`)),
      ]);
      const [first] = reels;
      await poster(join(folder, `${name(first)}.mkv`), COVER, join(target, `${name("tutorial")}.png`));
      console.log(`${language}: готово`);
    }
  } finally {
    rmSync(folder, { recursive: true });
  }
}

const [task, path] = process.argv.slice(2);
if (task === "theme") writeFileSync(path, JSON.stringify(await play("english"), null, 2));
else await record(task === "draft" ? resolve(path) : media);
