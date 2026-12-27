// Сценарий: открыть редактор, посмотреть панели при разных размерах и
// состояниях. Кнопка «Применить» здесь не нажимается: она сменила бы тему в
// REAPER, который открыт у разработчика.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, beforeEach, describe, test } from "node:test";

import { openEditor } from "./window.mjs";

describe("предпросмотр", () => {
  let editor;
  let page;
  before(async () => {
    editor = await openEditor();
    page = editor.page;
    await page.getByRole("tab", { name: "Показ" }).click();
    await button("×1").click();
  });
  after(() => editor?.close());

  const piece = (id) => page.locator(`[data-testid=stage] [data-id="${id}"]`);
  const button = (name) => page.getByRole("button", { name, exact: true });
  const setSize = (name, value) => page.getByRole("spinbutton", { name }).fill(String(value));
  /** Место элемента на панели в пикселях темы. */
  const place = (id) =>
    piece(id).evaluate(({ style }) => ["left", "top", "width", "height"].map((side) => parseFloat(style[side])));
  /** Размер самой панели. */
  const size = () =>
    page.locator(".rf-panel").evaluate(({ style }) => [style.width, style.height].map(parseFloat));
  const grown = (width) =>
    page.waitForFunction((width) => document.querySelector(".rf-panel").style.width === `${width}px`, width);

  /** Средний цвет элемента на экране: красный, зелёный, синий. */
  const color = async (id) => {
    const png = await piece(id).screenshot();
    return page.evaluate(async (base64) => {
      const image = new Image();
      image.src = `data:image/png;base64,${base64}`;
      await image.decode();
      const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d");
      canvas.drawImage(image, 0, 0);
      const { data } = canvas.getImageData(0, 0, image.width, image.height);
      const sum = (channel) => data.filter((_, index) => index % 4 === channel).reduce((a, b) => a + b, 0);
      return [0, 1, 2].map((channel) => sum(channel) / (data.length / 4));
    }, png.toString("base64"));
  };

  beforeEach(() => button("Треки").click());

  test("показывает панель трека из шаблона", async () => {
    assert.deepEqual(await size(), [320, 72]);
    for (const id of ["label", "mute", "solo", "volume", "pan", "meter"]) {
      assert.ok(await piece(id).isVisible(), `не видно ${id}`);
    }
  });

  test("элементы скрываются, когда панель становится ниже", async () => {
    await setSize("Высота", 40);
    await piece("volume").waitFor({ state: "detached" });
    assert.ok(await piece("mute").isVisible());
    await setSize("Высота", 72);
    await piece("volume").waitFor();
  });

  test("название растягивается вместе с панелью, индикатор прижат к краю", async () => {
    const [, , narrow] = await place("label");
    await setSize("Ширина", 420);
    await grown(420);
    assert.equal((await place("label"))[2], narrow + 100);
    assert.equal((await place("meter"))[0], 402);
    await setSize("Ширина", 320);
  });

  test("запись открывает строку входа", async () => {
    await setSize("Высота", 96);
    assert.equal(await piece("recinput").count(), 0);
    await button("Запись включена").click();
    await piece("recinput").waitFor();
    await button("Запись включена").click();
    await piece("recinput").waitFor({ state: "detached" });
    await setSize("Высота", 72);
  });

  test("макет и масштаб меняют полосу микшера", async () => {
    await button("Микшер").click();
    await piece("extmixer.position").waitFor();
    assert.equal((await size())[0], 84);
    await button("Узкий").click();
    await grown(56);
    await button("150 %").click();
    await grown(84);
    await button("100 %").click();
    await button("Основной").click();
  });

  test("кнопки показаны картинками темы и отвечают на указатель", async () => {
    const mute = piece("mute");
    assert.equal(await mute.getAttribute("data-image"), "track_mute_off");
    const source = () => mute.evaluate((element) => getComputedStyle(element).borderImageSource);
    await page.mouse.move(0, 0);
    const usual = await source();
    assert.match(usual, /^url\("data:image\/png/);
    const [red, green, blue] = await color("mute");
    assert.ok(Math.max(red, green, blue) > 60 && blue - red < 30, `серая кнопка: ${[red, green, blue]}`);
    await mute.hover();
    assert.notEqual(await source(), usual);
    await page.mouse.move(0, 0);
  });

  test("кнопки можно посмотреть включёнными", async () => {
    await button("Кнопки включены").click();
    await page.locator('[data-id="mute"][data-image="track_mute_on"]').waitFor();
    const [red, , blue] = await color("mute");
    assert.ok(blue - red > 60, `включённая кнопка светится: ${[red, blue]}`);
    await button("Кнопки включены").click();
    await page.locator('[data-id="mute"][data-image="track_mute_off"]').waitFor();
  });

  test("состояние трека меняет и картинки", async () => {
    await button("Микшер").click();
    await button("Запись включена").click();
    await page.locator('[data-id="recarm"][data-image="mcp_recarm_on"]').waitFor();
    await button("Запись включена").click();
    await page.locator('[data-id="recarm"][data-image="mcp_recarm_off"]').waitFor();
  });

  test("картинки перерисованы под масштаб экрана", async () => {
    const width = () =>
      piece("volume")
        .locator(".rf-thumb")
        .evaluate(({ style }) => parseFloat(style.width));
    const small = await width();
    await button("200 %").click();
    await grown(640);
    assert.ok((await width()) > small * 1.6);
    await button("100 %").click();
  });

  test("выбранная кнопка не меняет цвет под курсором", async () => {
    const background = () =>
      button("×2").evaluate((element) => getComputedStyle(element).backgroundColor);
    await button("×2").click();
    const hovered = await background();
    await page.mouse.move(0, 0);
    assert.equal(hovered, await background());
    await button("×1").click();
  });

  test("у каждой панели есть что показать", async () => {
    for (const [name, id] of [
      ["Мастер в треках", "mono"],
      ["Мастер в микшере", "menubutton"],
      ["Огибающие", "fader"],
      ["Транспорт", "play"],
    ]) {
      await button(name).click();
      await piece(id).waitFor();
    }
    assert.deepEqual(editor.errors, []);
  });
});

/** Открывает редактор с этим проектом и возвращает сообщение об ошибке. */
const failure = async (project) => {
  const folder = mkdtempSync(join(tmpdir(), "reaforge-project-"));
  const file = join(folder, "Плохой.reaforge.json");
  writeFileSync(file, JSON.stringify(project));
  const editor = await openEditor({ file });
  try {
    const alert = await editor.page.getByRole("alert").innerText();
    const apply = editor.page.getByRole("button", { name: "Применить в REAPER" });
    assert.ok(await apply.isDisabled(), "сломанную тему применять нельзя");
    const share = editor.page.getByRole("button", { name: "Экспорт…" });
    assert.ok(await share.isDisabled(), "сломанную тему не выгрузить");
    return alert;
  } finally {
    await editor.close();
    rmSync(folder, { recursive: true });
  }
};

test("повреждённый проект объясняет, что с ним не так", async () => {
  const project = { format: 1, panels: { track: { elements: [{ id: "mutee" }] } } };
  assert.match(await failure(project), /mutee/);
});

test("нечитаемый рисунок назван по имени", async () => {
  const project = {
    format: 1,
    art: {
      images: { track_mute_off: { file: { normal: "луна.svg" } } },
      files: { "луна.svg": "<svg" },
    },
    panels: { track: { elements: [{ id: "mute", props: { width: 20, height: 20 } }] } },
  };
  assert.match(await failure(project), /луна\.svg/);
});

/**
 * Заголовки окон процесса, которые видит пользователь. Окно без заголовка — служебное:
 * библиотека окна держит его прозрачным.
 */
function shown(pid) {
  const script = `
    Add-Type -Namespace Desk -Name Windows -MemberDefinition @'
      public delegate bool Visit(IntPtr window, IntPtr data);
      [DllImport("user32.dll")] public static extern bool EnumWindows(Visit visit, IntPtr data);
      [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
      [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
      [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr window, System.Text.StringBuilder text, int size);
'@
    [Desk.Windows]::EnumWindows({ param($window)
      $process = 0
      [void][Desk.Windows]::GetWindowThreadProcessId($window, [ref]$process)
      $text = New-Object System.Text.StringBuilder 200
      [void][Desk.Windows]::GetWindowText($window, $text, 200)
      if ($process -eq ${pid} -and [Desk.Windows]::IsWindowVisible($window) -and $text.Length) { [Console]::WriteLine($text) }
      $true
    }, [IntPtr]::Zero) | Out-Null`;
  const { stdout, stderr } = spawnSync("powershell", ["-NoProfile", "-Command", script], {
    encoding: "utf8",
    windowsHide: true,
  });
  assert.equal(stderr, "");
  return stdout.split(/\r?\n/).filter(Boolean);
}

test("окно проверок не появляется на экране", async () => {
  const editor = await openEditor();
  try {
    await editor.page.getByRole("tab", { name: "Тема", exact: true }).click();
    assert.deepEqual(shown(editor.pid), [], "окно видно пользователю");
  } finally {
    await editor.close();
  }
});
