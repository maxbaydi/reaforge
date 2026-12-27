// Уроки из руководства: каждый проигрывается в настоящем окне на обоих языках, а
// снятые с них картинки и видео на месте.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { describe, test } from "node:test";
import { fileURLToPath } from "node:url";

import { CAPTION, FPS, SCREEN, WINDOW, captions, openFilm, path } from "./lessons/film.mjs";
import { film, gif, poster } from "./lessons/encode.mjs";
import { play } from "./lessons/play.mjs";
import { LANGUAGES, SCENES, TITLE, TOUR } from "./lessons/story.mjs";
import { openEditor } from "./window.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const media = (name) => join(root, "docs/media", name);
const CYRILLIC = /[а-яё]/i;
/** GitHub показывает картинки страницы сразу все: тяжёлая задержит остальные. */
const HEAVIEST_GIF = 6_000_000;
/** Видео открывают и с телефона. */
const HEAVIEST_FILM = 6_000_000;
/** GitHub отдаёт видео только на скачивание, а jsDelivr — чтобы смотреть. */
const PLAYER = "https://cdn.jsdelivr.net/gh/maxbaydi/reaforge@main/";
/** Репозиторий тяжелее 50 МБ jsDelivr не раздаёт: запас — на новые уроки. */
const HEAVIEST_REPOSITORY = 48_000_000;

describe("сценарий уроков", () => {
  test("у каждого урока своё имя и название на обоих языках", () => {
    const names = SCENES.map((scene) => scene.name);
    assert.equal(new Set(names).size, names.length);
    for (const text of [TITLE, ...SCENES.map((scene) => scene.title)]) {
      assert.ok(text.english && !CYRILLIC.test(text.english), text.english);
      assert.match(text.russian, CYRILLIC);
    }
  });

  test("уроки проигрываются на обоих языках и дают одну и ту же тему", async () => {
    const [english, russian] = await Promise.all([play("english"), play("russian")]);
    assert.equal(english.name, TITLE.theme.english);
    assert.equal(russian.name, TITLE.theme.russian);
    assert.deepEqual(english.palette, russian.palette);
    for (const project of [english, russian]) {
      const { skins, images } = project.art;
      const shapes = (kind) => skins.map((skin) => skin[kind]).filter(Boolean);
      assert.notEqual(project.palette.accent, "#4d9fe0", "палитра прежняя");
      assert.ok(shapes("button").some((button) => button.radius > 6), "кнопки прежние");
      assert.ok(shapes("meter").some((meter) => meter.segment > 0), "индикатор без сегментов");
      assert.ok(shapes("item").some((item) => item.radius > 0), "клипы прежние");
      assert.ok(images.toolbar_bg?.skin, "у тулбара нет рисунка");
      assert.ok(Object.values(images).some((image) => image.glyph), "иконка прежняя");
    }
    const count = (project) => Object.values(project.panels).map((panel) => panel.elements.length);
    assert.deepEqual(count(english), count(russian));
  });
});

describe("съёмка", () => {
  test("мышь идёт плавно и приходит точно в место", () => {
    const steps = path([100, 100], [500, 300]);
    assert.deepEqual(steps.at(-1), [500, 300]);
    const lengths = steps.map(([x, y], index) => {
      const [left, top] = steps[index - 1] ?? [100, 100];
      return Math.hypot(x - left, y - top);
    });
    const fastest = lengths.indexOf(Math.max(...lengths));
    assert.ok(fastest > steps.length / 4 && fastest < (steps.length * 3) / 4, "разгона и торможения нет");
    assert.ok(path([0, 0], [900, 500]).length > steps.length, "далёкий путь не дольше близкого");
    assert.equal(path([5, 5], [5, 5]).length, 1);
  });

  test("подпись держится до следующей и кончается вместе со съёмкой", () => {
    const text = captions([{ at: 0, text: "Один" }, { at: 50, text: "Два {x}" }], 100, "1/9 Урок");
    const lines = text.split("\n").filter((line) => line.startsWith("Dialogue"));
    assert.equal(lines.length, 3);
    assert.match(lines[2], /0:00:00\.00,0:00:04\.00,Chapter.*1\/9 Урок/);
    assert.match(lines[0], /0:00:00\.00,0:00:02\.00.*Один/);
    assert.match(lines[1], /0:00:02\.00,0:00:04\.00/);
    assert.ok(!lines[1].includes("{x}"), "скобки в подписи — команда оформления");
  });

  test("окно снимается вместе с курсором, пауза не требует новых кадров", async () => {
    const editor = await openEditor();
    try {
      const frames = [];
      const sink = { frame: (image) => frames.push(image), repeat: (count) => frames.push(...Array(count).fill(null)) };
      const reel = await openFilm(editor.page, "russian", sink);
      await reel.move([300, 200]);
      const moved = frames.length;
      assert.ok(moved > 5 && frames.every(Boolean));
      assert.notDeepEqual(frames[0], frames.at(-1), "курсора не видно");
      await reel.hold(1);
      assert.equal(frames.length, moved + FPS);
      assert.ok(frames.slice(moved).filter(Boolean).length < FPS / 2, "пауза снята заново");
      const image = await editor.page.locator(".film .still");
      const file = join(root, "docs/media/reaper-midnight.png");
      const seen = [];
      sink.frame = async () => seen.push(await image.evaluate((node) => Number(node.style.opacity)));
      await reel.still(file, 0.2);
      assert.equal(Math.max(...seen), 1, "снимок проявился не до конца");
      assert.equal(await image.evaluate((node) => Number(node.style.opacity)), 0, "снимок не ушёл");
      await reel.card({ russian: "Название" }, { russian: "Пояснение" }, 0.2);
      const cover = await editor.page.locator(".film .headline").boundingBox();
      assert.deepEqual(cover, { x: 0, y: 0, ...WINDOW }, "заставка закрывает не всё окно");
      sink.frame = () => {};
      await reel.zoom([0, 0, 640]);
      const view = await editor.page.evaluate(() => [innerWidth, innerHeight]);
      assert.deepEqual(view, [WINDOW.width, WINDOW.height], "приближение поменяло размер окна");
      assert.equal((SCREEN.height - CAPTION) / SCREEN.width, WINDOW.height / WINDOW.width);
    } finally {
      await editor.close();
    }
  });

  test("из кадров получаются видео и анимация", async (context) => {
    if (spawnSync("ffmpeg", ["-version"]).error) return context.skip("ffmpeg не установлен");
    const folder = mkdtempSync(join(tmpdir(), "reaforge-film-"));
    const editor = await openEditor();
    try {
      const reel = film(join(folder, "a.mkv"));
      const lens = await openFilm(editor.page, "russian", reel);
      await lens.say({ russian: "Подпись", english: "Caption" });
      await lens.move([400, 300]);
      await reel.close(lens.captions());
      await gif(join(folder, "a.mkv"), join(folder, "a.gif"));
      assert.equal(readFileSync(join(folder, "a.gif")).subarray(0, 4).toString("latin1"), "GIF8");
      await poster(join(folder, "a.mkv"), 0.2, join(folder, "a.png"));
      assert.equal(readFileSync(join(folder, "a.png")).subarray(1, 4).toString("latin1"), "PNG");
    } finally {
      await editor.close();
      rmSync(folder, { recursive: true });
    }
  });
});

