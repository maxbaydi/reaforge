// Серия тем: из одной темы за несколько действий получается вторая — с другой
// палитрой, иконками и видом кнопок.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

/** Каталог иконок вместо настоящего: сеть тестам не нужна. */
const catalogue = () => {
  const collection = { name: "Lucide", author: { name: "Lucide Contributors" }, license: { title: "ISC" } };
  const drawings = (names) => ({
    width: 24,
    height: 24,
    icons: Object.fromEntries(names.map((name, at) => [name, { body: `<path d="M${2 + (at % 9)} 2h12v18H2z"/>` }])),
  });
  const answer = (url) => {
    if (url.pathname === "/collections") return { lucide: collection };
    if (url.pathname === "/search") return { icons: ["lucide:disk"], collections: { lucide: collection } };
    return drawings(url.searchParams.get("icons").split(","));
  };
  const server = createServer((request, response) => {
    response.end(JSON.stringify(answer(new URL(request.url, "http://localhost"))));
  });
  return new Promise((done) => {
    server.listen(0, "127.0.0.1", () => done({ address: `http://127.0.0.1:${server.address().port}`, server }));
  });
};

describe("вторая тема из первой", () => {
  let data;
  let icons;
  let editor;
  let page;
  const button = (name) => page.getByRole("button", { name, exact: true });
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const field = (name) => page.locator(".inspector").getByLabel(name, { exact: true });
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  /** Картинка элемента или кнопки: по ней видно, что рисунок изменился. */
  const picture = (selector) =>
    page.locator(selector).first().evaluate((node) => getComputedStyle(node).getPropertyValue("--normal"));
  const piece = (id) => `[data-testid=stage] [data-id="${id}"]`;
  /** Образцы видов темы, которыми можно нарисовать выбранное. */
  const looks = () => page.locator(".inspector .looks");
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  const open = async () => {
    editor = await openEditor({ data: data.path, icons: icons.address });
    page = editor.page;
  };
  before(async () => {
    data = dataFolder();
    icons = await catalogue();
    await open();
  });
  after(async () => {
    await editor?.close();
    icons?.server.close();
    data.remove();
  });

  test("новая тема начинается с показательной или с открытой", async () => {
    const name = page.getByLabel("Имя темы");
    await button("Новый").click();
    await button("Атриум").click();
    await until(async () => (await name.inputValue()) === "Атриум 2", "показательная тема не открылась");
    await page.locator(piece("mute")).waitFor();
    await button("Новый").click();
    await button("Из шаблона").click();
    await until(async () => (await name.inputValue()) === "Новая тема", "шаблон не открылся");
    await button("Новый").click();
    await button("Из открытой темы").click();
    await until(async () => (await page.getByLabel("Имя темы").inputValue()) === "Новая тема 2", "имя прежнее");
  });

  test("готовая палитра перекрашивает всё", async () => {
    const before = await picture(piece("mute"));
    await tab("Тема");
    await button("Полночь").click();
    await until(async () => (await field("Панель").inputValue()) === "#182033", "палитра прежняя");
    assert.equal(await button("Полночь").getAttribute("aria-pressed"), "true");
    assert.notEqual(await picture(piece("mute")), before);
    await field("Акцент").fill("#ff8800");
    await until(async () => (await button("Полночь").getAttribute("aria-pressed")) === "false", "палитра та же");
    await undo();
    await until(async () => (await field("Акцент").inputValue()) === "#6c8cff", "цвет не вернулся");
  });

  test("набор иконок меняет знаки всей темы", async () => {
    const before = await picture(piece("env"));
    await button("Lucide").click();
    await until(async () => (await button("Lucide").getAttribute("aria-pressed")) === "true", "набор не применился");
    assert.notEqual(await picture(piece("env")), before);
    await page.locator(".inspector").getByText("Lucide Contributors, ISC").waitFor();
  });

  test("заготовка вида меняет все кнопки, отдельный вид — одну", async () => {
    await page.locator(piece("mute")).click();
    await tab("Вид");
    const [mute, solo] = [await picture(piece("mute")), await picture(piece("solo"))];
    await button("Таблетка").click();
    await until(async () => (await picture(piece("solo"))) !== solo, "вид общий, а соло прежнее");
    assert.notEqual(await picture(piece("mute")), mute);

    const common = await picture(piece("solo"));
    const pill = await picture(piece("mute"));
    await button("Только здесь").click();
    await button("Плоская").click();
    await until(async () => (await picture(piece("mute"))) !== pill, "отдельный вид не изменился");
    assert.equal(await picture(piece("solo")), common);
    await field("Скругление").fill("9");
    await until(async () => (await field("Скругление, ползунок").inputValue()) === "9", "ползунок отстал");
  });

  test("вид темы выбирается по образцу", async () => {
    // У мьюта теперь отдельный вид: соло надевает его одним щелчком.
    await page.locator(piece("solo")).click();
    const sample = (name) => looks().getByRole("button", { name, exact: true });
    const pressed = (name) => sample(name).getAttribute("aria-pressed");
    await sample("Кнопка 2").locator("img").waitFor();
    assert.equal(await pressed("Кнопка"), "true");
    const common = await picture(piece("solo"));
    await sample("Кнопка 2").click();
    await until(async () => (await pressed("Кнопка 2")) === "true", "вид не выбран");
    assert.notEqual(await picture(piece("solo")), common);
    assert.equal(await page.locator(".inspector select[aria-label=Вид]").count(), 0, "списка имён больше нет");
    await sample("Кнопка").click();
    await until(async () => (await picture(piece("solo"))) === common, "общий вид не вернулся");
    assert.equal(await pressed("Кнопка"), "true");
    // Вид, сделанный для фейдера трека, надевается на фейдер микшера.
    const panels = page.getByRole("navigation", { name: "Панели" });
    const subject = (name) => page.locator(".inspector h1.subject", { hasText: name }).waitFor();
    await page.locator(piece("volume")).click();
    await subject("Громкость");
    assert.equal(await looks().count(), 0, "вид у фейдеров один: выбирать не из чего");
    await button("Только здесь").click();
    await sample("Фейдер 2").waitFor();
    await panels.getByRole("button", { name: "Микшер", exact: true }).click();
    await page.locator(piece("volume")).click();
    await subject("Громкость");
    assert.equal(await pressed("Фейдер"), "true");
    await sample("Фейдер 2").click();
    await until(async () => (await pressed("Фейдер 2")) === "true", "фейдер не выбран");
    await undo();
    await undo();
    await panels.getByRole("button", { name: "Треки", exact: true }).click();
  });

  test("фон панели получает свою пластину", async () => {
    const frame = () => picture("[data-testid=stage] .rf-frame");
    // Щелчок по пустому месту панели снимает выделение.
    const box = await page.locator(".board").boundingBox();
    await page.mouse.click(box.x + box.width / 2, box.y + box.height * 0.85);
    await page.locator(".inspector").getByRole("heading", { name: "Фон панели", exact: true }).waitFor();
    const before = await frame();
    await button("Обычное").click();
    await button("Только здесь").click();
    await button("Карточка").click();
    await until(async () => (await frame()) !== before, "фон прежний");
    const card = await frame();
    // Остальные состояния остались с прежней пластиной.
    await looks().getByRole("button", { name: "Панель", exact: true }).click();
    await until(async () => (await frame()) === before, "прежняя пластина не вернулась");
    await undo();
    await until(async () => (await frame()) === card, "отмена не вернула пластину");
  });

  test("кнопка тулбара получает иконку из каталога", async () => {
    await button("Кнопки и фоны окон").click();
    const save = "[data-image=toolbar_save] .rf-picture";
    const before = await picture(save);
    await page.locator("[data-image=toolbar_save]").click();
    await button("Иконка").click();
    await field("Найти в каталоге").fill("disk");
    await page.keyboard.press("Enter");
    await button("lucide:disk").click();
    await until(async () => (await picture(save)) !== before, "знак прежний");
    // Знак меняется только у выбранной кнопки.
    await button("Обычная иконка").click();
    await until(async () => (await picture(save)) === before, "знак не вернулся");
    await undo();
  });

  test("цвета окон видны в образце и меняются по одному", async () => {
    await button("Клипы и цвета окон").click();
    const grid = page.locator("[data-key=col_arrangebg]");
    const color = () => grid.evaluate((node) => getComputedStyle(node).backgroundColor);
    assert.equal(await color(), "rgb(15, 20, 32)", "цвет из палитры");
    await grid.click({ position: { x: 4, y: 4 } });
    const row = page.locator(".inspector [data-color=col_arrangebg]");
    await row.getByRole("button", { name: "Пустое место", exact: true }).click();
    await row.getByLabel("Свой цвет", { exact: true }).fill("#102030");
    await until(async () => (await color()) === "rgb(16, 32, 48)", "образец прежний");
    await field("Найти цвет").fill("сетка: такты");
    await page.locator(".inspector [data-color=col_gridlines2]").waitFor();
    // Найденное сменяет прежний список не сразу.
    const found = page.locator(".inspector [data-color]");
    await until(async () => (await found.count()) === 2, "аранжировка и MIDI");
  });

  test("параметры темы добавляются и попадают в показ", async () => {
    await button("Треки").click();
    await tab("Тема");
    await button("Добавить параметр").click();
    await field("Название параметра").last().fill("Крупные имена");
    await button("Добавить шрифт").click();
    await until(async () => (await field("Шрифт").count()) === 4, "шрифт не добавился");
  });

  test("своя палитра остаётся в библиотеке, правки — в копии", async () => {
    await field("Имя палитры").fill("Моя ночь");
    await button("Сохранить палитру").click();
    await button("Моя ночь").waitFor();
    await page.waitForTimeout(1200);
    const saved = JSON.parse(readFileSync(join(data.path, "recovery", "new.reaforge.json"), "utf8"));
    assert.equal(saved.palette.panel, "#182033");
    assert.equal(saved.colors.col_arrangebg, "#102030");
    assert.equal(saved.art.credits.lucide.license, "ISC");
    assert.equal(saved.art.images.toolbar_save.glyph, "file:lucide/disk.svg");
    assert.ok(Object.keys(saved.art.signs).length > 50);
    assert.equal(saved.parameters.at(-1).title, "Крупные имена");
    assert.deepEqual(editor.errors, []);
    await editor.close();
    await open();
    await button("Удалить правки").click();
    await tab("Тема");
    await button("Моя ночь").click();
    await until(async () => (await field("Панель").inputValue()) === "#182033", "палитра прежняя");
    await page.getByRole("button", { name: "Удалить «Моя ночь»" }).click();
    await button("Моя ночь").waitFor({ state: "detached" });
    // Набор иконок скачан раньше: теперь сеть ему не нужна.
    icons.server.close();
    icons.server.closeAllConnections();
    await button("Lucide").click();
    await until(async () => (await button("Lucide").getAttribute("aria-pressed")) === "true", "набора нет");
    assert.deepEqual(editor.errors, []);
  });
});
