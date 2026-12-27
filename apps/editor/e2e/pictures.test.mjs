// Рисунок в любом месте панели: добавить, уложить, подкрасить цветом трека.
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { recipe } from "./recipe.mjs";
import { dataFolder, openEditor } from "./window.mjs";

/** Программа записывает несохранённую тему с задержкой, в миллисекундах. */
const SAVED_AFTER = 1200;
const ID = "custom.wood";
const SIZE = { x: 10, y: 40, width: 60, height: 30 };
/** Серый квадрат 10 × 10 с белой левой половиной. */
const DRAWING =
  '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><path fill="#808080" d="M0 0h10v10H0z"/>' +
  '<path fill="#fff" d="M0 0h5v10H0z"/></svg>';
/** Серый жёлоб с белым началом в пятую часть длины. */
const GROOVE = DRAWING.replace("M0 0h5v10H0z", "M0 0h2v10H0z");
const THEME = {
  format: 1,
  name: "Рисунки",
  fonts: [{ face: "Segoe UI", size: 12 }],
  panels: {
    mixer: {
      props: { width: 84, height: 300, "min-width": 40, "min-height": 100 },
      elements: [
        { id: ID, custom: { picture: true }, props: SIZE },
        { id: "mute", props: { x: 10, y: 80, width: 20, height: 20 } },
        { id: "pan", props: { x: 10, y: 110, width: 60, height: 10, knob: -1 } },
      ],
    },
  },
  art: {
    files: { "wood.svg": DRAWING, "groove.svg": GROOVE },
    images: { mcp_custom_wood: { file: { normal: "wood.svg" } }, mcp_panbg: { file: { normal: "groove.svg" } } },
  },
};

