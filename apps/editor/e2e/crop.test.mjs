// «Взять с эталона»: участок снимка программы-образца становится рисунком элемента.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { openEditor } from "./window.mjs";

const SIZE = [800, 500];
/** Цвет снимка и прямоугольник другого цвета на нём: место и размер в точках снимка. */
const GROUND = [32, 64, 96];
const PATCH = { color: [224, 160, 32], x: 200, y: 100, width: 120, height: 60 };
/** Второй прямоугольник — для другого состояния того же элемента. */
const OTHER = { color: [40, 200, 90], x: 420, y: 100, width: 120, height: 60 };

describe("рисунок с эталона", () => {
  let editor;
  let page;
  const item = (name) => page.getByRole("menuitem", { name });
  const pane = () => page.getByRole("region", { name: "Эталон" });
  const picture = () => pane().getByRole("img", { name: "Эталон" });
  const hint = () => pane().getByRole("status");
  const stage = () => page.locator("[data-testid=stage]");
  const piece = (id) => `[data-testid=stage] [data-id="${id}"]`;
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  /** Рисунок элемента: адрес обычного кадра. */
  const drawing = (selector) =>
    page.locator(selector).first().evaluate((node) => getComputedStyle(node).getPropertyValue("--normal"));
  /** Цвет середины обычного кадра. */
  const middle = (selector) =>
    page.locator(selector).first().evaluate(async (node) => {
      const address = getComputedStyle(node).getPropertyValue("--normal").trim();
      const image = new Image();
      image.src = address.slice(address.indexOf("(") + 1, address.lastIndexOf(")")).replaceAll('"', "");
      await image.decode();
      const canvas = new OffscreenCanvas(image.naturalWidth, image.naturalHeight);
      const pen = canvas.getContext("2d");
      pen.drawImage(image, 0, 0);
      // Кадров три в ряд: середина первого.
      const frame = Math.floor(image.naturalWidth / 3);
      return [...pen.getImageData(Math.floor(frame / 2), Math.floor(image.naturalHeight / 2), 1, 1).data.slice(0, 3)];
    });
  const near = (color, wanted) => color.every((part, at) => Math.abs(part - wanted[at]) <= 6);
  /** Вставка снимка с двумя прямоугольниками, как по Ctrl+V. */
  const paste = () =>
    page.evaluate(
      async ([size, ground, patches]) => {
        const rgb = (color) => `rgb(${color.join(",")})`;
        const canvas = new OffscreenCanvas(...size);
        const pen = canvas.getContext("2d");
        pen.fillStyle = rgb(ground);
        pen.fillRect(0, 0, ...size);
        for (const patch of patches) {
          pen.fillStyle = rgb(patch.color);
          pen.fillRect(patch.x, patch.y, patch.width, patch.height);
        }
        const data = new DataTransfer();
        data.items.add(new File([await canvas.convertToBlob()], "shot.png", { type: "image/png" }));
        document.body.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true }));
      },
      [SIZE, GROUND, [PATCH, OTHER]],
    );
  /** Обводит на эталоне середину прямоугольника, отступив от его краёв. */
  const outline = async (patch, inset = 12) => {
    const box = await picture().boundingBox();
    const scale = box.width / SIZE[0];
    const at = (x, y) => [box.x + x * scale, box.y + y * scale];
    await page.mouse.move(...at(patch.x + inset, patch.y + inset));
    await page.mouse.down();
    await page.mouse.move(...at(patch.x + patch.width - inset, patch.y + patch.height - inset), { steps: 4 });
    await page.mouse.up();
  };
  const ask = async (id) => {
    await page.locator(piece(id)).click({ button: "right" });
    await item("Взять с эталона…").click();
    await hint().waitFor();
  };

  before(async () => {
    editor = await openEditor();
    page = editor.page;
    await page.getByRole("navigation", { name: "Панели" }).getByRole("button", { name: "Треки", exact: true }).click();
  });
  after(async () => {
    assert.deepEqual(editor.errors, []);
    await editor.close();
  });

  test("пока эталона нет, пункта в меню нет", async () => {
    await page.locator(piece("mute")).click({ button: "right" });
    await item("Удалить с панели").waitFor();
    assert.equal(await item("Взять с эталона…").count(), 0);
    await page.keyboard.press("Escape");
    await page.getByRole("menu").waitFor({ state: "hidden" });
  });

  test("обведённый участок эталона становится рисунком кнопки", async () => {
    await paste();
    await page.getByRole("alertdialog", { name: "Цвета со снимка" }).getByRole("button", { name: "Оставить эталоном" }).click();
    await picture().waitFor();
    const before = await drawing(piece("mute"));
    await ask("mute");
    assert.match(await hint().textContent(), /Мьют/);
    await outline(PATCH);
    await until(async () => (await drawing(piece("mute"))) !== before, "кнопка прежняя");
    assert.ok(near(await middle(piece("mute")), PATCH.color), `цвет кнопки: ${await middle(piece("mute"))}`);
  });

  test("у кнопки с состояниями обводят каждое, «Готово» заканчивает", async () => {
    // Первое состояние взято, окно ждёт следующего.
    const parts = pane().locator(".parts").getByRole("button");
    assert.equal(await parts.count(), 2);
    assert.equal(await parts.nth(0).getAttribute("aria-pressed"), "true");
    await parts.nth(1).click();
    await outline(OTHER);
    // Включённое состояние видно на вкладке «Вид»: у кнопки два своих рисунка.
    await pane().getByRole("button", { name: "Готово", exact: true }).click();
    await hint().waitFor({ state: "hidden" });
    await page.locator(piece("mute")).click({ button: "right" });
    await item("Вернуть обычную иконку").waitFor();
    await page.keyboard.press("Escape");
    // Каждое состояние — свой шаг отмены.
    await undo();
    assert.ok(near(await middle(piece("mute")), PATCH.color), "первая вырезка пропала");
    await undo();
    assert.ok(!near(await middle(piece("mute")), PATCH.color), "отмена не вернула кнопку");
  });

  test("щелчок без движения ничего не берёт, Esc отменяет", async () => {
    const before = await drawing(piece("solo"));
    await ask("solo");
    const box = await picture().boundingBox();
    await page.mouse.click(box.x + 40, box.y + 40);
    await page.waitForTimeout(200);
    assert.equal(await drawing(piece("solo")), before);
    await hint().waitFor();
    await page.keyboard.press("Escape");
    await hint().waitFor({ state: "hidden" });
    assert.equal(await drawing(piece("solo")), before);
    // Без «Взять с эталона» мышь на эталоне ничего не обводит.
    await outline(PATCH);
    assert.equal(await drawing(piece("solo")), before);
  });

  test("у фейдера обводят жёлоб и движок по отдельности", async () => {
    const thumb = `${piece("volume")} .rf-thumb`;
    const before = await drawing(thumb);
    await ask("volume");
    const parts = pane().locator(".parts").getByRole("button");
    await parts.filter({ hasText: /движок/i }).click();
    await outline(PATCH);
    await until(async () => (await drawing(thumb)) !== before, "движок прежний");
    await pane().getByRole("button", { name: "Готово", exact: true }).click();
    await undo();
    await until(async () => (await drawing(thumb)) === before, "отмена не вернула движок");
  });

  test("эталон, наложенный на холст, возвращается в свою панель", async () => {
    await pane().getByRole("button", { name: "Наложить на холст", exact: true }).click();
    await stage().getByRole("img", { name: "Эталон поверх холста" }).waitFor();
    await ask("solo");
    await picture().waitFor();
    assert.equal(await stage().getByRole("img", { name: "Эталон поверх холста" }).count(), 0);
    await page.keyboard.press("Escape");
    await hint().waitFor({ state: "hidden" });
  });
});
