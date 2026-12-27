// Сегменты и деления внутри индикатора: тема кладёт поверх него свой рисунок.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { recipe } from "./recipe.mjs";
import { dataFolder, openEditor } from "./window.mjs";

/** Программа записывает несохранённую тему с задержкой, в миллисекундах. */
const SAVED_AFTER = 1200;
const GROUND = [255, 0, 0];
const INK = [0, 255, 0];
const LIT = [0, 0, 255];

describe("рисунок поверх индикатора", () => {
  let data;
  let editor;
  let page;
  let act;
  const meter = () => page.locator('[data-testid=stage] [data-panel=Mixer] [data-id="meter"]').first();
  /** Цвета столбика точек посередине индикатора, сверху вниз. */
  const column = async () => {
    const shot = (await meter().screenshot()).toString("base64");
    return page.evaluate(async (shot) => {
      const image = new Image();
      image.src = `data:image/png;base64,${shot}`;
      await image.decode();
      const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d");
      canvas.drawImage(image, 0, 0);
      const points = canvas.getImageData(Math.floor(image.width / 4), 0, 1, image.height).data;
      return Array.from({ length: image.height }, (_, y) => [...points.slice(y * 4, y * 4 + 3)]);
    }, shot);
  };
  /** Холст показан вдвое крупнее, и края тонких линий мягкие. */
  const near = (color, wanted) => color.every((part, at) => Math.abs(part - wanted[at]) <= 80);
  /** Сколько отдельных полосок такого цвета. */
  const bands = (points, wanted) =>
    points.filter((color, y) => near(color, wanted) && !(y > 0 && near(points[y - 1], wanted))).length;
  const until = async (count, message) => {
    let got;
    for (let attempt = 0; attempt < 40; attempt += 1) {
      got = await column();
      if (count(got)) return got;
      await page.waitForTimeout(50);
    }
    assert.fail(`${message}: ${JSON.stringify(got.slice(0, 40))}`);
  };
  const saved = async () => {
    await page.waitForTimeout(SAVED_AFTER);
    return JSON.parse(readFileSync(join(data.path, "recovery", "new.reaforge.json"), "utf8"));
  };

  before(async () => {
    data = dataFolder();
    editor = await openEditor({ data: data.path });
    page = editor.page;
    act = recipe(page);
    await act.look("Микшер", "meter");
    // Цифры закрыли бы часть просветов.
    await act.set("Цифры на шкале", false);
    // Горящая полоса одного цвета: просветы и деления на ней ни с чем не спутать.
    await act.paint("Громко", "#0000ff");
    await act.paint("Средне", "#0000ff");
    await act.paint("Тихо", "#0000ff");
  });

  after(async () => {
    await editor?.close();
    data?.remove();
  });

  test("пока сегментов нет, полоса сплошная", async () => {
    await act.field("Сегменты").waitFor();
    assert.equal(bands(await column(), GROUND), 0);
  });

  test("сегменты делят полосу ровными просветами цвета фона", async () => {
    // «Фоном» названа и картинка в списке состояний: нужен образец цвета.
    const swatch = act.inspector.locator('.swatch[aria-label="Фон"]');
    await swatch.click();
    await act.inspector.locator(".colors").getByLabel("Свой цвет", { exact: true }).fill("#ff0000");
    await swatch.click();
    await act.set("Сегменты", 9);
    const whole = await until((points) => bands(points, GROUND) > 5, "сегментов нет");
    // Погасшая часть над полосой сама почти цвета фона: просветы ищем на горящей.
    const points = whole.slice(whole.findIndex((color) => near(color, LIT)));
    const starts = points.flatMap((color, y) =>
      near(color, GROUND) && !(y > 0 && near(points[y - 1], GROUND)) ? [y] : [],
    );
    const steps = starts.slice(1).map((y, at) => y - starts[at]);
    assert.ok(Math.max(...steps) - Math.min(...steps) <= 2, `шаги разные: ${steps}`);
  });

  test("деления стоят на уровнях шкалы и видны поверх полосы", async () => {
    await act.set("Сегменты", 0);
    await act.paint("Цвет делений", "#00ff00");
    await act.set("Деления", true);
    const points = await until((points) => bands(points, INK) >= 5, "делений нет");
    // 0 дБ — на 6/68 высоты от верха.
    const zero = points.findIndex((color) => near(color, INK));
    assert.ok(Math.abs(zero - (points.length * 6) / 68) <= 2, `${zero} из ${points.length}`);
    const { art } = await saved();
    const skin = art.skins.find((known) => known.meter)?.meter;
    assert.equal(skin.ticks, true);
    assert.equal(skin.segment, 0);
  });

  test("готовый вид с сегментами ставится одним нажатием", async () => {
    await act.button("Светодиоды").first().click();
    const { art } = await saved();
    assert.ok(art.skins.some((known) => known.meter?.segment > 0));
    assert.deepEqual(editor.errors, []);
  });
});
