"""Снимок окна REAPER без захвата фокуса: capture.py <pid> <файл.png> [окно [ширина высота]].

Снимает само окно, даже если его закрывают другие: главное или первое, у которого
такой класс или так начинается заголовок; с размером окно сначала растягивается до него.
В стандартный вывод пишет текст консоли REAPER:
туда попадают предупреждения о теме. Только Windows.
"""

import ctypes
import struct
import sys
import time
import zlib
from ctypes import wintypes

MAIN_WINDOW_CLASS = "REAPERwnd"
CONSOLE_TITLE = "ReaScript console output"
CONSOLE_TEXT_CLASS = "Edit"
RENDER_FULL_CONTENT = 2
WM_GETTEXT = 0x000D
WM_GETTEXTLENGTH = 0x000E
# Размер меняется без сдвига окна, смены порядка окон и фокуса.
SWP_NOMOVE, SWP_NOZORDER, SWP_NOACTIVATE = 0x0002, 0x0004, 0x0010
REPAINT_SECONDS = 0.6

user32, gdi32 = ctypes.windll.user32, ctypes.windll.gdi32
user32.SetProcessDPIAware()
user32.GetWindowDC.restype = ctypes.c_void_p
for function in (gdi32.CreateCompatibleDC, gdi32.CreateCompatibleBitmap, gdi32.SelectObject):
    function.restype = ctypes.c_void_p


def callback(visit):
    return ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(visit)


def class_name(window):
    name = ctypes.create_unicode_buffer(64)
    user32.GetClassNameW(window, name, 64)
    return name.value


def text(window):
    length = user32.SendMessageW(window, WM_GETTEXTLENGTH, 0, 0)
    buffer = ctypes.create_unicode_buffer(length + 1)
    user32.SendMessageW(window, WM_GETTEXT, length + 1, buffer)
    return buffer.value


def windows(pid):
    found = []

    def visit(window, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
        if owner.value == pid:
            found.append(window)
        return True

    user32.EnumWindows(callback(visit), 0)
    return found


def window_of(pid, name):
    shown = [window for window in windows(pid) if user32.IsWindowVisible(window)]
    for window in shown:
        if class_name(window) == name or text(window).startswith(name):
            return window
    others = ", ".join(repr(text(window)) for window in shown)
    sys.exit(f"окно REAPER «{name}» не найдено, есть: {others}")


def console(pid):
    """Текст консоли, если REAPER её открыл."""
    parts = []

    def visit(control, _):
        if class_name(control) == CONSOLE_TEXT_CLASS:
            parts.append(text(control))
        return True

    for window in windows(pid):
        if text(window) == CONSOLE_TITLE:
            user32.EnumChildWindows(window, callback(visit), 0)
    return "\n".join(parts)


def resize(window, width, height):
    user32.SetWindowPos(window, None, 0, 0, width, height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE)
    time.sleep(REPAINT_SECONDS)


def pixels(window):
    """Ширина, высота и точки BGRX сверху вниз."""
    rect = wintypes.RECT()
    user32.GetWindowRect(window, ctypes.byref(rect))
    width, height = rect.right - rect.left, rect.bottom - rect.top
    screen = ctypes.c_void_p(user32.GetWindowDC(wintypes.HWND(window)))
    memory = ctypes.c_void_p(gdi32.CreateCompatibleDC(screen))
    bitmap = ctypes.c_void_p(gdi32.CreateCompatibleBitmap(screen, width, height))
    gdi32.SelectObject(memory, bitmap)
    user32.PrintWindow(wintypes.HWND(window), memory, RENDER_FULL_CONTENT)
    header = struct.pack("<IiiHHIIiiII", 40, width, -height, 1, 32, 0, 0, 0, 0, 0, 0)
    data = ctypes.create_string_buffer(width * height * 4)
    gdi32.GetDIBits(memory, bitmap, 0, height, data, ctypes.create_string_buffer(header), 0)
    return width, height, data.raw


def png(width, height, bgrx):
    rgb = bytearray(width * height * 3)
    rgb[0::3], rgb[1::3], rgb[2::3] = bgrx[2::4], bgrx[1::4], bgrx[0::4]
    row = width * 3
    rows = b"".join(b"\0" + rgb[y * row:(y + 1) * row] for y in range(height))

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    size = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", size) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")


if __name__ == "__main__":
    sys.stderr.reconfigure(encoding="utf-8")
    process = int(sys.argv[1])
    kind = sys.argv[3] if len(sys.argv) > 3 else MAIN_WINDOW_CLASS
    window = window_of(process, kind)
    if len(sys.argv) > 5:
        resize(window, int(sys.argv[4]), int(sys.argv[5]))
    with open(sys.argv[2], "wb") as output:
        output.write(png(*pixels(window)))
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print(console(process))
