// Перетаскивание строк в списке слоёв.

/** Список слоёв открытого окна и перенос его строк мышью. */
export function dragging(page) {
  const layers = () => page.getByRole("list", { name: "Слои" });
  /** Место, куда строка ляжет, если её отпустить. */
  const slot = () => layers().locator(".landing:visible");
  /** Берёт строку и держит её у другой: `at` — доля высоты, `indent` — отступ слева. */
  const hold = async (from, to, at, indent = 60) => {
    await from.scrollIntoViewIfNeeded();
    const start = await from.boundingBox();
    await page.mouse.move(start.x + 40, start.y + start.height / 2);
    await page.mouse.down();
    await page.mouse.move(start.x + 44, start.y + start.height / 2 + 6);
    await to.scrollIntoViewIfNeeded();
    const line = await to.evaluate((node) => {
      const { x, y, height } = node.closest("li").getBoundingClientRect();
      return { x, y, height };
    });
    await page.mouse.move(line.x + indent, line.y + line.height * at, { steps: 4 });
  };
  /** Кладёт строку у другой: в её верхней половине — перед ней, в нижней — после. */
  const drop = async (...place) => {
    await hold(...place);
    await slot().waitFor();
    await page.mouse.up();
    await slot().waitFor({ state: "hidden" });
  };
  return { layers, slot, hold, drop };
}
