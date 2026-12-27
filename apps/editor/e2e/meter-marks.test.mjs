// Цифры шкалы рядом с индикатором: REAPER пишет их только внутри, а рядом их
// ставит тема своими надписями. На холсте они стоят там же.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { recipe } from "./recipe.mjs";
import { dataFolder, openEditor } from "./window.mjs";

/** Программа записывает несохранённую тему с задержкой, в миллисекундах. */
const SAVED_AFTER = 1200;
const SIDE = "Цифры рядом";
const SIZE = "Размер букв";
/** Верх шкалы индикатора REAPER и сколько децибел на ней помещается. */
const [TOP, RANGE] = [6, 68];

describe("цифры рядом с индикатором", () => {
  let data;
  let editor;
  let page;
  let act;
  const strip = () => page.locator("[data-testid=stage] [data-panel=Mixer]").first();
  const box = (locator) => locator.evaluate((element) => element.getBoundingClientRect().toJSON());
  const meter = () => box(strip().locator('[data-id="meter"]').first());
  /** Цифры на холсте: текст и место. */
  const marks = () =>
    strip()
      .locator(".rf-mark")
      .evaluateAll((all) => all.map((mark) => ({ text: mark.innerText, ...mark.getBoundingClientRect().toJSON() })));
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(`${message}: ${JSON.stringify(await marks())}`);
  };
  const saved = async () => {
    await page.waitForTimeout(SAVED_AFTER);
    const text = readFileSync(join(data.path, "recovery", "new.reaforge.json"), "utf8");
    const elements = JSON.parse(text).panels.mixer.elements;
    return elements.find((element) => element.id === "meter").props;
  };

  before(async () => {
    data = dataFolder();
    editor = await openEditor({ data: data.path });
    page = editor.page;
    act = recipe(page);
  });

  after(async () => {
    await editor?.close();
    data?.remove();
  });

  test("пока цифр нет, у индикатора нет ни шрифта, ни места под них", async () => {
    await act.look("Микшер", "meter");
    await act.field(SIDE).waitFor();
    assert.equal(await act.field(SIZE).count(), 0);
    assert.equal(await act.field("Место под цифры").count(), 0);
    assert.deepEqual(await marks(), []);
  });

  test("цифры встают слева от индикатора на своих уровнях", async () => {
    await act.set(SIDE, { option: "Слева" });
    await until(async () => (await marks()).length >= 6, "цифр нет");
    const [all, own] = [await marks(), await meter()];
    assert.ok(all.every((mark) => mark.right <= own.left + 0.5), JSON.stringify({ all, own }));
    const texts = all.map((mark) => mark.text);
    assert.ok(["0", "-12", "-24", "-36", "-48"].every((text) => texts.includes(text)), texts.join(" "));
    // Каждая цифра стоит на своей доле высоты индикатора.
    for (const mark of all) {
      const level = own.top + ((TOP - Number(mark.text)) / RANGE) * own.height;
      const middle = (mark.top + mark.bottom) / 2;
      assert.ok(Math.abs(middle - level) <= 1.5, `${mark.text}: ${middle}, а не ${level}`);
    }
  });

  test("у цифр появляются шрифт, цвет и место", async () => {
    await act.field(SIZE).waitFor();
    const width = async () => (await marks())[0].width;
    const before = await width();
    await act.set("Место под цифры", before + 10);
    await until(async () => (await width()) > before + 5, "место прежнее");
    const size = () => strip().locator(".rf-mark").first().evaluate((mark) => parseFloat(getComputedStyle(mark).fontSize));
    await act.set(SIZE, 8);
    await until(async () => (await size()) === 8, "размер букв прежний");
  });

  test("цифры можно поставить справа", async () => {
    await act.set(SIDE, { option: "Справа" });
    await until(async () => {
      const [all, own] = [await marks(), await meter()];
      return all.length >= 6 && all.every((mark) => mark.left >= own.right - 0.5);
    }, "цифры не справа");
    const props = await saved();
    assert.equal(props.marks, 1);
    assert.ok(props.font >= 1, JSON.stringify(props));
  });

  test("цифру нельзя выбрать: щелчок проходит сквозь неё", async () => {
    const events = await strip().locator(".rf-mark").first().evaluate((mark) => getComputedStyle(mark).pointerEvents);
    assert.equal(events, "none");
    assert.equal(await strip().locator(".rf-mark[data-id]").count(), 0);
  });

  test("без цифр всё возвращается", async () => {
    await act.set(SIDE, { option: "Нет" });
    await until(async () => (await marks()).length === 0, "цифры остались");
    assert.equal(await act.field(SIZE).count(), 0);
    assert.deepEqual(editor.errors, []);
  });
});
