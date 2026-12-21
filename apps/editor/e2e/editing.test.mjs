// Сценарии правки: собрать панель треков с нуля мышью, поправить её правилами
// и макетом, сохранить, вернуть после сбоя.
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

/** Действия пользователя в открытом окне. */
const actions = (page) => {
  const piece = (id) => page.locator(`[data-testid=stage] [data-id="${id}"]`);
  const button = (name) => page.getByRole("button", { name, exact: true });
  const tab = (name) => page.getByRole("tab", { name }).click();
  const field = (name) => page.locator(".inspector").getByLabel(name, { exact: true });
  const selected = () =>
    page.locator("[data-selected]").evaluateAll((marks) => marks.map((mark) => mark.dataset.selected).sort());

  /** Место на панели в пикселях темы. */
  const place = (id) =>
    piece(id).evaluate(({ style }) =>
      ["left", "top", "width", "height"].map((side) => Math.round(parseFloat(style[side]))),
    );
  /** Точка окна по месту на панели, в пикселях темы. */
  const point = async (x, y) => {
    const [box, width] = await page
      .locator(".board")
      .evaluate((board) => [board.getBoundingClientRect(), parseFloat(board.querySelector(".rf-panel").style.width)]);
    const zoom = box.width / width;
    return [box.x + x * zoom, box.y + y * zoom];
  };
  const middle = async (locator) => {
    const box = await locator.boundingBox();
    return [box.x + box.width / 2, box.y + box.height / 2];
  };

  /** Нажимает, ведёт и отпускает мышь. */
  const drag = async (from, to, key) => {
    await page.mouse.move(...from);
    await page.mouse.down();
    for (let step = 0; !(await page.locator(".shield").isVisible()); step += 1) {
      assert.ok(step < 100, "перетаскивание не началось");
      await page.mouse.move(from[0] + 4 + (step % 2), from[1]);
    }
    if (key) await page.keyboard.down(key);
    await page.mouse.move(...to, { steps: 6 });
    await page.mouse.up();
    if (key) await page.keyboard.up(key);
    await page.locator(".shield").waitFor({ state: "detached" });
  };
  const add = async (name, x, y) => {
    await tab("Добавить");
    const addition = page.locator(".addition").getByText(name, { exact: true });
    await addition.scrollIntoViewIfNeeded();
    await drag(await middle(addition), await point(x, y));
  };
  const until = (check, message) =>
    (async () => {
      for (let attempt = 0; attempt < 50; attempt += 1) {
        if (await check()) return;
        await page.waitForTimeout(40);
      }
      assert.fail(message);
    })();
  return { piece, button, tab, field, selected, place, point, middle, drag, add, until };
};

const EMPTY = {
  format: 1,
  name: "С нуля",
  fonts: [{ face: "Segoe UI", size: 13 }],
  panels: { track: { props: { width: 320, height: 72 } } },
};

