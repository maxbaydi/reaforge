// Кадры урока — в видео и анимацию. Работу делает ffmpeg.
import { spawn } from "node:child_process";
import { once } from "node:events";
import { rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";

import { CAPTION, FPS, SCREEN, playSign } from "./film.mjs";

const GROUND = "0x15171a";
/** Анимация для страницы: вдвое меньше видео и вдвое реже. */
const GIF = { width: 960, fps: 12.5, colors: 96 };
/** Качество готового видео: чем меньше, тем лучше и тяжелее. */
const FILM_QUALITY = 27;
/** Промежуточная запись почти без потерь: её ещё сжимать. */
const DRAFT_QUALITY = 10;

function run(args, options = {}) {
  const child = spawn("ffmpeg", ["-hide_banner", "-loglevel", "error", "-y", ...args], {
    stdio: ["pipe", "ignore", "pipe"],
    windowsHide: true,
    ...options,
  });
  let trouble = "";
  child.stderr.on("data", (text) => (trouble += text));
  // Закрытый вход — следствие: причину назовёт сам ffmpeg, когда завершится.
  child.stdin.on("error", () => {});
  const done = once(child, "close").then(([code]) => {
    if (code !== 0) throw new Error(`ffmpeg: ${trouble}`);
  });
  return { input: child.stdin, done, stop: () => child.kill() };
}

/** Записывает кадры в файл: снятые — как есть, паузу — повтором последнего. */
export function film(file) {
  const raw = `${file}.raw.mkv`;
  const size = `${SCREEN.width}:${SCREEN.height - CAPTION}`;
  const { input, done, stop } = run([
    ...["-f", "image2pipe", "-framerate", `${FPS}`, "-c:v", "mjpeg", "-i", "-"],
    ...["-vf", `scale=${size}`, "-c:v", "libx264", "-preset", "veryfast", "-crf", `${DRAFT_QUALITY}`, "-pix_fmt", "yuv444p", raw],
  ]);
  let last = null;
  const write = (image) => {
    last = image;
    input.write(image);
  };
  return {
    frame: write,
    repeat: (count) => {
      for (let index = 0; index < count; index += 1) write(last);
    },
    /** Бросает съёмку: файл отпущен, недоснятое не нужно. */
    async drop() {
      stop();
      await done.catch(() => {});
    },
    /** Добавляет полосу с подписями и закрывает файл. */
    async close(captions) {
      input.end();
      await done;
      const text = `${file}.ass`;
      writeFileSync(text, captions);
      const strip = `pad=${SCREEN.width}:${SCREEN.height}:0:0:${GROUND},ass=${basename(text)}`;
      const quality = ["-preset", "veryfast", "-crf", `${DRAFT_QUALITY}`, "-pix_fmt", "yuv444p"];
      // Путь к подписям внутри фильтра не терпит двоеточия диска: ffmpeg работает в их папке.
      await run(["-i", raw, "-vf", strip, "-c:v", "libx264", ...quality, file], { cwd: dirname(file) }).done;
      rmSync(raw);
      rmSync(text);
    },
  };
}

export async function gif(source, target) {
  const { width, fps, colors } = GIF;
  const small = `fps=${fps},scale=${width}:-1:flags=lanczos,split[a][b]`;
  const palette = `[a]palettegen=max_colors=${colors}:stats_mode=full[p]`;
  const drawn = "[b][p]paletteuse=dither=none:diff_mode=rectangle";
  await run(["-i", source, "-filter_complex", `${small};${palette};${drawn}`, target]).done;
}

/** Склеивает выбранные куски уроков `{ file, from, to }`: границы — номера кадров. */
export async function cut(pieces, target) {
  const inputs = pieces.flatMap(({ file }) => ["-i", file]);
  const trims = pieces.map(({ from, to }, index) => `[${index}]trim=start_frame=${from}:end_frame=${to},setpts=PTS-STARTPTS[p${index}]`);
  const joined = `${pieces.map((_, index) => `[p${index}]`).join("")}concat=n=${pieces.length}[all]`;
  const quality = ["-preset", "veryfast", "-crf", `${DRAFT_QUALITY}`, "-pix_fmt", "yuv444p"];
  await run([...inputs, "-filter_complex", [...trims, joined].join(";"), "-map", "[all]", "-c:v", "libx264", ...quality, target]).done;
}

/** Обложка видео: кадр на секунде `at` и знак воспроизведения поверх. */
export async function poster(source, at, target) {
  const text = `${target}.ass`;
  writeFileSync(text, playSign());
  const picture = `scale=${GIF.width}:-1,ass=${basename(text)}`;
  await run(["-ss", `${at}`, "-i", resolve(source), "-vf", picture, "-frames:v", "1", resolve(target)], { cwd: dirname(target) }).done;
  rmSync(text);
}

/** Склеивает уроки в одно видео, которое играет любой браузер. */
export async function montage(sources, target) {
  const list = join(dirname(sources[0]), "list.txt");
  writeFileSync(list, sources.map((source) => `file '${basename(source)}'`).join("\n"));
  const quality = ["-preset", "veryslow", "-tune", "animation", "-crf", `${FILM_QUALITY}`, "-pix_fmt", "yuv420p", "-movflags", "+faststart"];
  await run(["-f", "concat", "-safe", "0", "-i", list, "-c:v", "libx264", ...quality, target]).done;
  rmSync(list);
}