test("руководство открывается из окна на языке программы", async () => {
  const editor = await openEditor();
  try {
    const banner = editor.page.getByRole("banner");
    const address = (name) => banner.getByRole("link", { name, exact: true }).getAttribute("href");
    // Сама ссылка открылась бы в браузере разработчика: проверяется адрес.
    assert.match(await address("Руководство с видео"), /github\.com\/.+\/docs\/tutorial\.ru\.md$/);
    await banner.getByRole("button", { name: "EN", exact: true }).click();
    assert.match(await address("Guide with videos"), /github\.com\/.+\/docs\/tutorial\.md$/);
  } finally {
    await editor.close();
  }
});

describe("страницы для пользователей", () => {
  const pages = ["README.md", "README.ru.md", "docs/tutorial.md", "docs/tutorial.ru.md"];
  const read = (page) => readFileSync(join(root, page), "utf8");
  /** Имена разделов страницы, как их составляет GitHub. */
  const anchors = (text) =>
    [...text.matchAll(/^#+ (.+)$/gm)].map(([, title]) =>
      title.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, "").replaceAll(" ", "-"),
    );

  test("у каждого урока есть анимация, у каждого языка — видео", () => {
    for (const language of LANGUAGES) {
      const code = language.slice(0, 2);
      for (const name of [TOUR, ...SCENES.map((scene) => scene.name)]) {
        const size = statSync(media(`${name}-${code}.gif`)).size;
        assert.ok(size < HEAVIEST_GIF, `${name}-${code}: ${size}`);
      }
      assert.ok(statSync(media(`tutorial-${code}.mp4`)).size < HEAVIEST_FILM);
      assert.ok(existsSync(media(`tutorial-${code}.png`)), `${code}: у видео нет обложки`);
    }
  });

  test("каждый урок показан на странице своего языка", () => {
    for (const [page, code] of [["docs/tutorial.md", "en"], ["docs/tutorial.ru.md", "ru"]]) {
      for (const { name } of SCENES) {
        assert.ok(read(page).includes(`media/${name}-${code}.gif`), `${page}: нет урока ${name}`);
      }
    }
  });

  test("видео открывается для просмотра", () => {
    for (const page of pages) {
      const film = `docs/media/tutorial-${page.endsWith(".ru.md") ? "ru" : "en"}.mp4`;
      assert.ok(read(page).includes(`](${PLAYER}${film})`), page);
      assert.ok(existsSync(join(root, film)));
    }
    const files = spawnSync("git", ["ls-files", "-z"], { cwd: root, encoding: "utf8" }).stdout.split("\0").filter(Boolean);
    const size = files.reduce((sum, file) => sum + (existsSync(join(root, file)) ? statSync(join(root, file)).size : 0), 0);
    assert.ok(size < HEAVIEST_REPOSITORY, `репозиторий: ${size}`);
  });

  test("ссылки ведут на существующие файлы", () => {
    const docs = readdirSync(join(root, "docs")).filter((name) => name.endsWith(".md"));
    for (const page of [...pages, ...docs.map((name) => `docs/${name}`)]) {
      const text = read(page);
      const links = [...text.matchAll(/\]\(([^)\s]+)\)|(?:src|href)="([^"]+)"/g)].map((found) => found[1] ?? found[2]);
      for (const link of links) {
        if (/^(https?:|mailto:)/.test(link)) continue;
        if (link.startsWith("#")) {
          assert.ok(anchors(text).includes(decodeURI(link.slice(1))), `${page}: ${link}`);
          continue;
        }
        const target = join(root, dirname(page), decodeURI(link.split("#")[0]));
        assert.ok(existsSync(target), `${page}: ${link}`);
      }
    }
  });

  test("английские страницы — на английском, у картинок есть описание", () => {
    for (const page of pages) {
      const text = read(page);
      if (!page.endsWith(".ru.md")) {
        const prose = text.replace(/\[[^\]]*\]\([^)]*\.ru\.md\)/g, "");
        assert.ok(!CYRILLIC.test(prose), page);
      }
      assert.ok(!/!\[\]\(/.test(text) && !/<img(?![^>]*alt="[^"]+")/.test(text), `${page}: картинка без описания`);
    }
  });
});
