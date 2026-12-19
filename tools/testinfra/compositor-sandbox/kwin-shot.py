#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""kwin-shot.py FILE.png [OUTPUT]: a PNG of KWin's whole workspace, or of one output, through
org.kde.KWin.ScreenShot2 on the session bus (DBUS_SESSION_BUS_ADDRESS). KWin hands the picture
over a pipe as raw 32-bit pixels; this writes it as PNG with the standard library only. A sandbox
KWin started with KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 allows any caller."""

import os
import struct
import sys
import threading
import zlib

import dbus


def png(path, width, height, stride, data):
    rows = []
    for y in range(height):
        row = data[y * stride : y * stride + width * 4]
        # QImage Format_RGB32 / ARGB32(_Premultiplied) is 0xAARRGGBB, little-endian BGRA in memory
        rgba = bytearray(width * 4)
        rgba[0::4], rgba[1::4], rgba[2::4], rgba[3::4] = row[2::4], row[1::4], row[0::4], row[3::4]
        rows.append(b"\x00" + bytes(rgba))

    def chunk(kind, payload):
        return (
            struct.pack(">I", len(payload))
            + kind
            + payload
            + struct.pack(">I", zlib.crc32(kind + payload) & 0xFFFFFFFF)
        )

    with open(path, "wb") as f:
        f.write(
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"".join(rows), 6))
            + chunk(b"IEND", b"")
        )


def main():
    out, output = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
    shot = dbus.Interface(
        dbus.SessionBus().get_object("org.kde.KWin", "/org/kde/KWin/ScreenShot2"), "org.kde.KWin.ScreenShot2"
    )
    rfd, wfd = os.pipe()
    chunks = []
    reader = threading.Thread(target=lambda: chunks.extend(iter(lambda: os.read(rfd, 1 << 20), b"")))
    reader.start()
    options = dbus.Dictionary({"include-cursor": False, "native-resolution": True}, signature="sv")
    meta = (
        shot.CaptureScreen(output, options, dbus.types.UnixFd(wfd))
        if output
        else shot.CaptureWorkspace(options, dbus.types.UnixFd(wfd))
    )
    os.close(wfd)
    reader.join(timeout=30)
    os.close(rfd)
    data = b"".join(chunks)
    width, height, stride = int(meta["width"]), int(meta["height"]), int(meta["stride"])
    if len(data) < stride * height:
        sys.exit(f"kwin-shot: got {len(data)} bytes, expected {stride * height}")
    png(out, width, height, stride, data)
    print(out)


if __name__ == "__main__":
    main()