describe("панель с нуля", () => {
  let folder;
  let file;
  const saved = () => JSON.parse(readFileSync(file, "utf8")).panels.track;
  let editor;
  let page;
  let user;
  before(async () => {
    folder = mkdtempSync(join(tmpdir(), "reaforge-project-"));
    file = join(folder, "С нуля.reaforge.json");
    writeFileSync(file, JSON.stringify(EMPTY));
    editor = await openEditor({ file });
    page = editor.page;
    user = actions(page);
  });
  after(async () => {
    await editor?.close();
    rmSync(folder, { recursive: true });
  });

  test("элементы переносятся из списка туда, где их отпустили", async () => {
    await user.add("Подложка", 160, 36);
    assert.deepEqual(await user.place("custom.fill1"), [0, 0, 320, 72]);
    await user.add("Название", 110, 20);
    await user.add("Мьют", 200, 20);
    await user.add("Соло", 230, 20);
    await user.add("Громкость", 110, 50);
    await user.add("Индикатор", 306, 36);
    assert.deepEqual(await user.place("label"), [60, 10, 100, 20]);
    assert.deepEqual(await user.place("mute"), [190, 10, 20, 20]);
    assert.deepEqual(await user.selected(), ["meter"]);
    await user.tab("Добавить");
    assert.equal(await page.locator(".addition").getByText("Мьют", { exact: true }).count(), 0);
  });

  test("элемент двигается и прилипает к соседу", async () => {
    const [x, y] = await user.middle(user.piece("volume"));
    // До левого края названия остаётся два пикселя: дотянет прилипание.
    const [left] = await user.place("volume");
    await user.drag([x, y], [x + (60 - left + 2) * 2, y + 6]);
    assert.equal((await user.place("volume"))[0], 60);
    assert.deepEqual(await user.selected(), ["volume"]);
  });

  test("маркеры меняют размер", async () => {
    await user.piece("volume").click();
    const handle = await user.middle(page.locator('[data-grip="End-Middle"]'));
    await user.drag(handle, [handle[0] + 60, handle[1]], "Alt");
    assert.equal((await user.place("volume"))[2], 130);
  });

  test("рамка выделяет, кнопка собирает в ряд", async () => {
    await user.drag(await user.point(180, 34), await user.point(255, 8));
    assert.deepEqual(await user.selected(), ["mute", "solo"]);
    await user.button("Собрать в ряд").click();
    await user.until(async () => (await user.selected())[0] === "row1", "группы нет");
    await user.field("Промежуток").fill("2");
    await user.until(async () => (await user.place("solo"))[0] === 212, "промежуток не изменился");
    // Щелчок выбирает элемент внутри группы, перетаскивание меняет порядок.
    await user.piece("mute").click();
    const [x, y] = await user.middle(user.piece("mute"));
    await user.drag([x, y], [x + 50, y]);
    assert.deepEqual([(await user.place("solo"))[0], (await user.place("mute"))[0]], [190, 212]);
    // Новый элемент, брошенный на группу, встаёт в неё.
    await user.add("Эффекты", 228, 20);
    assert.deepEqual((await user.place("fx")).slice(0, 2), [234, 10]);
  });

  test("привязка держит элемент у края", async () => {
    await user.piece("meter").click();
    await user.tab("Свойства");
    await user.field("По ширине").selectOption({ label: "Прижат справа" });
    await user.field("По высоте").selectOption({ label: "Растягивается" });
    const [left, , , height] = await user.place("meter");
    const edge = await user.middle(page.locator(".edge.vertical"));
    await user.drag(edge, [edge[0] + 80, edge[1]]);
    assert.equal((await user.place("meter"))[0], left + 40);
    const bottom = await user.middle(page.locator(".edge.horizontal"));
    await user.drag(bottom, [bottom[0], bottom[1] + 40]);
    assert.equal((await user.place("meter"))[3], height + 20);
    assert.equal((await user.place("custom.fill1"))[2], 360, "подложка растянулась");
  });

  test("правило прячет элемент на низкой панели", async () => {
    await user.piece("volume").click();
    await user.button("Добавить правило").click();
    await user.field("Число").fill("40");
    const visible = user.field("Показывать");
    await visible.uncheck();
    await user.piece("volume").waitFor();
    await user.tab("Показ");
    await user.field("Высота").fill("36");
    await user.piece("volume").waitFor({ state: "detached" });
    await user.field("Высота").fill("72");
    await user.piece("volume").waitFor();
  });

  test("правка в макете не меняет основной вид", async () => {
    await user.field("Имя макета").fill("Узкий");
    await user.button("Добавить макет").click();
    await user.button("Узкий").waitFor();
    const [x, y] = await user.middle(user.piece("label"));
    const [before] = await user.place("label");
    await user.drag([x, y], [x - 40, y], "Alt");
    assert.equal((await user.place("label"))[0], before - 20);
    await user.button("Основной").click();
    await user.until(async () => (await user.place("label"))[0] === before, "основной вид изменился");
  });

  test("отмена и повтор", async () => {
    await user.piece("label").click();
    const [x, y] = await user.place("label");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Shift+ArrowRight");
    await user.until(async () => (await user.place("label")).join().startsWith([x + 10, y + 1].join()), "не сдвинулся");
    await page.keyboard.press("Control+z");
    await page.keyboard.press("Control+z");
    await user.until(async () => (await user.place("label"))[0] === x, "не отменилось");
    assert.equal((await user.place("label"))[1], y);
    await page.keyboard.press("Control+y");
    await user.until(async () => (await user.place("label"))[1] === y + 1, "не повторилось");
    await page.keyboard.press("Control+z");
    await page.keyboard.press("Delete");
    await user.piece("label").waitFor({ state: "detached" });
    await user.button("Отменить").click();
    await user.piece("label").waitFor();
  });

  test("проект сохраняется в тот же файл", async () => {
    const save = page.locator("[data-modified]");
    assert.equal(await save.getAttribute("data-modified"), "true");
    await page.keyboard.press("Control+s");
    await user.until(async () => (await save.getAttribute("data-modified")) === "false", "не сохранилось");
    const track = saved();
    assert.deepEqual(track.layouts, ["Узкий"]);
    assert.deepEqual(track.groups[0].items, ["solo", "mute", "fx"]);
    assert.equal(track.elements.at(-1).id, "custom.fill1", "подложка ниже всех");
    const volume = track.elements.find(({ id }) => id === "volume");
    assert.deepEqual(volume.rules, [{ when: [{ height: ["<=", 40] }], set: { visible: false } }]);
    assert.deepEqual(editor.errors, []);
  });
});

