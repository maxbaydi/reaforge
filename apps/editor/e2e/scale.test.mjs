// Цифры на шкале индикатора: видны ли они на холсте и как их спрятать.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

const SWITCH = "Цифры на шкале";

describe("цифры индикатора", () => {
  let data;
  let editor;
  let page;
  const panel = (name) => page.locator(`[data-testid=stage] [data-panel=${name}]`).first();
  const meter = (name) => panel(name).locator('[data-id="meter"]');
  const digits = (name) => meter(name).locator(".rf-scale");
  const menu = () => page.getByRole("menu");
  const inspector = () => page.locator(".inspector");
  const field = (place, name) => place.getByLabel(name, { exact: true });
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();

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

  test("у мастера в микшере цифры стоят тремя столбцами", async () => {
    await digits("MasterMixer").waitFor();
    for (const column of ["left", "middle", "right"]) {
      assert.ok((await digits("MasterMixer").locator(`.${column}`).count()) > 3, column);
    }
    const [box, own] = await Promise.all([digits("MasterMixer"), meter("MasterMixer")].map((node) => node.boundingBox()));
    assert.ok(Math.abs(box.height - own.height) < 1, "шкала не во весь индикатор");
  });

  test("цифры убираются из меню правой кнопки", async () => {
    await meter("MasterMixer").click({ button: "right" });
    const known = field(menu(), SWITCH);
    assert.equal(await known.isChecked(), true);
    await known.uncheck();
    await digits("MasterMixer").waitFor({ state: "detached" });
    await page.keyboard.press("Escape");
    await undo();
    await digits("MasterMixer").waitFor();
  });

  test("та же галочка есть во вкладке «Вид»", async () => {
    await meter("Mixer").click();
    await field(inspector(), SWITCH).waitFor();
    // Узкому индикатору цифр не положено, широкому — положены.
    await field(inspector(), "Ширина").fill("10");
    await digits("Mixer").waitFor({ state: "detached" });
    assert.ok(await inspector().getByText("цифры появятся", { exact: false }).isVisible());
    await field(inspector(), "Ширина").fill("24");
    await digits("Mixer").waitFor();
    await field(inspector(), SWITCH).uncheck();
    await digits("Mixer").waitFor({ state: "detached" });
    await field(inspector(), SWITCH).check();
    await digits("Mixer").waitFor();
  });

  test("цифры убираются со всех индикаторов одной кнопкой", async () => {
    const all = () => inspector().getByRole("button", { name: "Так у всех индикаторов", exact: true });
    await meter("MasterMixer").click();
    // Пока все индикаторы одинаковы, кнопка не нужна.
    assert.equal(await all().count(), 0);
    await field(inspector(), SWITCH).uncheck();
    await digits("MasterMixer").waitFor({ state: "detached" });
    await digits("Mixer").waitFor();
    await all().click();
    await digits("Mixer").waitFor({ state: "detached" });
    await all().waitFor({ state: "detached" });
    await undo();
    await digits("Mixer").waitFor();
  });

  test("у других элементов галочки нет", async () => {
    await panel("Mixer").locator('[data-id="mute"]').click();
    await inspector().getByRole("heading", { name: "Мьют", exact: true }).waitFor();
    assert.equal(await field(inspector(), SWITCH).count(), 0);
  });
});
