// Настоящее окно редактора под управлением Playwright: WebView2 открывает порт
// отладки, и тест подключается к нему, как к обычному браузеру.
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const here = dirname(fileURLToPath(import.meta.url));
/** Другую сборку, например из архива выпуска, называет `REAFORGE_PROGRAM`. */
const program = process.env.REAFORGE_PROGRAM ?? resolve(here, "../../../target/debug/reaforge.exe");
const START_TIMEOUT = 20_000;
/** WebView2 отпускает свою папку не сразу, а под нагрузкой — совсем не сразу. */
const STOP_TIMEOUT = 30_000;
/** Окно отвечает мгновенно: ждать дольше незачем. */
const ACTION_TIMEOUT = 5_000;

const pause = () => new Promise((done) => setTimeout(done, 100));

const freePort = () =>
  new Promise((done, fail) => {
    const server = createServer();
    server.once("error", fail);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => done(port));
    });
  });

async function connect(port) {
  const deadline = Date.now() + START_TIMEOUT;
  for (;;) {
    try {
      return await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
    } catch (error) {
      if (Date.now() > deadline) throw error;
      await pause();
    }
  }
}

/** Процессы WebView2 отпускают свою папку не сразу после закрытия окна. */
async function removeFolder(path) {
  const deadline = Date.now() + STOP_TIMEOUT;
  for (;;) {
    try {
      return rmSync(path, { recursive: true, force: true });
    } catch (error) {
      if (Date.now() > deadline) throw error;
      await pause();
    }
  }
}

/**
 * Папка данных программы вместо настоящей: настройки разработчика не меняются.
 * Обычно сценарию нужны все настройки и одна панель крупно.
 */
export function dataFolder(settings = {}) {
  const path = mkdtempSync(join(tmpdir(), "reaforge-data-"));
  const all = { language: "russian", advanced: true, single: true, ...settings };
  writeFileSync(join(path, "settings.json"), JSON.stringify(all));
  const remove = (place) => rmSync(place, { recursive: true, force: true });
  return {
    path,
    remove: () => remove(path),
    /** Забывает несохранённые правки: иначе новое окно начнёт с вопроса о них. */
    forgetEdits: () => remove(join(path, "recovery")),
  };
}

/**
 * Окно редактора в тестах скрыто, а скрытой странице браузер рисует кадры редко и
 * придерживает до кадра движения указателя: последнее движение мыши могло не дойти.
 * С этими параметрами страница работает как видимая.
 */
const AWAKE = [
  "--disable-backgrounding-occluded-windows",
  "--disable-renderer-backgrounding",
  "--disable-background-timer-throttling",
];

/**
 * Открывает редактор. Окно не показывается и не забирает фокус.
 * @param {{ file?: string, data?: string, icons?: string, themes?: string }} options
 *   файл проекта, папка данных, которая остаётся после закрытия, адрес каталога
 *   иконок и папка тем REAPER
 */
export async function openEditor({ file, data, icons, themes } = {}) {
  const port = await freePort();
  const browserData = mkdtempSync(join(tmpdir(), "reaforge-e2e-"));
  const own = data ? null : dataFolder();
  const child = spawn(program, file ? [file] : [], {
    // Сообщение о сбое программы видно в отчёте теста.
    stdio: ["ignore", "ignore", "inherit"],
    env: {
      ...process.env,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: [`--remote-debugging-port=${port}`, ...AWAKE].join(" "),
      WEBVIEW2_USER_DATA_FOLDER: browserData,
      REAFORGE_HIDDEN: "1",
      REAFORGE_DATA: data ?? own.path,
      ...(icons && { REAFORGE_ICONS: icons }),
      // Без своей папки тесты читали бы темы из настоящего REAPER.
      REAFORGE_THEMES: themes ?? join(browserData, "нет тем"),
    },
  });
  const exited = new Promise((done) => child.once("exit", done));
  const browser = await connect(port);
  const control = await browser.newBrowserCDPSession();
  const page = browser.contexts()[0].pages()[0];
  await page.waitForSelector("[data-testid=stage]", { timeout: START_TIMEOUT });
  page.setDefaultTimeout(ACTION_TIMEOUT);
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  return {
    page,
    errors,
    pid: child.pid,
    async close() {
      child.kill();
      await exited;
      // Без хозяина WebView2 завершается не сразу и держит свою папку.
      await control.send("Browser.close").catch(() => {});
      await browser.close();
      await removeFolder(browserData);
      own?.remove();
    },
  };
}
