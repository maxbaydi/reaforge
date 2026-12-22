// MIDI на холсте: клип с нотами, редактор MIDI, список событий и нотный стан.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

describe("MIDI на холсте", () => {
  let data;
  let editor;
  let page;
  const stage = () => page.locator("[data-testid=stage]");
  const button = (name) => page.getByRole("button", { name, exact: true });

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

  test("список событий MIDI показывает те же ноты строками", async () => {
    const list = stage().locator(".midi-list");
    const texts = (row) => row.locator(".word").allInnerTexts();
    // Шапку рисует Windows: это не часть темы.
    assert.deepEqual(await list.locator(".titles span").allInnerTexts(), [
      "Index",
      "Position",
      "Length",
      "Channel",
      "Type",
      "Parameter",
      "Value",
    ]);
    assert.equal(await list.locator(".titles [data-key]").count(), 0);
    assert.equal(await list.locator(".event").count(), 12);
    // Первая нота примера — соль малой октавы в начале второго такта.
    assert.deepEqual(await texts(list.locator(".event").first()), ["1 <<", "2.1.00", "0.1.00", "1", "Note", "G3", "91"]);
    // Ноты, выбранные в редакторе, выбраны и здесь; выключенная помечена.
    const chosen = list.locator(".event[data-key=midieditorlist_selbg]");
    assert.equal(await chosen.count(), 2);
    assert.equal(await chosen.locator(".word[data-key=midieditorlist_selfg]").count(), 14);
    assert.deepEqual((await texts(chosen.first())).slice(1, 6), ["2.4.00", "0.1.00", "1", "Note", "C#4"]);
    assert.equal(await list.locator(".event", { hasText: "MUTED" }).count(), 1);
    assert.equal(await list.locator(".event[data-key=midieditorlist_bg] .word[data-key=midieditorlist_fg]").count(), 70);
    // Линии — под каждой строкой и между столбцами.
    assert.equal(await list.locator(".rule[data-key=midieditorlist_grid]").count(), 12);
    assert.equal(await list.locator(".column-line[data-key=midieditorlist_grid]").count(), 6);
    // Столбцы шапки и строк совпадают.
    const edges = (selector) =>
      list.locator(selector).evaluateAll((nodes) => nodes.map((node) => Math.round(node.getBoundingClientRect().x)));
    assert.deepEqual(await edges(".event:first-child .cell"), await edges(".titles span"));
  });

  test("нотный стан показывает ноты, выделение и петлю", async () => {
    const score = stage().locator(".midi-score");
    const count = (selector) => score.locator(selector).count();
    assert.equal(await count("svg .staff"), 10, "два стана по пять линеек");
    assert.equal(await count("svg .notehead"), 12);
    assert.equal(await count("svg .sharp"), 2, "до-диез и фа-диез");
    assert.equal(await count("svg .ledger"), 2, "до первой октавы стоит на добавочной линейке");
    assert.equal(await count("svg .rest"), 6);
    assert.equal(await count("svg .clef"), 2);
    // Выбранные ноты — с полоской длины цветом выбранной ноты.
    assert.equal(await count(".length[data-key=midi_notefg]"), 2);
    assert.equal(await count(".selection[data-key=score_timesel]"), 1);
    assert.equal(await count(".flag[data-key=score_loop]"), 2);
    assert.equal(await count(".caret[data-key=col_cursor]"), 1);
    assert.equal(await count(".head[data-key=midi_editcurs]"), 1);
    // Сетка внутри выделения светлая, как лист, вне его — цветом нот.
    assert.equal(await count(".step[data-key=score_bg]"), 3);
    assert.equal(await count(".step[data-key=score_fg]"), 18);
    // Ноты не искажены и не выходят за лист.
    const [sheet, heads] = await Promise.all([
      score.locator(".sheet").boundingBox(),
      score.locator("svg .notehead").evaluateAll((nodes) => nodes.map((node) => node.getBoundingClientRect().toJSON())),
    ]);
    for (const head of heads) {
      assert.ok(head.x >= sheet.x && head.right <= sheet.x + sheet.width && head.y >= sheet.y && head.bottom <= sheet.y + sheet.height);
      assert.ok(head.width / head.height > 1.1 && head.width / head.height < 1.7, `головка ${head.width}×${head.height}`);
    }
    // Лист виден целиком: оба стана помещаются по высоте.
    const pane = await score.boundingBox();
    assert.ok(sheet.height <= pane.height + 0.5, `лист ${sheet.height}, место ${pane.height}`);
  });

  test("щелчок по строке списка и по ноте на стане открывает их цвет", async () => {
    const opens = async (target, key, position) => {
      await target.click({ position });
      await page.locator(`.inspector [data-color=${key}][data-chosen=true]`).waitFor();
      await button("Всё окно").click();
    };
    await opens(stage().locator(".midi-list .event .word").first(), "midieditorlist_fg");
    await opens(stage().locator(".midi-list .event[data-key=midieditorlist_selbg] .cell").last(), "midieditorlist_selbg");
    await opens(stage().locator(".midi-score svg .notehead").first(), "score_fg");
    // Посередине выделения идёт линия сетки, поэтому щелчок — у его края.
    await opens(stage().locator(".midi-score .selection"), "score_timesel", { x: 4, y: 4 });
    await stage().locator(".midi-score").click({ position: { x: 3, y: 3 } });
    await page.locator(".inspector [data-color=score_bg][data-chosen=true]").waitFor();
    await button("Всё окно").click();
  });

  test("клип MIDI показывает ноты, а не волну", async () => {
    const path = stage().locator(".clip-place", { hasText: "Bass MIDI" }).locator(".wave path");
    const drawing = await path.getAttribute("d");
    // Каждая нота — замкнутый прямоугольник.
    assert.equal(drawing.split("M").length - 1, 16);
    assert.ok(drawing.includes("z") && !drawing.includes("L"));
  });
});
