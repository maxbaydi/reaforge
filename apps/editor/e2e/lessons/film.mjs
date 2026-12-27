// Руки и камера урока: ведут мышь по настоящему окну и снимают его кадр за кадром.
// Без съёмки те же действия идут подряд — так урок проверяет тест.
import { readFileSync } from "node:fs";

export const FPS = 25;
/** Окно программы в уроке. Кадр крупнее: при приближении текст остаётся резким. */
export const WINDOW = { width: 1280, height: 640 };
export const SCREEN = { width: 1920, height: 1080 };
/** Полоса подписи под окном, в пикселях кадра. */
export const CAPTION = 120;

/** Скорость мыши в пикселях окна за кадр: в среднем и самая короткая дорога. */
const PACE = 26;
const SHORTEST = 8;
const LONGEST = 34;
/** Сколько первых кадров паузы снимается: за это время окно успевает перерисоваться. */
const SETTLING = 6;
const QUALITY = 95;
/** Место курсора, пока урок не начался. */
const START = [WINDOW.width / 2, WINDOW.height / 2];
const DOUBLE = 2;
/** Высота, на которой стоит середина знака воспроизведения. */
const SIGN = 740;
/** Кадров на появление картинки и на её уход. */
const APPEARING = 12;
const LEAVING = 8;
/** Столько секунд новую подпись читают, прежде чем мышь двинется дальше. */
const READING = 0.7;

const ease = (part) => (part < 0.5 ? 4 * part ** 3 : 1 - (-2 * part + 2) ** 3 / 2);
const between = (from, to, part) => from.map((value, index) => value + (to[index] - value) * part);

/** Дорога мыши по кадрам: с разгоном и торможением. */
export function path(from, to) {
  const distance = Math.hypot(to[0] - from[0], to[1] - from[1]);
  if (distance === 0) return [to];
  const count = Math.round(Math.min(LONGEST, Math.max(SHORTEST, distance / PACE + SHORTEST)));
  return Array.from({ length: count }, (_, index) => (index + 1 === count ? to : between(from, to, ease((index + 1) / count))));
}

const clock = (frame) => {
  const hundredths = Math.round((frame / FPS) * 100);
  const two = (value) => String(value).padStart(2, "0");
  const seconds = Math.floor(hundredths / 100);
  return `${Math.floor(seconds / 3600)}:${two(Math.floor(seconds / 60) % 60)}:${two(seconds % 60)}.${two(hundredths % 100)}`;
};

/**
 * Подписи в виде субтитров ASS: они стоят в полосе под окном, название урока — слева
 * от них.
 */
export function captions(said, length, chapter) {
  const line = (style, from, to, text) =>
    `Dialogue: 0,${clock(from)},${clock(to)},${style},,0,0,0,,${text.replace(/[{}\\]/g, "")}`;
  const lines = said.map(({ at, text }, index) => line("Caption", at, said[index + 1]?.at ?? length, text));
  if (chapter) lines.push(line("Chapter", 0, length, chapter));
  return subtitles(lines);
}

/** Знак воспроизведения под названием на обложке: круг и треугольник. */
export function playSign() {
  const round = "m 100 0 b 155 0 200 45 200 100 b 200 155 155 200 100 200 b 45 200 0 155 0 100 b 0 45 45 0 100 0";
  const draw = (layer, color, shape) =>
    `Dialogue: ${layer},${clock(0)},${clock(FPS)},Sign,,0,0,0,,{\\pos(${SCREEN.width / 2},${SIGN})\\p1\\c${color}}${shape}`;
  // Обе фигуры одного размера: иначе каждая встала бы по своей середине.
  const triangle = "m 0 0 m 200 200 m 74 52 l 154 100 l 74 148";
  return subtitles([draw(0, "&H3CA5F0&", round), draw(1, "&H1A1715&", triangle)]);
}

const subtitles = (lines) => `[Script Info]
ScriptType: v4.00+
PlayResX: ${SCREEN.width}
PlayResY: ${SCREEN.height}
WrapStyle: 0

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, OutlineColour, BackColour, Bold, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV
Style: Caption,Segoe UI Semibold,44,&H00FFFFFF,&H00000000,&H00000000,0,1,0,0,2,60,60,18
Style: Chapter,Segoe UI Semibold,28,&H003CA5F0,&H00000000,&H00000000,0,1,0,0,2,60,60,74
Style: Sign,Segoe UI,20,&H00FFFFFF,&H00000000,&H00000000,0,1,0,0,5,0,0,0

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
${lines.join("\n")}
`;

