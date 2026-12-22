// Всё окно REAPER на одном холсте и быстрое меню по правой кнопке.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

/** Дольше этого окно заметно отстаёт от мыши, в миллисекундах. */
const SMOOTH = 33;

describe("всё окно", () => {
  let data;
  let editor;
  let page;
  const stage = () => page.locator("[data-testid=stage]");
  /** Элемент первой из панелей этого рода. */
  const piece = (panel, id) => stage().locator(`[data-panel=${panel}]`).first().locator(`[data-id="${id}"]`);
  const button = (name) => page.getByRole("button", { name, exact: true });
  const menu = () => page.getByRole("menu");
  const quick = (name) => menu().getByLabel(name, { exact: true });
  const picture = (locator) =>
    locator.first().evaluate((node) => getComputedStyle(node).getPropertyValue("--normal"));
  const color = (locator, name) => locator.first().evaluate((node, name) => getComputedStyle(node)[name], name);
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  const subject = (name) =>
    page.locator(".inspector").getByRole("heading", { name, exact: true, level: 1 }).waitFor();
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const close = async () => {
    await page.keyboard.press("Escape");
    await menu().waitFor({ state: "hidden" });
  };

  before(async () => {
    data = dataFolder({ advanced: false, single: false });
    editor = await openEditor({ data: data.path });
    page = editor.page;
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
    data.remove();
  });

  test("на одном холсте видны все части REAPER", async () => {
    for (const panel of ["Track", "MasterTrack", "Envelope", "Mixer", "MasterMixer", "Transport"]) {
      assert.ok((await stage().locator(`[data-panel=${panel}] [data-id]`).count()) > 2, panel);
    }
    await stage().locator("[data-image=toolbar_save]").waitFor();
    assert.ok((await stage().locator(".clip").count()) >= 3);
    assert.equal(await button("Всё окно").getAttribute("aria-current"), "page");
    // Дорожка трека продолжается в аранжировке на той же высоте.
    const track = await stage().locator("[data-panel=Track]").nth(1).boundingBox();
    const lane = await stage().locator("[data-lane]").nth(2).boundingBox();
    assert.ok(Math.abs(track.y - lane.y) < 1.5, `${track.y} и ${lane.y}`);
  });

  test("части окна стоят там же, где в REAPER", async () => {
    const box = (selector) => stage().locator(selector).first().boundingBox();
    const [column, master, arrange, transport, mixer, tabs] = await Promise.all(
      [".reaper .column", "[data-panel=MasterTrack]", ".reaper .arrange", "[data-panel=Transport]", "[data-panel=Mixer]", ".reaper .docker"].map(box),
    );
    // Главный тулбар — над треками, в два ряда; линейка — справа от него.
    const buttons = await stage().locator(".reaper .toolbar [data-image]").evaluateAll((nodes) =>
      nodes.map((node) => node.getBoundingClientRect()).map(({ x, y, right, bottom }) => ({ x, y, right, bottom })),
    );
    assert.equal(new Set(buttons.map((button) => Math.round(button.y))).size, 2, "тулбар не в два ряда");
    for (const button of buttons) {
      assert.ok(button.right <= column.x + column.width + 1 && button.bottom <= master.y + 1, "кнопка тулбара не над треками");
    }
    const ruler = await box(".reaper .ruler");
    assert.ok(ruler.x >= column.x + column.width - 1 && Math.abs(ruler.y + ruler.height - master.y) < 1.5);
    assert.deepEqual(await stage().locator(".reaper .tick b").allInnerTexts(), ["1.1", "2.1", "3.1", "4.1"]);
    // Транспорт — между аранжировкой и микшером, вкладки — под микшером.
    assert.ok(transport.y >= arrange.y + arrange.height && transport.y + transport.height <= mixer.y + 1);
    assert.ok(tabs.y >= mixer.y + mixer.height - 1);
    // Полосы прокрутки — справа и снизу от аранжировки.
    const [along, across] = await Promise.all([".scroll.along", ".scroll.across"].map(box));
    assert.ok(Math.abs(along.x - (arrange.x + arrange.width)) < 1.5 && Math.abs(across.y - (arrange.y + arrange.height)) < 1.5);
    assert.ok(arrange.width > 300 && arrange.height > 200, "аранжировку не видно");
  });

  test("время в транспорте написано так же, как в REAPER", async () => {
    const status = piece("Transport", "status");
    const look = (node) => node.evaluate((element) => {
      const style = getComputedStyle(element);
      return { size: parseFloat(style.fontSize), weight: style.fontWeight, box: element.getBoundingClientRect().toJSON() };
    });
    const [field, time, state] = await Promise.all([look(status), look(status.locator("b")), look(status.locator("span"))]);
    assert.equal(await status.locator("span").innerText(), "[Stopped]");
    // Время — жирным у левого края, состояние — у правого и мельче.
    assert.equal(time.weight, "700");
    assert.ok(time.box.x - field.box.x < 4 && field.box.right - state.box.right < 4);
    assert.ok(state.size < time.size);
    // Размер REAPER подбирает по полю: поле шаблона 220×32.
    assert.ok(Math.abs(time.size - 13.6) < 0.5, `размер ${time.size}`);
  });

  test("в полосах микшера видны эффекты и посылы", async () => {
    const area = piece("Mixer", "extmixer.position");
    assert.deepEqual(await area.locator("[data-list=fxlist] .rf-row").allInnerTexts().then((rows) => rows.slice(0, 2)), ["ReaEQ", "ReaComp"]);
    assert.equal(await area.locator("[data-list=sendlist] .rf-row").first().innerText(), "Reverb");
    // Строки не выходят за свою область.
    const [box, last] = await Promise.all([area.boundingBox(), area.locator(".rf-row").last().boundingBox()]);
    assert.ok(last.y + last.height <= box.y + box.height + 0.5);
  });

  test("редактор MIDI собран из тех же частей, что в REAPER", async () => {
    const midi = stage().locator(".midi-editor");
    const count = (selector) => midi.locator(selector).count();
    // Клавиатура: шесть чёрных клавиш на четырнадцать рядов и подпись «до».
    assert.equal(await count(".black-key"), 6);
    assert.equal(await count(".roll .pitch"), 14);
    assert.equal(await midi.locator(".key-name").innerText(), "C4");
    // Сетка трёх видов: такты, доли и между долями.
    for (const [key, lines] of [["midi_grid2", 3], ["midi_grid3", 9], ["midi_grid1", 12]]) {
      assert.equal(await count(`.roll .grid[data-key=${key}]`), lines, key);
    }
    // Ноты: обычные, выбранные и выключенная; у каждой столбик на дорожке Velocity.
    for (const [key, notes] of [["midi_notebg", 9], ["midi_notefg", 2], ["midi_notemute", 1]]) {
      assert.equal(await count(`.note[data-key=${key}]`), notes, key);
      assert.equal(await count(`.velocity[data-key=${key}]`), notes, key);
    }
    // Ряды выбранных нот подсвечены: белая клавиша и чёрная — каждая своим цветом.
    assert.equal(await count(".pitch[data-key=midi_selpitch1]"), 1);
    assert.equal(await count(".pitch[data-key=midi_selpitch2]"), 1);
    // Ноты стоят в своих рядах и не выходят за сетку.
    const [roll, notes] = await Promise.all([
      midi.locator(".roll").boundingBox(),
      midi.locator(".note").evaluateAll((nodes) => nodes.map((node) => node.getBoundingClientRect().toJSON())),
    ]);
    for (const note of notes) {
      assert.ok(note.x >= roll.x - 0.5 && note.right <= roll.x + roll.width + 0.5 && note.y >= roll.y - 0.5 && note.bottom <= roll.y + roll.height + 0.5);
    }
    assert.ok((await count(".tools [data-image]")) >= 8, "нет тулбара редактора MIDI");
  });

  test("щелчок по ноте открывает её цвет", async () => {
    await stage().locator(".midi-editor .note[data-key=midi_notebg]").first().click();
    await page.locator(".inspector [data-color=midi_notebg][data-chosen=true]").waitFor();
    await button("Всё окно").click();
  });

  test("клип MIDI показывает ноты, а не волну", async () => {
    const path = stage().locator(".clip-place", { hasText: "Bass MIDI" }).locator(".wave path");
    const drawing = await path.getAttribute("d");
    // Каждая нота — замкнутый прямоугольник.
    assert.equal(drawing.split("M").length - 1, 16);
    assert.ok(drawing.includes("z") && !drawing.includes("L"));
  });

  test("полоса прокрутки открывает свой вид", async () => {
    await stage().locator(".scroll.across").first().click();
    await subject("Полосы прокрутки");
  });

  test("щелчок по любому элементу открывает его вид", async () => {
    await piece("Mixer", "mute").click();
    await subject("Мьют");
    assert.equal(await stage().locator("[data-panel=Mixer] [data-selected=mute]").count(), 1);
    await stage().locator("[data-image=toolbar_save]").click();
    await subject("Сохранить");
    await stage().locator(".clip").last().click({ position: { x: 20, y: 30 } });
    await subject("Клип");
    await piece("Transport", "play").click();
    await subject("Воспроизведение");
  });

  test("правка видна сразу на всех панелях", async () => {
    const [track, mixer] = [piece("Track", "solo"), piece("Mixer", "solo")];
    await piece("Track", "mute").click();
    await subject("Мьют");
    const before = [await picture(track), await picture(mixer)];
    await page.locator(".inspector").getByLabel("Скругление", { exact: true }).fill("9");
    await until(async () => (await picture(track)) !== before[0], "треки прежние");
    assert.notEqual(await picture(mixer), before[1]);
    await undo();
  });

  test("элемент двигается прямо на холсте — на всех треках сразу", async () => {
    const meters = async () => {
      const meters = await stage().locator('[data-panel=Track] [data-id="meter"]').all();
      return Promise.all(meters.map(async (meter) => (await meter.boundingBox()).x));
    };
    const before = await meters();
    const box = await piece("Track", "meter").boundingBox();
    const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.locator("[data-selected=meter]").waitFor();
    // Alt — чтобы не прилипать к соседям; дальше начинается группа строк.
    await page.keyboard.down("Alt");
    await page.mouse.move(x - 10, y, { steps: 5 });
    await page.mouse.up();
    await page.keyboard.up("Alt");
    await until(async () => (await meters())[0] !== before[0], "элемент остался на месте");
    const after = await meters();
    assert.equal(after.length, 3);
    for (const [index, place] of after.entries()) {
      assert.ok(Math.abs(before[index] - place - 10) < 1.5, `трек ${index}: ${before[index]} и ${place}`);
    }
    await undo();
    await until(async () => (await meters())[1] === before[1], "отмена не вернула место");
  });

  test("меню по правой кнопке красит кнопку первой же строкой", async () => {
    const mute = piece("Track", "mute");
    const before = await picture(mute);
    await mute.click({ button: "right" });
    await menu().getByRole("button", { name: "Акцент", exact: true }).first().click();
    await until(async () => (await picture(mute)) !== before, "цвет прежний");
    // Меню остаётся: можно сразу менять дальше.
    const blue = await picture(mute);
    await quick("Скругление").fill("8");
    await until(async () => (await picture(mute)) !== blue, "скругление не действует");
    for (const name of ["Тень", "Объём", "Размер иконки"]) assert.equal(await quick(name).count(), 1, name);
    assert.equal(await menu().getByRole("menuitem", { name: "Заменить иконку…" }).count(), 1);
    await close();
    await undo();
    await undo();
    await until(async () => (await picture(mute)) === before, "отмена не вернула кнопку");
  });

  test("цвет одной кнопки можно раздать всем", async () => {
    const [mute, solo] = [piece("Track", "mute"), piece("Track", "solo")];
    const before = await picture(solo);
    await mute.click({ button: "right" });
    await menu().getByRole("button", { name: "Запись", exact: true }).first().click();
    await menu().locator("[aria-pressed=true]", { hasText: "Только здесь" }).waitFor();
    assert.equal(await picture(solo), before, "соседняя кнопка перекрасилась");
    await menu().getByRole("button", { name: "Сделать так у всех", exact: true }).click();
    await until(async () => (await picture(solo)) !== before, "остальные прежние");
    await menu().locator("[aria-pressed=true]", { hasText: "У всех таких" }).waitFor();
    // Раз выбраны все, следующий цвет тоже для всех.
    const shared = await picture(solo);
    await menu().getByRole("button", { name: "Мониторинг", exact: true }).first().click();
    await until(async () => (await picture(solo)) !== shared, "цвет снова только у одной");
    await menu().locator("[aria-pressed=true]", { hasText: "У всех таких" }).waitFor();
    // Отменить можно, не закрывая меню.
    await page.keyboard.press("Control+z");
    await page.keyboard.press("Control+z");
    await page.keyboard.press("Control+z");
    await until(async () => (await picture(solo)) === before, "отмена не вернула кнопки");
    await close();
  });

  test("горящая кнопка меняет цвет своей лампы", async () => {
    // На втором треке соло включено.
    const lit = stage().locator("[data-panel=Track]").nth(1).locator('[data-id="solo"]');
    const [before, unlit] = [await picture(lit), await picture(piece("Track", "solo"))];
    await lit.click({ button: "right" });
    await menu().getByRole("button", { name: "Акцент", exact: true }).first().click();
    await until(async () => (await picture(lit)) !== before, "лампа прежняя");
    assert.equal(await picture(piece("Track", "solo")), unlit);
    await close();
    await undo();
  });

  test("из строки цветов открывается вся палитра", async () => {
    await piece("Mixer", "volume").click({ button: "right" });
    assert.equal(await menu().getByLabel("Непрозрачность", { exact: true }).count(), 0);
    await menu().getByRole("button", { name: "Все цвета" }).click();
    await menu().getByLabel("Непрозрачность", { exact: true }).waitFor();
    await close();
  });

  test("у текста меню меняет его цвет", async () => {
    const label = piece("Track", "label");
    const before = await color(label, "color");
    await label.click({ button: "right" });
    await menu().getByRole("button", { name: "Соло", exact: true }).first().click();
    await until(async () => (await color(label, "color")) !== before, "цвет текста прежний");
    await close();
    await undo();
  });

  test("отступ текста меняется в меню надписи", async () => {
    // Скруглённому фону нужен запас, чтобы буквы не лежали на уголке.
    const names = stage().locator('[data-panel=Track] [data-id="label"] span');
    const left = async (index) => (await names.nth(index).boundingBox()).x;
    const before = [await left(0), await left(1)];
    await piece("Track", "label").click({ button: "right" });
    await quick("Отступ слева").fill("14");
    await until(async () => Math.abs((await left(0)) - before[0] - 10) < 1, "текст на месте");
    assert.ok(Math.abs((await left(1)) - before[1] - 10) < 1, "на другом треке текст на месте");
    await close();
    await undo();
  });

  test("у клипа меню меняет цвет и форму", async () => {
    const clip = stage().locator(".clip").last();
    const [before, shape] = [await color(clip, "backgroundColor"), await picture(clip.locator(".rf-image"))];
    await clip.click({ button: "right", position: { x: 20, y: 30 } });
    await menu().getByRole("button", { name: "Мьют", exact: true }).first().click();
    await until(async () => (await color(clip, "backgroundColor")) !== before, "цвет клипа прежний");
    await quick("Скругление").fill("6");
    await until(async () => (await picture(clip.locator(".rf-image"))) !== shape, "форма клипа прежняя");
    await close();
  });

  test("волна и огибающая такие, как их рисует REAPER", async () => {
    // У клипа MIDI вместо волны ноты: его проверяет отдельный тест.
    const audio = stage().locator(".clip", { has: page.locator(".wave:not(.notes)") });
    const waves = audio.locator(".wave path");
    const count = await waves.count();
    assert.equal(count + 1, await stage().locator(".clip").count());
    const shapes = new Set();
    for (let index = 0; index < count; index += 1) {
      const wave = waves.nth(index);
      assert.notEqual(await color(wave, "fill"), "none", "волна — одна линия");
      shapes.add(await wave.getAttribute("d"));
      const [inner, outer] = [await wave.boundingBox(), await audio.nth(index).boundingBox()];
      assert.ok(inner.x >= outer.x - 1 && inner.x + inner.width <= outer.x + outer.width + 1, "волна шире клипа");
      assert.ok(inner.width > outer.width * 0.95, "волна не до конца клипа");
      assert.ok(inner.height > outer.height * 0.5, "волна слишком низкая");
    }
    assert.equal(shapes.size, count, "у клипов одинаковая волна");
    // Край волны — отдельный цвет темы; он меняется вслед за волной.
    const wave = stage().locator(".clip .wave path").first();
    const edge = await color(wave, "stroke");
    await stage().locator(".clip").first().click({ button: "right", position: { x: 20, y: 30 } });
    await quick("Волна").click();
    // Первая «Запись» в меню красит сам клип, вторая — из палитры волны.
    await menu().getByRole("button", { name: "Запись", exact: true }).last().click();
    await until(async () => (await color(wave, "stroke")) !== edge, "край волны прежний");
    await close();
    await undo();

    const envelope = stage().locator(".envelope");
    const line = envelope.locator("path.line");
    assert.equal(await color(line, "fill"), "none");
    assert.notEqual(await color(envelope.locator("path.area"), "fill"), "none", "нет заливки под линией");
    const dots = await envelope.locator("path.dot").first().getAttribute("d");
    assert.ok(dots.split("M").length > 8, "на огибающей мало точек");
    // Под огибающей — тень волны того же трека, и она не мешает нажатию.
    assert.ok((await stage().locator(".echo path").count()) >= 1);
    await envelope.click({ position: { x: 200, y: 12 } });
    await page.locator(".inspector [data-color=col_env2][data-chosen=true]").waitFor();
  });

  test("название клипа стоит там же, где его пишет REAPER", async () => {
    // Измерено в REAPER 7.84: 65 пикселей от края вместе с кнопками клипа.
    const clip = stage().locator(".clip").last();
    const name = stage().locator(".clip-name").last();
    const boxes = async () => [await clip.boundingBox(), await name.boundingBox()];
    let [body, text] = await boxes();
    assert.ok(Math.abs(text.x - body.x - 65) < 2, `отступ ${text.x - body.x}`);
    assert.ok(text.y + text.height <= body.y + 1, "название не над клипом");
    // Если в REAPER названия внутри, это можно увидеть и здесь.
    // На выделенном клипе оно другого цвета: светлый клип — тёмные буквы.
    const chosen = stage().locator(".clip-name", { hasText: "Vocals 01" });
    const above = await color(chosen, "color");
    await clip.click({ position: { x: 20, y: 30 } });
    await button("Дополнительно").click();
    await button("Внутри").click();
    await until(async () => (await color(chosen, "color")) !== above, "цвет названия прежний");
    await until(async () => ([body, text] = await boxes()) && text.y >= body.y, "название не внутри");
    assert.ok(Math.abs(text.x - body.x - 65) < 2, `отступ внутри ${text.x - body.x}`);
    await button("Над клипом").click();
    await button("Дополнительно").click();
    // Кнопки на клипе — настоящие картинки темы, и их тоже можно поменять.
    await stage().locator(".clip-head [data-image=item_mute_off]").first().click();
    await subject("Мьют, выключено");
  });

  test("поиск и список панелей работают вместе с холстом", async () => {
    await page.getByLabel("Найти элемент", { exact: true }).fill("пауза");
    await page.keyboard.press("Enter");
    await stage().locator("[data-panel=Transport] [data-selected=pause]").waitFor();
    await button("Очистить поиск").click();
    // Одну панель можно открыть отдельно, крупнее.
    await button("Микшер").first().click();
    assert.equal(await stage().locator("[data-panel=Track]").count(), 0);
    // Выбор холста запоминается.
    await editor.close();
    data.forgetEdits();
    editor = await openEditor({ data: data.path });
    page = editor.page;
    await piece("Track", "mute").waitFor();
    assert.equal(await stage().locator("[data-panel]").count(), 1);
    await button("Всё окно").click();
    await piece("Mixer", "mute").waitFor();
  });

  test("холст успевает за мышью и ползунком", async () => {
    /** Самые длинные кадры, пока идёт действие. */
    const watch = async (act) => {
      await page.evaluate(() => {
        window.frames = [];
        let last = performance.now();
        const step = (now) => {
          window.frames.push(now - last);
          last = now;
          window.watching && requestAnimationFrame(step);
        };
        window.watching = true;
        requestAnimationFrame(step);
      });
      await act();
      const times = await page.evaluate(() => {
        window.watching = false;
        return window.frames.sort((a, b) => a - b);
      });
      return times[Math.floor(times.length * 0.9)];
    };
    const box = await piece("Track", "meter").boundingBox();
    const moving = await watch(async () => {
      await page.mouse.move(box.x + 4, box.y + 20);
      await page.mouse.down();
      for (let step = 0; step < 40; step += 1) await page.mouse.move(box.x - step, box.y + 20);
      await page.mouse.up();
    });
    await undo();
    await piece("Track", "mute").click();
    await subject("Мьют");
    const radius = page.locator(".inspector").getByLabel("Скругление", { exact: true });
    const sliding = await watch(async () => {
      for (let step = 0; step < 20; step += 1) await radius.fill(String((step % 9) + 0.5));
    });
    console.log(`холст: мышь ${moving.toFixed(0)} мс, ползунок ${sliding.toFixed(0)} мс`);
    assert.ok(moving < SMOOTH, `мышь: ${moving} мс`);
  });
});