describe("рисунок на панели", () => {
  let data;
  let folder;
  let editor;
  let page;
  let act;
  const piece = (id = ID) => page.locator(`[data-testid=stage] [data-panel=Mixer] [data-id="${id}"]`).first();
  /** Цвет точки рисунка: доля ширины и высоты элемента. */
  const color = async (x, y, id = ID) => {
    const shot = (await piece(id).screenshot()).toString("base64");
    return page.evaluate(
      async ([shot, x, y]) => {
        const image = new Image();
        image.src = `data:image/png;base64,${shot}`;
        await image.decode();
        const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d");
        canvas.drawImage(image, 0, 0);
        return [...canvas.getImageData(image.width * x, image.height * y, 1, 1).data].slice(0, 3);
      },
      [shot, x, y],
    );
  };
  const near = (got, wanted, message) =>
    assert.ok(got.every((part, at) => Math.abs(part - wanted[at]) <= 4), `${message}: ${got}, а не ${wanted}`);
  const until = async (wanted, x, y, message) => {
    let got;
    for (let attempt = 0; attempt < 40; attempt += 1) {
      got = await color(x, y);
      if (got.every((part, at) => Math.abs(part - wanted[at]) <= 4)) return;
      await page.waitForTimeout(50);
    }
    assert.fail(`${message}: ${got}, а не ${wanted}`);
  };
  const saved = async () => {
    await page.waitForTimeout(SAVED_AFTER);
    return JSON.parse(readFileSync(join(folder, "Рисунки.reaforge.json"), "utf8"));
  };
  const save = async () => {
    await page.keyboard.press("Control+s");
    return saved();
  };

  before(async () => {
    folder = mkdtempSync(join(tmpdir(), "reaforge-pictures-"));
    const file = join(folder, "Рисунки.reaforge.json");
    writeFileSync(file, JSON.stringify(THEME));
    data = dataFolder();
    editor = await openEditor({ data: data.path, file });
    page = editor.page;
    act = recipe(page);
  });

  after(async () => {
    await editor?.close();
    data?.remove();
    rmSync(folder, { recursive: true, force: true });
  });

  test("рисунок виден на холсте и называется рисунком", async () => {
    await act.look("Микшер", ID);
    near(await color(0.2, 0.5), [255, 255, 255], "левая половина");
    near(await color(0.8, 0.5), [128, 128, 128], "правая половина");
    assert.match(await page.locator(".inspector .subject").first().innerText(), /^Рисунок/);
  });

  test("на виду только нужное рисунку, без настроек надписи", async () => {
    for (const name of ["Свой рисунок", "Как уложить", "Не тянуть края", "Подкрасить"]) {
      assert.equal(await act.inspector.getByLabel(name, { exact: true }).count(), 1, name);
    }
    for (const name of ["Размер букв", "Отступ слева", "Цвет текста"]) {
      assert.equal(await act.field(name).count(), 0, name);
    }
  });

  test("текстура повторяется в своём размере", async () => {
    await act.set("Как уложить", { option: "Повторять" });
    await until([255, 255, 255], 0.71, 0.5, "пятый повтор: белая половина");
    near(await color(0.79, 0.5), [128, 128, 128], "пятый повтор: серая половина");
    const theme = await save();
    assert.equal(theme.art.images.mcp_custom_wood.file.fit, "tile");
    await act.set("Как уложить", { option: "Растянуть" });
    await until([128, 128, 128], 0.71, 0.5, "снова растянут");
  });

  test("подкраска меняет рисунок так же, как REAPER", async () => {
    await act.paint("Подкрасить", "#00b400");
    // Числа сняты с REAPER 7.84.
    await until([39, 254, 39], 0.8, 0.5, "серая половина");
    near(await color(0.2, 0.5), [103, 255, 103], "белая половина");
  });

  test("на рисунке можно писать, и надпись остаётся сверху", async () => {
    await act.tab("Свойства");
    await act.field("Надпись").fill("Вставки");
    await piece().getByText("Вставки").waitFor();
    const order = await piece().evaluate((piece) => {
      const [text, dye] = [piece.querySelector("span"), piece.querySelector(".rf-dye")];
      for (const node of [text, dye]) node.style.pointerEvents = "auto";
      const { x, y, width, height } = text.getBoundingClientRect();
      const stack = document.elementsFromPoint(x + width / 2, y + height / 2);
      for (const node of [text, dye]) node.style.pointerEvents = "";
      return [stack.indexOf(text), stack.indexOf(dye)];
    });
    assert.ok(order[0] >= 0 && order[0] < order[1], `надпись под подкраской: ${order}`);
    await act.tab("Вид");
    await act.field("Размер букв").waitFor();
    await act.tab("Свойства");
    await act.field("Надпись").fill("");
  });

  test("рисунок жёлоба тянется целиком", async () => {
    await act.look("Микшер", "pan");
    await act.inspector.getByRole("button", { name: "Жёлоб", exact: true }).first().click();
    // Концы жёлоба обычно остаются в своём размере: белого слева 2 точки из 60.
    near(await color(0.1, 0.2, "pan"), [128, 128, 128], "тянется одна середина");
    await act.set("Тянуть рисунок целиком", true);
    let got;
    for (let attempt = 0; attempt < 40; attempt += 1) {
      got = await color(0.1, 0.2, "pan");
      if (got[0] > 200) break;
      await page.waitForTimeout(50);
    }
    near(got, [255, 255, 255], "пятая часть рисунка — пятая часть жёлоба");
    const theme = await save();
    assert.equal(theme.art.images.mcp_panbg.file.whole, true);
  });

  test("новый рисунок добавляется одним нажатием, удалённый не оставляет следов", async () => {
    await act.tab("Добавить");
    await act.button("Рисунок").click();
    await piece("custom.picture1").waitFor();
    // Новый рисунок не прозрачный: его видно сразу.
    const [first, other] = [await color(0.5, 0.5, "custom.picture1"), [0, 0, 0]];
    assert.notDeepEqual(first, other);
    await act.tab("Слои");
    await act.layer(ID);
    await page.keyboard.press("Delete");
    await piece().waitFor({ state: "detached" });
    const theme = await save();
    assert.deepEqual(Object.keys(theme.art.images), ["mcp_panbg"]);
    assert.deepEqual(editor.errors, []);
  });
});