/** Сколько миллисекунд проходит от движения мыши до изменения на экране. */
const measure = (page, start) =>
  page.evaluate(async ([x, y]) => {
    const shield = document.querySelector(".shield");
    const target = document.querySelector(".board");
    const times = [];
    for (let step = 0; step < 90; step += 1) {
      await new Promise(requestAnimationFrame);
      const begun = performance.now();
      const changed = new Promise((done) => {
        const observer = new MutationObserver(() => {
          observer.disconnect();
          done(performance.now() - begun);
        });
        observer.observe(target, { attributes: true, childList: true, subtree: true });
      });
      // Каждый шаг — другой пиксель темы, без прилипания и групп.
      const place = { clientX: x - 200 + step * 2, clientY: y + 20 + (step % 9) * 2 };
      const keys = { altKey: true, ctrlKey: true };
      shield.dispatchEvent(new PointerEvent("pointermove", { ...place, ...keys, buttons: 1, bubbles: true }));
      times.push(await Promise.race([changed, new Promise((done) => setTimeout(done, 500, 500))]));
    }
    return times.sort((a, b) => a - b);
  }, start);

describe("готовая тема", () => {
  let data;
  let editor;
  let page;
  let user;
  const open = async () => {
    editor = await openEditor({ data: data.path });
    page = editor.page;
    user = actions(page);
  };
  before(async () => {
    data = dataFolder();
    await open();
  });
  after(async () => {
    await editor?.close();
    data.remove();
  });

  test("окно успевает за мышью", async () => {
    for (const grip of [user.piece("mute"), page.locator(".edge.vertical")]) {
      const start = await user.middle(grip);
      await page.mouse.move(...start);
      await page.mouse.down();
      await page.locator(".shield").waitFor();
      const times = await measure(page, start);
      await page.keyboard.press("Escape");
      await page.mouse.up();
      const [half, most] = [times[45], times[85]].map((time) => time.toFixed(1));
      console.log(`кадр: обычно ${half} мс, 95 % — до ${most} мс`);
      assert.ok(times[85] <= 16, `кадр дольше 16 мс: ${most}`);
    }
  });

  test("Esc отменяет перетаскивание, потом выделяет группу", async () => {
    const before = await user.place("mute");
    await page.mouse.move(...(await user.middle(user.piece("mute"))));
    await page.mouse.down();
    await page.locator(".shield").waitFor();
    await page.mouse.move(400, 500, { steps: 4 });
    await page.keyboard.press("Escape");
    await page.mouse.up();
    await user.until(async () => (await user.place("mute")).join() === before.join(), "не вернулся на место");
    assert.deepEqual(await user.selected(), ["mute"]);
    await page.keyboard.press("Escape");
    await user.until(async () => (await user.selected())[0] !== "mute", "выделена не группа");
    assert.equal((await user.selected()).length, 1);
  });

  test("несохранённые правки переживают сбой", async () => {
    await page.getByLabel("Имя темы").fill("Ночной эфир");
    await page.waitForTimeout(1300);
    await editor.close();
    await open();
    await user.button("Вернуть").click();
    await user.until(async () => (await page.getByLabel("Имя темы").inputValue()) === "Ночной эфир", "правок нет");
  });

  test("новый проект спрашивает о несохранённом", async () => {
    await user.button("Новый").click();
    await user.button("Отмена").click();
    assert.equal(await page.getByLabel("Имя темы").inputValue(), "Ночной эфир");
    await user.button("Новый").click();
    await user.button("Не сохранять").click();
    await user.button("Из шаблона").click();
    await user.until(async () => (await page.getByLabel("Имя темы").inputValue()) === "Новая тема", "проект прежний");
  });

  test("язык меняется сразу и запоминается", async () => {
    await user.button("EN").click();
    await user.button("Mixer").click();
    await page.locator("[data-layer=mute]").getByText("Mute").waitFor();
    await editor.close();
    await open();
    await user.button("Apply in REAPER").waitFor();
    assert.deepEqual(editor.errors, []);
  });
});
