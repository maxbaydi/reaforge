// Простой вид: на виду главное, остальное — под «Дополнительно».
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

describe("простой вид", () => {
  let data;
  let editor;
  let page;
  const inspector = () => page.locator(".inspector");
  const button = (name) => page.getByRole("button", { name, exact: true });
  const field = (name) => inspector().getByLabel(name, { exact: true });
  const piece = (id) => `[data-testid=stage] [data-id="${id}"]`;
  const picture = (selector) =>
    page.locator(selector).first().evaluate((node) => getComputedStyle(node).getPropertyValue("--normal"));
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  const subject = (name) => inspector().getByRole("heading", { name, exact: true, level: 1 }).waitFor();
  /** Всё, что можно настроить, не открывая «Дополнительно». */
  const settings = () => inspector().locator(".field > span, .slider > span").allInnerTexts();
  const tabs = () => inspector().getByRole("tab").allInnerTexts();
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();

  before(async () => {
    data = dataFolder({ advanced: false });
    editor = await openEditor({ data: data.path });
    page = editor.page;
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
    data.remove();
  });

  test("у кнопки на виду иконка, цвета, скругление и размер", async () => {
    await page.locator(piece("mute")).click();
    await subject("Мьют");
    assert.deepEqual(await settings(), [
      "Иконка",
      "Цвет кнопки",
      "Цвет иконок",
      "Скругление",
      "Размер иконки",
      "Менять",
      "Ширина",
      "Высота",
    ]);
  });

  test("у текста — цвет, шрифт и размер", async () => {
    await page.locator(piece("label")).click();
    await subject("Название");
    assert.deepEqual(await settings(), [
      "Цвет текста",
      "Фон",
      "Шрифт",
      "Размер букв",
      "Жирный",
      "Отступ слева",
      "Отступ справа",
      "Ширина",
      "Высота",
    ]);
  });

  test("скругление меняет все кнопки, а по просьбе — одну", async () => {
    await page.locator(piece("mute")).click();
    await subject("Мьют");
    const [mute, solo] = [await picture(piece("mute")), await picture(piece("solo"))];
    await field("Скругление").fill("9");
    await until(async () => (await picture(piece("solo"))) !== solo, "вид общий, а соло прежнее");
    assert.notEqual(await picture(piece("mute")), mute);
    const [all, common] = [await picture(piece("mute")), await picture(piece("solo"))];
    await button("Только здесь").click();
    await field("Скругление").fill("0");
    await until(async () => (await picture(piece("mute"))) !== all, "своё скругление не действует");
    assert.equal(await picture(piece("solo")), common);
    // Обратно к общему виду: своя копия больше не нужна.
    await button("У всех таких").click();
    await until(async () => (await picture(piece("mute"))) === all, "общий вид не вернулся");
  });

  test("размер меняется рядом с цветом", async () => {
    const width = async () => (await page.locator("[data-selected=mute]").boundingBox()).width;
    const before = await width();
    await field("Ширина").fill("40");
    await until(async () => (await width()) > before, "ширина прежняя");
    await undo();
  });

  test("клип меняется там же, где его видно", async () => {
    await button("Клипы и цвета окон").click();
    await subject("Клип");
    assert.deepEqual(await tabs(), ["Цвета", "Тема"]);
    assert.equal(await inspector().getByText("Фон панели").count(), 0);
    assert.deepEqual(await settings(), [
      "Цвет клипа",
      "Цвет выделенного",
      "Волна",
      "Скругление",
      "Просвет",
      "Рамка",
      "Толщина рамки",
    ]);
    const clip = () => picture(".clip.one .rf-image");
    const before = await clip();
    await field("Скругление").fill("8");
    await until(async () => (await clip()) !== before, "форма клипа прежняя");
    const round = await clip();
    await button("Прямоугольный").click();
    await until(async () => (await clip()) !== round, "заготовка не применилась");
    // В просвете видна волна: об этом сказано там, где его задают.
    const warning = inspector().getByText("Волну REAPER рисует до самого края клипа");
    assert.equal(await warning.count(), 0);
    await field("Просвет").fill("3");
    await warning.waitFor();
    await field("Просвет").fill("0");
    await warning.waitFor({ state: "hidden" });
  });

  test("рамка видна сразу, как выбран её цвет", async () => {
    const clip = () => picture(".clip.one .rf-image");
    const before = await clip();
    await field("Рамка").click();
    await inspector().locator(".swatches").getByRole("button", { name: "Акцент", exact: true }).click();
    await until(async () => (await clip()) !== before, "рамки не видно");
    assert.equal(await field("Толщина рамки").inputValue(), "1");
    await field("Рамка").click();
  });

  test("цвет клипа действует на всех дорожках", async () => {
    const color = (place) => page.locator(place).evaluate((node) => getComputedStyle(node).backgroundColor);
    const before = await color(".clip.one");
    await page.locator(".clip.one").click({ position: { x: 6, y: 34 } });
    await field("Цвет клипа").click();
    await inspector().locator(".swatches").getByRole("button", { name: "Соло", exact: true }).click();
    await until(async () => (await color(".clip.one")) !== before, "цвет прежний");
    await field("Цвет клипа").click();
    await button("Дополнительно").click();
    const even = field("Клип на чётном треке").locator("i");
    const own = field("Цвет клипа").locator("i");
    const paint = (locator) => locator.evaluate((node) => getComputedStyle(node).backgroundColor);
    assert.equal(await paint(even), await paint(own));
  });

  test("«Дополнительно» остаётся открытым, пока его не закроют", async () => {
    await button("Треки").first().click();
    await page.locator(piece("mute")).click();
    await subject("Мьют");
    await field("Объём").waitFor();
    await editor.close();
    data.forgetEdits();
    editor = await openEditor({ data: data.path });
    page = editor.page;
    await page.locator(piece("mute")).click();
    await field("Объём").waitFor();
    await button("Дополнительно").click();
    await field("Объём").waitFor({ state: "detached" });
  });

  test("на странице тулбара нет вкладки, которая ей не нужна", async () => {
    await button("Кнопки и фоны окон").click();
    await until(async () => (await tabs()).join() === "Вид,Тема,Показ", "вкладки прежние");
    await button("Треки").first().click();
    await until(async () => (await tabs()).join() === "Вид,Свойства,Тема,Показ", "вкладки не вернулись");
  });

  test("клип находится поиском", async () => {
    await page.getByLabel("Найти элемент", { exact: true }).fill("клип");
    await page.keyboard.press("Enter");
    await subject("Клип");
  });
});
