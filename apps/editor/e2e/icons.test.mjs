// Найти элемент по слову и заменить его иконку: из меню, из каталога, мышью.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { openEditor } from "./window.mjs";

describe("поиск и замена иконок", () => {
  let editor;
  let page;
  const button = (name) => page.getByRole("button", { name, exact: true });
  const item = (name) => page.getByRole("menuitem", { name });
  const found = page => page.getByRole("list", { name: "Найденное" }).getByRole("button");
  const finder = () => page.getByLabel("Найти элемент", { exact: true });
  const piece = (id) => `[data-testid=stage] [data-id="${id}"]`;
  const picture = (selector) =>
    page.locator(selector).first().evaluate((node) => getComputedStyle(node).getPropertyValue("--normal"));
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  const subject = (name) =>
    page.locator(".inspector").getByRole("heading", { name, exact: true }).first().waitFor();
  /** Несёт мышью от одного места к другому. */
  const carry = async (from, to) => {
    const center = async (locator) => {
      const box = await locator.boundingBox();
      return [box.x + box.width / 2, box.y + box.height / 2];
    };
    await page.mouse.move(...(await center(from)));
    await page.mouse.down();
    const end = await center(to);
    await page.mouse.move(end[0] - 12, end[1] - 6, { steps: 4 });
    await page.mouse.move(...end, { steps: 3 });
  };

  before(async () => {
    editor = await openEditor();
    page = editor.page;
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
  });

  test("кнопка находится по слову на любом языке", async () => {
    await page.keyboard.press("Control+f");
    await page.keyboard.type("mute", { delay: 30 });
    // Поле не теряет фокус, когда вместо панелей появляется список.
    assert.equal(await finder().inputValue(), "mute");
    await until(async () => (await found(page).count()) > 3, "нет результатов");
    assert.match(await found(page).first().innerText(), /^Мьют\s+Треки$/);
    await page.keyboard.press("Enter");
    await page.locator("[data-selected=mute]").waitFor();
    await subject("Мьют");
    // Место сужает поиск и открывает другую панель.
    await finder().fill("мьют микшер");
    await found(page).first().click();
    await page.locator('nav[aria-label="Панели"]').waitFor({ state: "hidden" });
    await page.locator("[data-selected=mute]").waitFor();
    await finder().press("Escape");
    assert.equal(await button("Микшер").first().getAttribute("aria-current"), "page");
  });

  test("кнопка тулбара находится по обычному слову", async () => {
    await finder().fill("дискета");
    await page.keyboard.press("Enter");
    await until(
      async () => (await page.locator("[data-image=toolbar_save]").getAttribute("aria-pressed")) === "true",
      "кнопка не выбрана",
    );
    await finder().fill("абракадабра");
    await page.getByText("Ничего не нашлось").waitFor();
    await button("Очистить поиск").click();
    await button("Треки").first().click();
  });

  test("меню по правой кнопке ставит иконку из каталога", async () => {
    const before = await picture(piece("mute"));
    await page.locator(piece("mute")).click({ button: "right" });
    await item("Заменить иконку…").waitFor();
    // Возвращать нечего, пока ничего не меняли.
    assert.equal(await item("Вернуть обычную иконку").count(), 0);
    await item("Выбрать иконку из каталога").click();
    await button("Звезда").click();
    await until(async () => (await picture(piece("mute"))) !== before, "иконка прежняя");
    await page.locator(piece("mute")).click({ button: "right" });
    await item("Вернуть обычную иконку").click();
    await until(async () => (await picture(piece("mute"))) === before, "иконка не вернулась");
  });

  test("меню закрывается и не мешает клавишам", async () => {
    await page.locator(piece("mute")).click({ button: "right" });
    await item("Удалить с панели").waitFor();
    await page.keyboard.press("Escape");
    await page.getByRole("menu").waitFor({ state: "hidden" });
    await page.locator("[data-selected=mute]").waitFor();
    // Из списка слоёв открывается то же меню.
    await page.locator("[data-layer=mute]").click({ button: "right" });
    await item("Удалить с панели").click();
    await page.locator(piece("mute")).waitFor({ state: "hidden" });
    await undo();
    await page.locator(piece("mute")).waitFor();
  });

  test("у фейдера меню заменяет рисунок, а не иконку", async () => {
    await page.locator(piece("volume")).click({ button: "right" });
    await item(/^Заменить рисунок: движок…$/).waitFor();
    assert.equal(await item("Заменить иконку…").count(), 0);
    await page.keyboard.press("Escape");
  });

  test("иконку можно отнести на любую кнопку", async () => {
    await page.locator(piece("mute")).click();
    await page.getByRole("tab", { name: "Вид", exact: true }).click();
    await button("Иконка").click();
    const [mute, solo] = [await picture(piece("mute")), await picture(piece("solo"))];
    await carry(button("Замок"), page.locator(piece("solo")));
    await page.locator("[data-goal=solo][data-over=true]").waitFor();
    // Фейдеру иконка не нужна.
    assert.equal(await page.locator("[data-goal=volume]").count(), 0);
    await page.mouse.up();
    await until(async () => (await picture(piece("solo"))) !== solo, "соло не изменилось");
    assert.equal(await picture(piece("mute")), mute);
    assert.equal(await page.locator("[data-goal]").count(), 0);
    await undo();
    await until(async () => (await picture(piece("solo"))) === solo, "отмена не вернула иконку");
    // Мимо кнопок иконка ничего не меняет.
    await carry(button("Замок"), page.locator("figcaption"));
    await page.mouse.up();
    assert.equal(await picture(piece("solo")), solo);
  });

  test("на странице тулбара меняются все состояния кнопки", async () => {
    await button("Кнопки и фоны окон").click();
    const image = (name) => `[data-image=${name}]`;
    const shown = (name) => picture(`${image(name)} .rf-picture`);
    await page.locator(image("toolbar_grid_on")).click();
    await button("Иконка").click();
    const [on, off, snap] = [
      await shown("toolbar_grid_on"),
      await shown("toolbar_grid_off"),
      await shown("toolbar_snap_on"),
    ];
    await carry(button("Звезда"), page.locator(image("toolbar_grid_off")));
    await page.mouse.up();
    await until(async () => (await shown("toolbar_grid_off")) !== off, "кнопка прежняя");
    assert.notEqual(await shown("toolbar_grid_on"), on);
    assert.equal(await shown("toolbar_snap_on"), snap);
  });
});
