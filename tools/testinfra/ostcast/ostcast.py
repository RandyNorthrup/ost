#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""ostcast.py: a ScreenCast portal backend (org.freedesktop.impl.portal.ScreenCast) for test machines
whose compositor has none (WSLg). xdg-desktop-portal hands its Start to us; we answer with a PipeWire
node playing a test pattern (no picker), so an app's screen share runs end to end: the portal's
session, the restore token, OpenPipeWireRemote, the PipeWire stream.

  ostcast.py serve [--pattern smpte|ball|file:PATH] [--size WxH] [--log FILE]
  ostcast.py client [--frames N] OUT.raw    the portal flow as an app runs it (through
                                            xdg-desktop-portal), then N frames of the stream as
                                            320x180 RGB; prints the streams and checks the picture

Enabled and disabled with ostcast.sh (which installs the .portal file and portals.conf entry)."""

import itertools
import json
import os
import signal
import subprocess
import sys
import time

import dbus
import dbus.service

NAME = "org.freedesktop.impl.portal.desktop.ostcast"
PATH = "/org/freedesktop/portal/desktop"
IFACE = "org.freedesktop.impl.portal.ScreenCast"
PROPS = "org.freedesktop.DBus.Properties"


def opt(args, k, d):
    return args[args.index(k) + 1] if k in args else d


class Request(dbus.service.Object):
    @dbus.service.method(
        "org.freedesktop.impl.portal.Request", in_signature="", out_signature=""
    )
    def Close(self):
        self.remove_from_connection()


class Session(dbus.service.Object):
    def __init__(self, bus, path, owner):
        super().__init__(bus, path)
        self.owner, self.path, self.proc, self.select = owner, path, None, {}

    @dbus.service.method(
        "org.freedesktop.impl.portal.Session", in_signature="", out_signature=""
    )
    def Close(self):
        self.owner.end(self)

    @dbus.service.signal("org.freedesktop.impl.portal.Session", signature="")
    def Closed(self):
        pass

    @dbus.service.method(PROPS, in_signature="ss", out_signature="v")
    def Get(self, iface, prop):
        return dbus.UInt32(1)

    @dbus.service.method(PROPS, in_signature="s", out_signature="a{sv}")
    def GetAll(self, iface):
        return dbus.Dictionary({"version": dbus.UInt32(1)}, signature="sv")


class Backend(dbus.service.Object):
    def __init__(self, bus, args):
        super().__init__(bus, PATH)
        self.bus, self.sessions = bus, {}
        self.started = itertools.count(1)  # (each producer's node gets its own number)
        self.pattern = opt(args, "--pattern", "smpte")
        self.size = tuple(int(x) for x in opt(args, "--size", "1920x1080").split("x"))
        self.log = opt(
            args,
            "--log",
            os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "ostcast.jsonl"),
        )

    def record(self, **e):
        e["time"] = time.time()
        with open(self.log, "a", encoding="utf-8") as f:
            f.write(json.dumps(e) + "\n")

    def end(self, s):
        if s.proc and s.proc.poll() is None:
            s.proc.terminate()
            s.proc.wait(5)
        self.sessions.pop(s.path, None)
        s.Closed()
        s.remove_from_connection()
        self.record(event="closed", session=s.path)

    @dbus.service.method(IFACE, in_signature="oosa{sv}", out_signature="ua{sv}")
    def CreateSession(self, handle, session_handle, app_id, options):
        Request(self.bus, handle)
        self.sessions[str(session_handle)] = Session(self.bus, session_handle, self)
        self.record(event="create", app=str(app_id), session=str(session_handle))
        return dbus.UInt32(0), dbus.Dictionary(
            {"session_id": str(session_handle)}, signature="sv"
        )

    @dbus.service.method(IFACE, in_signature="oosa{sv}", out_signature="ua{sv}")
    def SelectSources(self, handle, session_handle, app_id, options):
        s = self.sessions.get(str(session_handle))
        if not s:
            return dbus.UInt32(2), dbus.Dictionary({}, signature="sv")
        s.select = {
            str(k): (int(v) if isinstance(v, (dbus.UInt32, dbus.Int32)) else str(v))
            for k, v in options.items()
        }
        self.record(event="select", app=str(app_id), options=s.select)
        return dbus.UInt32(0), dbus.Dictionary({}, signature="sv")

    @dbus.service.method(IFACE, in_signature="oossa{sv}", out_signature="ua{sv}")
    def Start(self, handle, session_handle, app_id, parent_window, options):
        s = self.sessions.get(str(session_handle))
        if not s:
            return dbus.UInt32(2), dbus.Dictionary({}, signature="sv")
        # (unique per producer: two sessions started in the same second must not share a node)
        node = f"ostcast-{os.getpid()}-{next(self.started)}"
        s.proc = subprocess.Popen(
            self.pipeline(node),
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            start_new_session=True,
        )
        nid = None
        for _ in range(60):
            nid = node_id(node)
            if nid is not None:
                break
            time.sleep(0.1)
        if nid is None:
            self.record(event="start-failed", app=str(app_id))
            return dbus.UInt32(2), dbus.Dictionary({}, signature="sv")
        w, h = self.size
        stream = dbus.Struct(
            (
                dbus.UInt32(nid),
                dbus.Dictionary(
                    {
                        "position": dbus.Struct(
                            (dbus.Int32(0), dbus.Int32(0)), signature="ii"
                        ),
                        "size": dbus.Struct(
                            (dbus.Int32(w), dbus.Int32(h)), signature="ii"
                        ),
                        "source_type": dbus.UInt32(1),
                        "id": "ostcast-screen",
                    },
                    signature="sv",
                ),
            ),
            signature="ua{sv}",
        )
        res = {"streams": dbus.Array([stream], signature="(ua{sv})")}
        persist = int(s.select.get("persist_mode", 0) or 0)
        if persist:
            res["persist_mode"] = dbus.UInt32(persist)
            res["restore_data"] = dbus.Struct(
                ("ostcast", dbus.UInt32(1), dbus.String("screen", variant_level=1)),
                signature="suv",
            )
        self.record(event="start", app=str(app_id), node=nid, persist=persist)
        return dbus.UInt32(0), dbus.Dictionary(res, signature="sv")

    def pipeline(self, node):
        w, h = self.size
        if self.pattern.startswith("file:"):
            f = self.pattern[5:]
            img = f.lower().endswith((".png", ".jpg", ".jpeg"))
            src = ["filesrc", f"location={f}", "!", "decodebin"] + (
                ["!", "imagefreeze", "is-live=true"] if img else []
            )
        else:
            src = ["videotestsrc", "is-live=true", f"pattern={self.pattern}"] + (
                ["horizontal-speed=2"] if self.pattern == "smpte" else []
            )
        props = (
            "props,media.class=(string)Video/Source,media.role=(string)Screen,"
            f'node.name=(string){node},node.description=(string)\\"OST test screen\\"'
        )
        return [
            "gst-launch-1.0",
            "-q",
            *src,
            "!",
            "videoconvert",
            "!",
            "videoscale",
            "!",
            "videorate",
            "!",
            f"video/x-raw,format=BGRx,width={w},height={h},framerate=30/1",
            "!",
            "pipewiresink",
            "mode=provide",
            f"client-name={node}",
            f'stream-properties="{props}"',
        ]

    @dbus.service.method(PROPS, in_signature="ss", out_signature="v")
    def Get(self, iface, prop):
        return self.GetAll(iface)[prop]

    @dbus.service.method(PROPS, in_signature="s", out_signature="a{sv}")
    def GetAll(self, iface):
        return dbus.Dictionary(
            {
                "AvailableSourceTypes": dbus.UInt32(3),
                "AvailableCursorModes": dbus.UInt32(7),
                "version": dbus.UInt32(5),
            },
            signature="sv",
        )


def node_id(name):
    out = subprocess.run(
        ["pw-dump"], capture_output=True, text=True, check=False
    ).stdout
    for o in json.loads(out or "[]"):
        p = (o.get("info") or {}).get("props") or {}
        if o.get("type", "").endswith(":Node") and p.get("node.name") == name:
            return o["id"]
    return None


def serve(args):
    import dbus.mainloop.glib
    from gi.repository import GLib

    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    backend = Backend(bus, args)
    name = dbus.service.BusName(NAME, bus, do_not_queue=True)
    loop = GLib.MainLoop()
    # (`ostcast.sh disable` sends SIGTERM: quit the loop so the cleanup below stops every producer,
    # which run in their own sessions and would otherwise outlive the backend)
    try:  # (GLibUnix from GLib 2.80; older systems have only GLib.unix_signal_add)
        from gi.repository import GLibUnix

        signal_add = GLibUnix.signal_add
    except (ImportError, ValueError):
        signal_add = GLib.unix_signal_add
    for sig in (signal.SIGTERM, signal.SIGINT):
        signal_add(GLib.PRIORITY_DEFAULT, sig, lambda: loop.quit() or False)
    try:
        loop.run()
    finally:
        for s in list(backend.sessions.values()):
            backend.end(s)
        del name


def client(args):
    """The portal flow through xdg-desktop-portal, as ashpd runs it, then frames from the stream."""
    import dbus.mainloop.glib
    from gi.repository import GLib

    out = args[-1]
    frames = int(opt(args, "--frames", "10"))
    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    portal = bus.get_object(
        "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"
    )
    cast = dbus.Interface(portal, "org.freedesktop.portal.ScreenCast")
    sender = bus.get_unique_name()[1:].replace(".", "_")
    ctx = GLib.MainContext.default()

    def call(method, *a, token):
        path = f"/org/freedesktop/portal/desktop/request/{sender}/{token}"
        got = []
        m = bus.add_signal_receiver(
            lambda r, res: got.append((int(r), res)),
            "Response",
            "org.freedesktop.portal.Request",
            path=path,
        )
        getattr(cast, method)(*a)
        end = time.time() + 20
        while not got and time.time() < end:
            ctx.iteration(False)
            time.sleep(0.02)
        m.remove()
        if not got:
            sys.exit(f"ostcast client: no Response to {method}")
        if got[0][0] != 0:
            sys.exit(f"ostcast client: {method} answered {got[0][0]}")
        return got[0][1]

    t = f"t{os.getpid()}"
    res = call(
        "CreateSession",
        {"handle_token": t + "a", "session_handle_token": t + "s"},
        token=t + "a",
    )
    session = str(res["session_handle"])
    call(
        "SelectSources",
        session,
        {
            "handle_token": t + "b",
            "types": dbus.UInt32(1),
            "cursor_mode": dbus.UInt32(2),
            "persist_mode": dbus.UInt32(2),
        },
        token=t + "b",
    )
    res = call("Start", session, "", {"handle_token": t + "c"}, token=t + "c")
    streams = [
        (int(n), {str(k): str(v) for k, v in p.items()}) for n, p in res["streams"]
    ]
    print(
        json.dumps(
            {
                "session": session,
                "streams": streams,
                "restore_token": bool(res.get("restore_token")),
            }
        )
    )
    fd = cast.OpenPipeWireRemote(session, dbus.Dictionary({}, signature="sv")).take()
    node = streams[0][0]
    subprocess.run(
        [
            "gst-launch-1.0",
            "-q",
            "pipewiresrc",
            f"fd={fd}",
            f"path={node}",
            f"num-buffers={frames}",
            "!",
            "videoconvert",
            "!",
            "videoscale",
            "!",
            "video/x-raw,format=RGB,width=320,height=180",
            "!",
            "filesink",
            f"location={out}",
        ],
        pass_fds=(fd,),
        timeout=30,
        check=False,
    )
    os.close(fd)
    dbus.Interface(
        bus.get_object("org.freedesktop.portal.Desktop", session),
        "org.freedesktop.portal.Session",
    ).Close()
    size = 320 * 180 * 3
    data = b""
    if os.path.exists(out):
        with open(out, "rb") as f:
            data = f.read()
    n = len(data) // size
    if n < 2:
        sys.exit(f"ostcast client: {n} frames from the stream")
    row = data[45 * 320 * 3 : 46 * 320 * 3]
    colours = {row[i : i + 3] for i in range(0, len(row), 24)}
    first, last = data[:size], data[(n - 1) * size : n * size]
    ok = len(colours) >= 6 and first != last and res.get("restore_token")
    print(
        f"frames {n}, {len(colours)} colours across the bars, moving {first != last}, "
        f"restore token {bool(res.get('restore_token'))}"
    )
    return 0 if ok else 1


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "serve":
        serve(a[1:])
    elif a and a[0] == "client" and len(a) >= 2:
        sys.exit(client(a[1:]))
    else:
        print(__doc__)
        sys.exit(2)
