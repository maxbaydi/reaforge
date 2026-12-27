// Темы REAPER для тестов: архив `.ReaperThemeZip` с картинками, собранный без
// сторонних библиотек.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { crc32, deflateSync } from "node:zlib";

const u16 = (value) => {
  const bytes = Buffer.alloc(2);
  bytes.writeUInt16LE(value);
  return bytes;
};
const u32 = (value, big = false) => {
  const bytes = Buffer.alloc(4);
  if (big) bytes.writeUInt32BE(value >>> 0);
  else bytes.writeUInt32LE(value >>> 0);
  return bytes;
};

/** PNG: `pixel(x, y)` возвращает `[r, g, b, a]`. */
export function png(width, height, pixel) {
  const rows = [];
  for (let y = 0; y < height; y += 1) {
    rows.push(Buffer.from([0]));
    for (let x = 0; x < width; x += 1) rows.push(Buffer.from(pixel(x, y)));
  }
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
    return Buffer.concat([u32(data.length, true), body, u32(crc32(body), true)]);
  };
  const header = Buffer.concat([u32(width, true), u32(height, true), Buffer.from([8, 6, 0, 0, 0])]);
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(Buffer.concat(rows))),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

/** Кнопка REAPER: три кадра в ряд, каждый своего цвета. */
export function button(width, height, colors) {
  return png(width * 3, height, (x) => [...colors[Math.floor(x / width)], 255]);
}

/** Архив без сжатия: `files` — пары «путь, содержимое». */
function zip(files) {
  const UTF8 = 0x0800;
  const DATE = 0x21;
  const [parts, entries] = [[], []];
  let offset = 0;
  for (const [path, content] of files) {
    const name = Buffer.from(path, "utf8");
    const sizes = [u32(crc32(content)), u32(content.length), u32(content.length)];
    const common = [u16(20), u16(UTF8), u16(0), u16(0), u16(DATE), ...sizes, u16(name.length), u16(0)];
    const local = Buffer.concat([u32(0x04034b50), ...common, name, content]);
    entries.push(
      Buffer.concat([u32(0x02014b50), u16(20), ...common, u16(0), u16(0), u16(0), u32(0), u32(offset), name]),
    );
    parts.push(local);
    offset += local.length;
  }
  const directory = Buffer.concat(entries);
  const count = u16(files.length);
  const end = Buffer.concat([u32(0x06054b50), u16(0), u16(0), count, count, u32(directory.length), u32(offset), u16(0)]);
  return Buffer.concat([...parts, directory, end]);
}

/** Кладёт в папку тему с таким именем и файлами. */
export function installTheme(folder, name, files) {
  writeFileSync(join(folder, `${name}.ReaperThemeZip`), zip(Object.entries(files)));
}
