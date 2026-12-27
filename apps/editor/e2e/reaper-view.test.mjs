// Настройки вида самого REAPER: их выбирают на макете по правой кнопке, макет
// показывает выбранное, а тема запоминает, что включить в REAPER.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

/** Программа записывает несохранённую тему с задержкой, в миллисекундах. */
const SAVED_AFTER = 1200;
const UNCHANGED = "Не менять";

describe("настройки вида REAPER", () => {
  let data;
  let editor;
  let page;
  const stage = () => page.locator("[data-testid=stage]");
  const piece = (panel, id) => stage().locator(`[data-panel=${panel}]`).first().locator(`[data-id="${id}"]`);
  const menu = () => page.getByRole("menu");
  /** Настройка в меню или в списке: её название и значения. */
  const setting = (place, name) => place.getByRole("group", { name, exact: true });
  const choice = (group, name) => group.getByRole("button", { name, exact: true });
  const chosen = (group) => group.locator("[aria-pressed=true]").innerText();
  const clip = () => stage().locator(".clip-place").last();
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  const close = async () => {
    await page.keyboard.press("Escape");
    await menu().waitFor({ state: "hidden" });
  };
  /** Что тема просит включить в REAPER: из файла несохранённой темы. */
  const saved = async () => {
    await page.waitForTimeout(SAVED_AFTER);
    const text = readFileSync(join(data.path, "recovery", "new.reaforge.json"), "utf8");
    return JSON.parse(text).reaper;
  };
  /**
   * Что на дорожке лежит выше: линии сетки или клипы. Сетка поверх клипов щелчков
   * не принимает, поэтому сравниваются слои, а не то, что под указателем.
   */
  const onTop = () =>
    page.evaluate(() => {
      const lane = document.querySelector(".clip").closest("[data-lane]");
      const level = (node) => Number(getComputedStyle(node).zIndex) || 0;
      const lines = [...lane.querySelectorAll(".grid")].map((line) => level(line.parentElement));
      return Math.max(...lines) > level(lane.querySelector(".clip-place")) ? "сетка" : "клип";
    });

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

  test("по правой кнопке на клипе выбирают, каким REAPER его покажет", async () => {
    await clip().locator(".clip").click({ button: "right", position: { x: 20, y: 30 } });
    for (const name of ["Название клипа", "Кнопки на клипе", "Вид волны", "Сетка и клипы"]) {
      assert.equal(await chosen(setting(menu(), name)), UNCHANGED, name);
    }
    // Настроек микшера у клипа нет.
    assert.equal(await setting(menu(), "Мастер в микшере").count(), 0);

    const body = () => clip().locator(".clip").boundingBox();
    const name = () => clip().locator(".clip-name").boundingBox();
    assert.ok((await name()).y + (await name()).height <= (await body()).y + 1, "название не над клипом");
    await choice(setting(menu(), "Название клипа"), "Внутри").click();
    // Меню остаётся открытым: правка видна сразу, можно выбрать ещё.
    assert.equal(await chosen(setting(menu(), "Название клипа")), "Внутри");
    await until(async () => (await name()).y >= (await body()).y, "название не внутри клипа");
    await choice(setting(menu(), "Название клипа"), "Скрыто").click();
    await until(async () => (await clip().locator(".clip-name").count()) === 0, "название не скрыто");
    await close();
  });

  test("кнопки клипа и сетка на макете следуют выбору", async () => {
    // Как в REAPER после установки: кнопки на клипе есть, сетка идёт поверх клипов.
    assert.ok((await clip().locator(".clip-head .window-button").count()) >= 2);
    assert.equal(await onTop(), "сетка");
    await clip().locator(".clip").click({ button: "right", position: { x: 20, y: 30 } });
    await choice(setting(menu(), "Кнопки на клипе"), "Скрыть").click();
    await until(async () => (await clip().locator(".clip-head :is(.window-button, .gain)").count()) === 0, "кнопки на месте");
    await choice(setting(menu(), "Сетка и клипы"), "Под клипами").click();
    await until(async () => (await onTop()) === "клип", "сетка всё ещё поверх клипа");
    await close();
    // Линии сетки между клипами остались, и их цвет по-прежнему выбирается щелчком.
    assert.ok((await stage().locator("[data-lane] > .grid").count()) >= 2);
  });

  test("выбор остаётся в теме, а «Не менять» его убирает", async () => {
    assert.deepEqual(await saved(), {
      "clip-buttons": "hidden",
      "clip-name": "hidden",
      "grid-order": "under",
    });
    await clip().locator(".clip").click({ button: "right", position: { x: 20, y: 30 } });
    await choice(setting(menu(), "Кнопки на клипе"), UNCHANGED).click();
    await until(async () => (await clip().locator(".clip-head .window-button").count()) >= 2, "кнопки не вернулись");
    await close();
    assert.deepEqual(await saved(), { "clip-name": "hidden", "grid-order": "under" });
    // Выбор — обычная правка: её можно отменить.
    await page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
    await until(async () => (await clip().locator(".clip-head .window-button").count()) === 0, "отмена не сработала");
  });

  test("у линий сетки и у микшера свои настройки", async () => {
    const line = stage().locator("[data-lane] > .grid").first();
    await line.click({ button: "right" });
    assert.equal(await chosen(setting(menu(), "Сетка и клипы")), "Под клипами");
    await choice(setting(menu(), "Линии сетки"), "Скрыть").click();
    await until(async () => (await stage().locator("[data-lane] .grid").count()) === 0, "линии сетки на месте");
    await close();

    const left = async (locator) => (await locator.first().boundingBox()).x;
    const strip = () => stage().locator("[data-panel=Mixer]");
    const master = () => stage().locator("[data-panel=MasterMixer]");
    const lists = (id) => piece("Mixer", "extmixer.position").locator(`[data-list=${id}]`);
    // Как в REAPER после установки: мастер слева от полос, в полосе эффекты и посылы.
    assert.ok((await left(master())) < (await left(strip())), "мастер не слева");
    assert.equal(await lists("fxlist").count(), 1);
    assert.equal(await lists("sendlist").count(), 1);
    await piece("Mixer", "mute").click({ button: "right" });
    assert.equal(await setting(menu(), "Название клипа").count(), 0);
    await choice(setting(menu(), "Мастер в микшере"), "Справа").click();
    await until(async () => (await left(master())) > (await left(strip().last())), "мастер не справа от полос");
    await choice(setting(menu(), "Эффекты в полосе"), "Скрыть").click();
    await until(async () => (await lists("fxlist").count()) === 0, "список эффектов на месте");
    // Посылы занимают освободившееся место: их список начинается у верха области.
    const [area, sends] = await Promise.all([
      piece("Mixer", "extmixer.position").boundingBox(),
      lists("sendlist").boundingBox(),
    ]);
    assert.ok(Math.abs(sends.y - area.y) < 1.5, `посылы на ${sends.y - area.y} ниже верха`);
    await choice(setting(menu(), "Посылы в полосе"), "Скрыть").click();
    await until(async () => (await lists("sendlist").count()) === 0, "список посылов на месте");
    await choice(setting(menu(), "Посылы в полосе"), "Не менять").click();
    await close();
    const track = () => stage().locator("[data-panel=Track]");
    const lane = () => stage().locator("[data-lane]");
    assert.ok((await left(track())) < (await left(lane())), "панель треков не слева");
    await piece("Track", "mute").click({ button: "right" });
    await choice(setting(menu(), "Панель треков"), "Справа").click();
    await until(async () => (await left(track())) > (await left(lane())), "панель треков не справа от клипов");
    await close();
    const reaper = await saved();
    assert.equal(reaper["grid-lines"], "hidden");
    assert.equal(reaper["mixer-master"], "right");
    assert.equal(reaper["mixer-effects"], "hidden");
    assert.equal(reaper["tracks-side"], "right");
  });

  test("все настройки REAPER собраны в одном списке", async () => {
    await clip().locator(".clip").click({ position: { x: 20, y: 30 } });
    await page.getByRole("button", { name: "Дополнительно", exact: true }).click();
    const list = page.locator(".inspector");
    await list.getByText("включит их вместе с темой", { exact: false }).waitFor();
    const names = [
      "Название клипа",
      "Кнопки на клипе",
      "Вид волны",
      "Сетка и клипы",
      "Линии сетки",
      "Вид линий сетки",
      "Густота сетки",
      "Единицы линейки",
      "Вторая шкала линейки",
      "Место транспорта",
      "Панель треков",
      "Мастер в микшере",
      "Эффекты в полосе",
      "Посылы в полосе",
    ];
    for (const name of names) await setting(list, name).waitFor();
    assert.equal(await chosen(setting(list, "Мастер в микшере")), "Справа");
    await choice(setting(list, "Линии сетки"), "Показать").click();
    await until(async () => (await stage().locator("[data-lane] .grid").count()) >= 2, "линии сетки не вернулись");
    await choice(setting(list, "Вид волны"), "Выпрямленная").click();
    const reaper = await saved();
    assert.equal(reaper["grid-lines"], "shown");
    assert.equal(reaper.peaks, "rectified");
    await page.getByRole("button", { name: "Дополнительно", exact: true }).click();
  });

  test("выпрямленная волна видна на клипе", async () => {
    // К этому месту в списке уже выбрана выпрямленная волна.
    const wave = () => stage().locator(".clip-place .wave:not(.notes) path").first().getAttribute("d");
    const rectified = await wave();
    await clip().locator(".clip").click({ button: "right", position: { x: 20, y: 30 } });
    assert.equal(await chosen(setting(menu(), "Вид волны")), "Выпрямленная");
    await choice(setting(menu(), "Вид волны"), "Обычная").click();
    await until(async () => (await wave()) !== rectified, "волна не изменилась");
    const normal = await wave();
    await choice(setting(menu(), "Вид волны"), "Выпрямленная").click();
    await until(async () => (await wave()) === rectified, "волна не выпрямилась");
    assert.notEqual(normal, rectified);
    await close();
  });

  test("линейка показывает выбранные единицы", async () => {
    const tick = stage().locator(".ruler .tick").nth(1);
    // Как в REAPER после установки: такт с долей, а под ним время.
    assert.match(await tick.locator("b").innerText(), /^\d+\.\d+$/);
    assert.match(await tick.locator("small").innerText(), /:/);
    await tick.click({ button: "right" });
    await choice(setting(menu(), "Вторая шкала линейки"), "Нет").click();
    await until(async () => (await stage().locator(".ruler .tick small").count()) === 0, "вторая шкала на месте");
    await choice(setting(menu(), "Единицы линейки"), "Только такты").click();
    await until(async () => /^\d+$/.test(await tick.locator("b").innerText()), "у такта осталась доля");
    await choice(setting(menu(), "Единицы линейки"), "Время").click();
    await until(async () => /:/.test(await tick.locator("b").innerText()), "на линейке не время");
    await choice(setting(menu(), "Единицы линейки"), "Только такты").click();
    await close();
    const reaper = await saved();
    assert.equal(reaper["ruler-unit"], "bars-minimal");
    assert.equal(reaper["ruler-second"], "none");
  });

  test("линии сетки бывают пунктирными и сплошными, а сетка — по масштабу", async () => {
    const lines = stage().locator("[data-lane] > .grid");
    // Как в REAPER после установки: пунктир.
    const isDotted = () => lines.first().evaluate((line) => line.classList.contains("dotted"));
    assert.equal(await isDotted(), true);
    await lines.first().click({ button: "right" });
    await choice(setting(menu(), "Вид линий сетки"), "Сплошные").click();
    await until(async () => !(await isDotted()), "линии всё ещё пунктиром");
    await choice(setting(menu(), "Густота сетки"), "По масштабу").click();
    await close();
    const reaper = await saved();
    assert.equal(reaper["grid-style"], "solid");
    assert.equal(reaper["grid-density"], "adaptive");
  });

  test("транспорт встаёт туда, где он будет в REAPER", async () => {
    const top = async (selector) => (await stage().locator(selector).first().boundingBox()).y;
    const transport = () => top("[data-panel=Transport]");
    // Как в REAPER после установки: между клипами и микшером.
    assert.ok((await transport()) > (await top(".ruler")), "транспорт не под клипами");
    assert.ok((await transport()) < (await top("[data-panel=Mixer]")), "транспорт не над микшером");
    await piece("Transport", "play").click({ button: "right" });
    await choice(setting(menu(), "Место транспорта"), "Внизу окна").click();
    await until(async () => (await transport()) > (await top("[data-panel=Mixer]")), "транспорт не внизу окна");
    await choice(setting(menu(), "Место транспорта"), "Под клипами").click();
    await until(async () => (await transport()) > (await top(".ruler")), "транспорт не вернулся под клипы");
    // Над линейкой REAPER ставит его так же высоко, как вверху окна.
    await choice(setting(menu(), "Место транспорта"), "Над линейкой").click();
    await until(async () => (await transport()) < (await top(".ruler")), "транспорт не над линейкой");
    await choice(setting(menu(), "Место транспорта"), "Вверху окна").click();
    await until(async () => (await transport()) < (await top(".ruler")), "транспорт не вверху окна");
    await close();
    assert.equal((await saved())["transport-place"], "top");
  });
});
