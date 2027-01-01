# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""A stand-in session bus for test-load-failure.sh, with a notification server on it.

    stand_in_bus.py SOCKET silent         takes connections and never answers
    stand_in_bus.py SOCKET server LOG     answers every call, Notify 1 s late

LOG gets one line per notification call: "Notify <summary> | <body>" when it
arrives, "answered" once its answer is out, "CloseNotification" for one taken
away. Just enough D-Bus for that (little-endian messages, no bus rules), and
only the standard library: a package's test container has no dbus-daemon.
"""

import os
import signal
import socket
import struct
import sys
import threading
import time


class Reader:
    """D-Bus values out of a little-endian message."""

    def __init__(self, data, at=0):
        self.data, self.at = data, at

    def align(self, n):
        self.at = (self.at + n - 1) // n * n

    def u32(self):
        self.align(4)
        self.at += 4
        return struct.unpack_from("<I", self.data, self.at - 4)[0]

    def string(self):
        n = self.u32()
        self.at += n + 1
        return self.data[self.at - n - 1 : self.at - 1].decode()

    def signature(self):
        n = self.data[self.at]
        self.at += n + 2
        return self.data[self.at - n - 1 : self.at - 1].decode()


def string(s):
    b = s.encode()
    return struct.pack("<I", len(b)) + b + b"\0"


def pad(b, n):
    return b + b"\0" * (-len(b) % n)


def answer(serial, signature, body):
    """A method return to `serial`: fields REPLY_SERIAL (5), SENDER (7), SIGNATURE (8)."""
    fields = b"\x05\x01u\0" + struct.pack("<I", serial)
    fields = pad(fields, 8) + b"\x07\x01s\0" + string("org.freedesktop.DBus")
    if signature:
        fields = pad(fields, 8) + b"\x08\x01g\0" + bytes([len(signature)]) + signature.encode() + b"\0"
    head = b"l\x02\x01\x01" + struct.pack("<III", len(body), serial, len(fields)) + fields
    return pad(head, 8) + body


def member_of(head):
    """The called method's name, out of the message's header fields."""
    r = Reader(head, 16)
    end = 16 + struct.unpack_from("<I", head, 12)[0]
    member = ""
    while r.at < end:
        r.align(8)
        code = r.data[r.at]
        r.at += 1
        kind = r.signature()
        value = r.signature() if kind == "g" else r.u32() if kind == "u" else r.string()
        if code == 3:
            member = value
    return member


def serve(conn, note):
    f = conn.makefile("rb")
    f.read(1)
    while True:
        line = f.readline()
        if line.startswith(b"AUTH EXTERNAL"):
            conn.sendall(b"OK 00000000000000000000000000000001\r\n")
        elif line.startswith(b"NEGOTIATE_UNIX_FD"):
            conn.sendall(b"AGREE_UNIX_FD\r\n")
        elif line.startswith(b"BEGIN"):
            break
        elif not line:
            return
        else:
            conn.sendall(b"REJECTED EXTERNAL\r\n")
    while True:
        head = f.read(16)
        if len(head) < 16:
            return
        length, serial, fields = struct.unpack_from("<III", head, 4)
        head += f.read((fields + 7) // 8 * 8)
        body = f.read(length)
        member = member_of(head)
        if head[1] != 1:
            continue
        if member == "Hello":
            conn.sendall(answer(serial, "s", string(":1.1")))
        elif member == "GetCapabilities":
            one = string("body")
            conn.sendall(answer(serial, "as", struct.pack("<I", len(one)) + one))
        elif member == "Notify":
            r = Reader(body)
            r.string()
            r.u32()
            r.string()
            note("Notify " + r.string() + " | " + r.string().replace("\n", " / "))
            time.sleep(1)
            conn.sendall(answer(serial, "u", struct.pack("<I", 7)))
            note("answered")
        else:
            if member == "CloseNotification":
                note(member)
            conn.sendall(answer(serial, "", b""))


def main(path, mode, log=None):
    def note(line):
        with open(log, "a", encoding="utf-8") as f:
            f.write(line + "\n")

    def quietly(conn):
        try:
            serve(conn, note)
        except OSError:
            pass  # (the other side went)

    s = socket.socket(socket.AF_UNIX)
    s.bind(path + ".new")
    s.listen(16)
    os.rename(path + ".new", path)  # (there only once it listens)
    if mode == "silent":
        signal.pause()
    while True:
        conn, _ = s.accept()
        threading.Thread(target=quietly, args=(conn,), daemon=True).start()


main(*sys.argv[1:])