/** Курсор, щелчки и картинка во весь экран: их рисует сама страница поверх окна. */
const OVERLAY = `
  html, body { background: #15171a; }
  .film { position: fixed; inset: 0; z-index: 99999; pointer-events: none; overflow: hidden; }
  .film .arrow { position: absolute; left: 0; top: 0; width: 26px; height: 26px; filter: drop-shadow(0 2px 3px #000b); }
  .film .ring { position: absolute; left: 0; top: 0; width: 44px; height: 44px; margin: -22px; border: 3px solid #f0a53c; border-radius: 50%; opacity: 0; }
  .film .still { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; background: #15171a; opacity: 0; }
  .film .headline { position: absolute; inset: 0; display: grid; place-content: center; gap: 14px; text-align: center; background: #15171a; color: #fff; font: 600 46px/1.2 "Segoe UI Variable Display", "Segoe UI", sans-serif; opacity: 0; }
  .film .headline small { color: #f0a53c; font-size: 22px; }
`;
const ARROW = `<svg viewBox="0 0 26 26"><path d="M3 2v18.5l4.9-4.6 3.2 7.3 3.7-1.6-3.2-7.2h6.9z" fill="#fff" stroke="#111" stroke-width="1.6" stroke-linejoin="round"/></svg>`;

/**
 * Готовит окно к уроку.
 * @param {import("playwright-core").Page} page
 * @param {"english" | "russian"} language
 * @param {{ frame(image: Buffer): void, repeat(count: number): void }} [sink] куда идут
 *   кадры; без него действия идут без пауз
 */
