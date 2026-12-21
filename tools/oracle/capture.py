"""Снимок главного окна REAPER без захвата фокуса: capture.py <pid> <файл.png>.

Снимает само окно, даже если его закрывают другие. Только Windows.
"""

import ctypes
import struct
import sys
import zlib
from ctypes import wintypes

MAIN_WINDOW_CLASS = "REAPERwnd"
RENDER_FULL_CONTENT = 2

user32, gdi32 = ctypes.windll.user32, ctypes.windll.gdi32
user32.SetProcessDPIAware()
user32.GetWindowDC.restype = ctypes.c_void_p
for function in (gdi32.CreateCompatibleDC, gdi32.CreateCompatibleBitmap, gdi32.SelectObject):
    function.restype = ctypes.c_void_p


def main_window(pid):
    found = []

    def visit(window, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
        name = ctypes.create_unicode_buffer(64)
        user32.GetClassNameW(window, name, 64)
        if owner.value == pid and name.value == MAIN_WINDOW_CLASS:
            found.append(window)
        return True

    user32.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)(visit), 0)
    if not found:
        sys.exit("главное окно REAPER не найдено")
    return found[0]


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
    with open(sys.argv[2], "wb") as output:
        output.write(png(*pixels(main_window(int(sys.argv[1])))))
