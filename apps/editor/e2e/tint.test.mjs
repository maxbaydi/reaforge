// Панели в цвет трека: доля цвета в меню фона, треки и микшер — один и тот же трек.
import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";

import { dataFolder, openEditor } from "./window.mjs";

describe("панель в цвет трека", () => {
  let data;
  let editor;
  let page;
  const panels = (panel) => page.locator(`[data-testid=stage] [data-panel=${panel}]`);
  const menu = () => page.getByRole("menu");
  const quick = (name) => menu().getByLabel(name, { exact: true });
  const button = (name) => page.locator(".inspector").getByRole("button", { name, exact: true });
  const undo = () => page.getByRole("banner").getByRole("button", { name: "Отменить", exact: true }).click();
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      if (await check()) return;
      await page.waitForTimeout(40);
    }
    assert.fail(message);
  };
  /** Цвет подложки трека: красный, зелёный, синий, непрозрачность. */
  const plate = async (panel, track) => {
    const found = panels(panel).nth(track).locator('[data-id="custom.tint"]');
    if ((await found.count()) === 0) return null;
    return found.evaluate((node) => {
      const [red, green, blue, alpha = 1] = getComputedStyle(node).backgroundColor.match(/[\d.]+/g).map(Number);
      return [red, green, blue, alpha];
    });
  };
  const alpha = async (panel, track) => (await plate(panel, track))?.[3] ?? 0;
  const near = (panel, track, expected) =>
    until(
      async () => Math.abs((await alpha(panel, track)) - expected) < 0.01,
      `${panel} ${track}: непрозрачность не ${expected}`,
    );
  /** Правая кнопка по пустому месту панели. */
  const ground = async (panel, track) => {
    const board = panels(panel).nth(track);
    await board.scrollIntoViewIfNeeded();
    const place = await board.evaluate((board) => {
        const box = board.getBoundingClientRect();
        const pieces = [...board.querySelectorAll("[data-id]")].filter((node) => {
          const own = node.getBoundingClientRect();
          return own.width * own.height < box.width * box.height * 0.8;
        });
        for (let y = box.bottom - 3; y > box.top; y -= 2) {
          for (let x = box.left + 8; x < box.right - 8; x += 3) {
            const hits = (node) => {
              const own = node.getBoundingClientRect();
              return x >= own.left - 1 && x <= own.right + 1 && y >= own.top - 1 && y <= own.bottom + 1;
            };
            if (!pieces.some(hits)) return [x, y];
          }
        }
        return null;
      });
    assert.ok(place, `на панели ${panel} нет свободного места`);
    await page.mouse.click(...place, { button: "right" });
    await menu().getByRole("heading", { name: "Фон панели", exact: true }).waitFor();
  };
  const close = async () => {
    await page.keyboard.press("Escape");
    await menu().waitFor({ state: "hidden" });
  };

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

  test("доля цвета трека задаётся в меню фона", async () => {
    // На холсте цвет есть у второго трека.
    await near("Track", 1, 0.19);
    await ground("Track", 1);
    // Ползунок, число и единица стоят в одной строке.
    const rows = await menu()
      .locator(".slider")
      .evaluateAll((all) => all.map((row) => row.getBoundingClientRect().height));
    assert.ok(rows.every((height) => height < 36), `строки разъехались: ${rows}`);
    assert.equal(await quick("Цвет трека").inputValue(), "19");
    await quick("Цвет трека").fill("60");
    await near("Track", 1, 0.6);
    await close();
    await undo();
    await near("Track", 1, 0.19);
  });

  test("у полосы микшера окраска появляется так же", async () => {
    assert.equal(await alpha("Mixer", 1), 0);
    await ground("Mixer", 1);
    await quick("Цвет трека").fill("40");
    await near("Mixer", 1, 0.4);
    // Подложка лежит под всеми элементами и ничего не закрывает.
    const order = await panels("Mixer")
      .nth(1)
      .locator("[data-id]")
      .evaluateAll((nodes) => nodes.map((node) => node.dataset.id));
    assert.equal(order[0], "custom.tint");
    await close();
  });

  test("выделенный трек красится отдельно", async () => {
    await panels("Mixer").nth(2).click({ position: { x: 5, y: 5 } });
    await page.getByRole("tab", { name: "Показ", exact: true }).click();
    // Цвет сам появился у всех треков: иначе правки не было бы видно.
    assert.equal(await button("Свой цвет").getAttribute("aria-pressed"), "true");
    // Третий трек выделен. Цвет трека у треков и микшера общий.
    await near("Mixer", 2, 0.4);
    assert.ok((await alpha("Track", 2)) > 0.1, "трек остался без цвета");
    await ground("Mixer", 2);
    await quick("У выделенного").fill("75");
    await near("Mixer", 2, 0.75);
    await near("Mixer", 1, 0.4);
    await close();
  });

  test("у каждого трека свой цвет", async () => {
    const colors = await Promise.all([0, 1, 2].map(async (track) => (await plate("Mixer", track)).slice(0, 3)));
    assert.equal(new Set(colors.map(String)).size, 3, `цвета совпали: ${colors.join(" и ")}`);
    const tracks = await Promise.all([0, 1, 2].map(async (track) => (await plate("Track", track)).slice(0, 3)));
    assert.deepEqual(tracks, colors);
    // Новый цвет получает открытый трек, остальные при своих.
    await page.locator(".inspector").getByLabel("Цвет трека", { exact: true }).fill("#e543fb");
    await until(async () => String((await plate("Mixer", 2)).slice(0, 3)) === "229,67,251", "цвет прежний");
    assert.deepEqual((await plate("Track", 2)).slice(0, 3), [229, 67, 251]);
    assert.deepEqual((await plate("Track", 1)).slice(0, 3), colors[1]);
  });

  test("та же настройка есть во вкладке «Вид»", async () => {
    await panels("Track").nth(1).locator('[data-id="mute"]').click();
    await ground("Track", 1);
    await close();
    await page.getByRole("tab", { name: "Вид", exact: true }).click();
    await page.locator(".inspector").getByLabel("Цвет трека", { exact: true }).fill("30");
    await near("Track", 1, 0.3);
    // У мастера своего цвета нет, и настройки тоже.
    await panels("MasterTrack").click({ position: { x: 3, y: 3 }, button: "right" });
    await menu().waitFor();
    assert.equal(await quick("Цвет трека").count(), 0);
    await close();
  });
});