export async function openFilm(page, language, sink) {
  const session = await page.context().newCDPSession(page);
  await session.send("Emulation.setDeviceMetricsOverride", { ...WINDOW, deviceScaleFactor: 1, mobile: false });
  await page.addStyleTag({ content: OVERLAY });
  await page.evaluate((arrow) => {
    const film = document.createElement("div");
    film.className = "film";
    film.innerHTML = `<img class="still" alt=""><div class="headline"></div><i class="ring"></i><i class="arrow">${arrow}</i>`;
    document.body.append(film);
  }, ARROW);

  let [mouse, camera] = [START, [0, 0, WINDOW.width]];
  let [taken, last] = [0, null];
  let [said, glimpses] = [[], []];

  const draw = (press = 0) =>
    page.evaluate(
      ([x, y, press]) => {
        const film = document.querySelector(".film");
        film.querySelector(".arrow").style.transform = `translate(${x - 3}px, ${y - 2}px)`;
        const ring = film.querySelector(".ring").style;
        ring.transform = `translate(${x}px, ${y}px) scale(${1.25 - press * 0.6})`;
        ring.opacity = press;
      },
      [...mouse, press],
    );
  const shoot = async () => {
    if (!sink) return;
    const [x, y, width] = camera;
    const clip = { x, y, width, height: (width * WINDOW.height) / WINDOW.width, scale: SCREEN.width / width };
    const shot = await session.send("Page.captureScreenshot", {
      format: "jpeg",
      quality: QUALITY,
      optimizeForSpeed: true,
      clip,
    });
    last = Buffer.from(shot.data, "base64");
    sink.frame(last);
    taken += 1;
  };
  /** Пока снимается анимация, без съёмки ничего не происходит. */
  const animate = async (count, step) => {
    for (let index = 1; sink && index <= count; index += 1) {
      await step(index / count);
      await shoot();
    }
  };

  const show = (selector, value) =>
    page.locator(selector).evaluate((node, value) => (node.style.opacity = value), value);
  /** Проявляет картинку или заставку поверх окна и убирает её. */
  const overlay = async (selector, seconds) => {
    await show(".film .arrow", 0);
    await animate(APPEARING, (part) => show(selector, part));
    await film.hold(seconds);
    await animate(LEAVING, (part) => show(selector, 1 - part));
    await show(".film .arrow", 1);
  };

  const film = {
    page,
    language,
    /** Надпись на языке урока. */
    word: (text) => text[language],
    /** Начинает новый урок: кадры идут в другое место, мышь и окно остаются как были. */
    roll(next) {
      sink = next;
      [taken, said, glimpses] = [0, [], []];
    },
    captions: (chapter) => captions(said, taken, chapter),
    /** Кадры, из которых сложен короткий показ всей программы. */
    glimpses: () => glimpses,
    async glimpse(action) {
      const from = taken;
      await action();
      glimpses.push([from, taken]);
    },
    async say(text, reading = READING) {
      said.push({ at: taken, text: text[language] });
      await film.hold(reading);
    },
    async hold(seconds) {
      if (!sink) return;
      const count = Math.round(seconds * FPS);
      const fresh = Math.min(SETTLING, count);
      for (let index = 0; index < fresh; index += 1) await shoot();
      if (count > fresh) {
        sink.repeat(count - fresh);
        taken += count - fresh;
      }
    },
    /** Место внутри элемента: середина или отступ от его угла. */
    async place(target, at) {
      if (Array.isArray(target)) return target;
      await target.waitFor();
      await target.scrollIntoViewIfNeeded();
      const box = await target.boundingBox();
      return at ? [box.x + at[0], box.y + at[1]] : [box.x + box.width / 2, box.y + box.height / 2];
    },
    async move(target, at) {
      const end = await film.place(target, at);
      for (const point of sink ? path(mouse, end) : [end]) {
        mouse = point;
        await page.mouse.move(...point);
        await draw();
        await shoot();
      }
      mouse = end;
    },
    async press(button = "left") {
      await animate(4, (part) => draw(part));
      await page.mouse.down({ button });
      await page.mouse.up({ button });
      await animate(5, (part) => draw(1 - part));
      await draw();
    },
    async click(target, at) {
      await film.move(target, at);
      await film.press();
    },
    async rightClick(target, at) {
      await film.move(target, at);
      await film.press("right");
    },
    /** Тянет за место `from` на `by` пикселей; клавиша держится до конца. */
    async drag(from, by, { at, key } = {}) {
      await film.move(from, at);
      await animate(4, (part) => draw(part));
      await page.mouse.down();
      if (key) await page.keyboard.down(key);
      const end = [mouse[0] + by[0], mouse[1] + by[1]];
      const steps = path(mouse, end);
      for (const point of sink ? steps : [between(mouse, end, 0.5), end]) {
        mouse = point;
        await page.mouse.move(...point);
        await draw(1);
        await shoot();
      }
      await page.mouse.up();
      if (key) await page.keyboard.up(key);
      await animate(5, (part) => draw(1 - part));
      await draw();
    },
    /** Печатает по букве: каждая держится два кадра. */
    async type(text) {
      for (const letter of text) {
        await page.keyboard.type(letter);
        await animate(DOUBLE, () => {});
      }
    },
    async key(name) {
      await page.keyboard.press(name);
    },
    /** Прокручивает то, что под мышью. */
    async scroll(distance) {
      const count = sink ? LONGEST : 1;
      let done = 0;
      for (let index = 1; index <= count; index += 1) {
        const next = Math.round(distance * ease(index / count));
        await page.mouse.wheel(0, next - done);
        done = next;
        await shoot();
      }
      await page.waitForTimeout(100);
    },
    /** Приближает место `[x, y, ширина]`; без места возвращает всё окно. */
    async zoom(place = [0, 0, WINDOW.width]) {
      const from = camera;
      await animate(FPS, (part) => {
        camera = between(from, place, ease(part));
      });
      camera = place;
    },
    /** Показывает снимок во весь кадр. */
    async still(file, seconds) {
      if (!sink) return;
      const data = `data:image/png;base64,${readFileSync(file).toString("base64")}`;
      await page.locator(".film .still").evaluate((node, data) => {
        node.src = data;
        return node.decode();
      }, data);
      await overlay(".film .still", seconds);
    },
    /** Заставка с названием. */
    async card(title, note, seconds) {
      if (!sink) return;
      await page.locator(".film .headline").evaluate(
        (node, [title, note]) => {
          const small = document.createElement("small");
          small.textContent = note;
          node.replaceChildren(title, small);
        },
        [title[language], note[language]],
      );
      await overlay(".film .headline", seconds);
    },
  };
  await page.mouse.move(...mouse);
  await draw();
  return film;
}
