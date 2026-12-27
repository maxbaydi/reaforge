// Перетаскивание строк в списке слоёв.

/** Сколько ждать, пока строка возьмётся или покажется место вставки, мс. */
const SETTLE = 1500;
/** Сколько раз брать строку заново. */
const TRIES = 3;

/** Список слоёв открытого окна и перенос его строк мышью. */
/** Отступ «на самом названии строки»: левее него — места внешних рядов. */
export const OWN = "own";
/** Насколько правее начала названия держать указатель. */
const NAME_INSET = 16;

export function dragging(page) {
  const layers = () => page.getByRole("list", { name: "Слои" });
  /** Место, куда строка ляжет, если её отпустить. */
  const slot = () => layers().locator(".landing:visible");
  /** Подпись у указателя: названия строк, которые несут. */
  const ghost = () => page.locator(".ghost");
  /**
   * Берёт строку. Сразу после прошлой правки список мог ещё не перестроиться: тогда
   * под указателем оказывается другая строка или строка не берётся вовсе. Что взято,
   * говорит подпись у указателя; пока она не та, строку отпускают на месте, что
   * ничего не меняет, и берут заново.
   */
  const take = async (from) => {
    const name = (await from.textContent()).trim();
    for (let attempt = 1; ; attempt += 1) {
      await from.scrollIntoViewIfNeeded();
      const start = await from.boundingBox();
      await page.mouse.move(start.x + 40, start.y + start.height / 2);
      await page.mouse.down();
      await page.mouse.move(start.x + 44, start.y + start.height / 2 + 6);
      const taken = await ghost()
        .textContent({ timeout: SETTLE })
        .catch(() => null);
      if (taken?.trim().split(", ").includes(name)) return;
      await page.mouse.up();
      console.warn(`строка слоёв «${name}» не взялась (взято: ${taken ?? "ничего"}), попытка ${attempt}`);
      if (attempt === TRIES) throw new Error(`строка слоёв «${name}» не берётся`);
    }
  };
  /**
   * Берёт строку и держит её у другой: `at` — доля высоты, `indent` — отступ слева
   * от края списка или `OWN` — на самом названии строки, правее её отступа.
   */
  const hold = async (from, to, at, indent = 60) => {
    await take(from);
    await to.scrollIntoViewIfNeeded();
    const line = await to.evaluate((node) => {
      const { x, y, height } = node.closest("li").getBoundingClientRect();
      return { x, y, height, name: node.getBoundingClientRect().x - x };
    });
    const left = indent === OWN ? line.name + NAME_INSET : indent;
    const point = [line.x + left, line.y + line.height * at];
    await page.mouse.move(...point, { steps: 4 });
    return point;
  };
  /** Кладёт строку у другой: в её верхней половине — перед ней, в нижней — после. */
  const drop = async (...place) => {
    const [x, y] = await hold(...place);
    // Места вставки появляются после первого движения, а указатель уже стоит:
    // лёгкое движение показывает место под ним.
    await slot()
      .waitFor({ timeout: SETTLE })
      .catch(() => page.mouse.move(x + 1, y + 1));
    await slot().waitFor();
    await page.mouse.up();
    await slot().waitFor({ state: "hidden" });
  };
  return { layers, slot, hold, drop };
}
