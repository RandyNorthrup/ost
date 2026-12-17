#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""notifycap.py: a notification server that captures what OST shows, for tests where no desktop
notification server runs (WSL, a compositor sandbox's private session bus) or a test must click a
notification without a person.

  notifycap.py serve [--log FILE] [--inhibited]   own org.freedesktop.Notifications on the session
                                                  bus; one JSON line per notification to FILE
                                                  (default $XDG_RUNTIME_DIR/notifycap.jsonl) and stdout
  notifycap.py list | last                        the notifications shown so far (JSON)
  notifycap.py invoke ID [KEY]                    click notification ID (KEY "default": its body; or
                                                  an action key such as "join"): ActivationToken,
                                                  then ActionInvoked, then it closes (reason 2)
  notifycap.py close ID [REASON]                  NotificationClosed (1 expired, 2 dismissed, 3 by call)
  notifycap.py inhibit on|off                     the Inhibited property (Do Not Disturb), with
                                                  PropertiesChanged
  notifycap.py wait [--timeout S] [--match TEXT]  wait for the next notification (or one whose summary
                                                  or body contains TEXT); print it, exit 1 on timeout
  notifycap.py selftest                           a private bus: serve, notify, click, close, inhibit

It never takes the name from a running server: serve exits 3 when org.freedesktop.Notifications is
already owned. Run it inside the test's session bus (sandbox.sh run <id> -- notifycap.py serve)."""

import json
import os
import subprocess
import sys
import time

import dbus
import dbus.service

NAME = "org.freedesktop.Notifications"
PATH = "/org/freedesktop/Notifications"
CTL = "io.github.ost.testinfra.NotifyCap"
PROPS = "org.freedesktop.DBus.Properties"
CAPS = ["actions", "body", "body-markup", "body-hyperlinks", "icon-static", "persistence", "sound", "inline-reply"]


def jsonable(v):
    """A D-Bus value as plain JSON (image data as its size only)."""
    if isinstance(v, (dbus.Boolean, bool)):
        return bool(v)
    if isinstance(v, (dbus.Byte, dbus.Int16, dbus.UInt16, dbus.Int32, dbus.UInt32, dbus.Int64, dbus.UInt64, int)):
        return int(v)
    if isinstance(v, (dbus.Double, float)):
        return float(v)
    if isinstance(v, (dbus.String, dbus.ObjectPath, str)):
        return str(v)
    if isinstance(v, dbus.Struct) and len(v) == 7 and isinstance(v[6], dbus.Array):
        return {"image": f"{int(v[0])}x{int(v[1])}"}
    if isinstance(v, (dbus.Array, list, tuple, dbus.Struct)):
        if isinstance(v, dbus.Array) and v.signature == "y":
            return {"bytes": len(v)}
        return [jsonable(x) for x in v]
    if isinstance(v, (dbus.Dictionary, dict)):
        return {str(k): jsonable(x) for k, x in v.items()}
    return repr(v)


class Server(dbus.service.Object):
    def __init__(self, bus, log, inhibited):
        super().__init__(bus, PATH)
        self.log, self.inhibited, self.next, self.shown, self.open = log, inhibited, 1, [], set()

    def record(self, entry):
        self.shown.append(entry)
        line = json.dumps(entry, ensure_ascii=False)
        print(line, flush=True)
        with open(self.log, "a", encoding="utf-8") as f:
            f.write(line + "\n")

    # org.freedesktop.Notifications
    @dbus.service.method(NAME, in_signature="susssasa{sv}i", out_signature="u")
    def Notify(self, app, replaces, icon, summary, body, actions, hints, timeout):
        nid = int(replaces) if replaces and int(replaces) in self.open else self.next
        if nid == self.next:
            self.next += 1
        self.open.add(nid)
        acts = [str(a) for a in actions]
        self.record(
            {
                "event": "notify",
                "id": nid,
                "time": time.time(),
                "app": str(app),
                "replaces": int(replaces),
                "icon": str(icon),
                "summary": str(summary),
                "body": str(body),
                "actions": dict(zip(acts[0::2], acts[1::2], strict=False)),
                "hints": jsonable(hints),
                "timeout": int(timeout),
                "inhibited": self.inhibited,
            }
        )
        return dbus.UInt32(nid)

    @dbus.service.method(NAME, in_signature="", out_signature="as")
    def GetCapabilities(self):
        return CAPS

    @dbus.service.method(NAME, in_signature="u", out_signature="")
    def CloseNotification(self, nid):
        self.closed(int(nid), 3)

    @dbus.service.method(NAME, in_signature="", out_signature="ssss")
    def GetServerInformation(self):
        return ("notifycap", "OST testinfra", "1.0", "1.2")

    @dbus.service.signal(NAME, signature="uu")
    def NotificationClosed(self, nid, reason):
        pass

    @dbus.service.signal(NAME, signature="us")
    def ActionInvoked(self, nid, key):
        pass

    @dbus.service.signal(NAME, signature="us")
    def ActivationToken(self, nid, token):
        pass

    def closed(self, nid, reason):
        if nid in self.open:
            self.open.discard(nid)
            self.NotificationClosed(dbus.UInt32(nid), dbus.UInt32(reason))
            self.record({"event": "closed", "id": nid, "time": time.time(), "reason": reason})

    # Inhibited (Do Not Disturb), as KDE's server offers it
    @dbus.service.method(PROPS, in_signature="ss", out_signature="v")
    def Get(self, iface, prop):
        if iface == NAME and prop == "Inhibited":
            return dbus.Boolean(self.inhibited)
        raise dbus.exceptions.DBusException(
            f"no property {iface}.{prop}", name="org.freedesktop.DBus.Error.UnknownProperty"
        )

    @dbus.service.method(PROPS, in_signature="s", out_signature="a{sv}")
    def GetAll(self, iface):
        return dbus.Dictionary({"Inhibited": dbus.Boolean(self.inhibited)} if iface == NAME else {}, signature="sv")

    @dbus.service.signal(PROPS, signature="sa{sv}as")
    def PropertiesChanged(self, iface, changed, invalidated):
        pass

    # control, for tests
    @dbus.service.method(CTL, in_signature="us", out_signature="b")
    def Invoke(self, nid, key):
        nid = int(nid)
        if nid not in self.open:
            return False
        self.ActivationToken(dbus.UInt32(nid), f"notifycap-{nid}")
        self.ActionInvoked(dbus.UInt32(nid), str(key))
        self.record({"event": "invoked", "id": nid, "time": time.time(), "key": str(key)})
        self.closed(nid, 2)
        return True

    @dbus.service.method(CTL, in_signature="uu", out_signature="b")
    def Close(self, nid, reason):
        known = int(nid) in self.open
        self.closed(int(nid), int(reason))
        return known

    @dbus.service.method(CTL, in_signature="b", out_signature="")
    def SetInhibited(self, on):
        self.inhibited = bool(on)
        self.PropertiesChanged(NAME, dbus.Dictionary({"Inhibited": dbus.Boolean(self.inhibited)}, signature="sv"), [])
        self.record({"event": "inhibited", "time": time.time(), "on": self.inhibited})

    @dbus.service.method(CTL, in_signature="", out_signature="s")
    def List(self):
        return json.dumps([e for e in self.shown if e["event"] == "notify"], ensure_ascii=False)


def serve(args):
    import dbus.mainloop.glib
    from gi.repository import GLib

    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    log = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "notifycap.jsonl")
    if "--log" in args:
        log = args[args.index("--log") + 1]
    bus = dbus.SessionBus()
    if bus.name_has_owner(NAME):
        sys.exit(f"notifycap: {NAME} already has an owner on this bus; not replacing it")
    server = Server(bus, log, "--inhibited" in args)
    name = dbus.service.BusName(NAME, bus, do_not_queue=True)
    print(f"notifycap: serving {NAME} (log {log})", file=sys.stderr, flush=True)
    loop = GLib.MainLoop()
    try:
        loop.run()
    except KeyboardInterrupt:
        pass
    del name, server


def ctl():
    return dbus.Interface(dbus.SessionBus().get_object(NAME, PATH), CTL)


def wait(args):
    timeout = float(args[args.index("--timeout") + 1]) if "--timeout" in args else 30
    match = args[args.index("--match") + 1] if "--match" in args else ""
    seen = len(json.loads(ctl().List()))
    deadline = time.time() + timeout
    while time.time() < deadline:
        shown = json.loads(ctl().List())
        for e in shown[seen:]:
            if match in e["summary"] or match in e["body"]:
                print(json.dumps(e, ensure_ascii=False))
                return 0
        seen = len(shown)
        time.sleep(0.2)
    print("notifycap: no notification in time", file=sys.stderr)
    return 1


def selftest():
    """A private session bus: serve, a client shows a notification, the test clicks it, and the
    client sees ActivationToken, ActionInvoked and NotificationClosed; then inhibit."""
    import dbus.mainloop.glib
    from gi.repository import GLib

    bus_proc = subprocess.Popen(
        ["dbus-daemon", "--session", "--nofork", "--print-address=1"], stdout=subprocess.PIPE, text=True
    )
    addr = bus_proc.stdout.readline().strip()
    env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=addr)
    log = f"/tmp/notifycap-selftest-{os.getpid()}.jsonl"
    srv = subprocess.Popen(
        [sys.executable, os.path.abspath(__file__), "serve", "--log", log],
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    srv.stderr.readline()
    ok = True

    def check(what, cond):
        nonlocal ok
        print(f"  {'ok  ' if cond else 'FAIL'} {what}")
        ok = ok and bool(cond)

    try:
        os.environ["DBUS_SESSION_BUS_ADDRESS"] = addr
        dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
        bus = dbus.SessionBus()
        n = dbus.Interface(bus.get_object(NAME, PATH), NAME)
        got = []
        for sig in ("ActivationToken", "ActionInvoked", "NotificationClosed"):
            bus.add_signal_receiver(lambda *a, s=sig: got.append((s, [jsonable(x) for x in a])), sig, NAME, path=PATH)
        check("GetServerInformation", n.GetServerInformation()[0] == "notifycap")
        check("capabilities include actions", "actions" in n.GetCapabilities())
        hints = dbus.Dictionary(
            {"urgency": dbus.Byte(2), "desktop-entry": "io.github.RandyNorthrup.ost"}, signature="sv"
        )
        nid = int(
            n.Notify(
                "OST",
                0,
                "io.github.RandyNorthrup.ost",
                "Incoming call",
                "OST Test 2 is calling",
                ["join", "Accept", "decline", "Decline"],
                hints,
                -1,
            )
        )
        c = dbus.Interface(bus.get_object(NAME, PATH), CTL)
        shown = json.loads(c.List())
        check(
            "captured with actions and hints",
            shown
            and shown[0]["actions"] == {"join": "Accept", "decline": "Decline"}
            and shown[0]["hints"]["urgency"] == 2,
        )
        check("replaces_id keeps the id", int(n.Notify("OST", nid, "", "Incoming call", "again", [], {}, -1)) == nid)
        check("invoke", c.Invoke(nid, "join"))
        ctx = GLib.MainContext.default()
        end = time.time() + 3
        while len(got) < 3 and time.time() < end:
            ctx.iteration(False)
            time.sleep(0.02)
        check(
            "signals: ActivationToken, ActionInvoked join, NotificationClosed 2",
            [g[0] for g in got] == ["ActivationToken", "ActionInvoked", "NotificationClosed"]
            and got[1][1] == [nid, "join"]
            and got[2][1] == [nid, 2],
        )
        props = dbus.Interface(bus.get_object(NAME, PATH), PROPS)
        check("Inhibited false", props.Get(NAME, "Inhibited") is not None and not bool(props.Get(NAME, "Inhibited")))
        c.SetInhibited(True)
        check("Inhibited true after inhibit on", bool(props.Get(NAME, "Inhibited")))
        with open(log, encoding="utf-8") as f:
            events = [json.loads(line)["event"] for line in f]
        check("log lines", events == ["notify", "notify", "invoked", "closed", "inhibited"])
    finally:
        srv.terminate()
        srv.wait(5)
        bus_proc.terminate()
        bus_proc.wait(5)
        if os.path.exists(log):
            os.unlink(log)
    print("SELFTEST " + ("PASS" if ok else "FAIL") + " (notifycap)")
    return 0 if ok else 1


def main():
    args = sys.argv[1:]
    cmd = args[0] if args else "help"
    if cmd == "serve":
        serve(args[1:])
    elif cmd == "selftest":
        sys.exit(selftest())
    elif cmd == "list":
        print(json.dumps(json.loads(ctl().List()), indent=1, ensure_ascii=False))
    elif cmd == "last":
        shown = json.loads(ctl().List())
        print(json.dumps(shown[-1], ensure_ascii=False) if shown else "null")
    elif cmd == "invoke" and len(args) >= 2:
        sys.exit(0 if ctl().Invoke(dbus.UInt32(int(args[1])), args[2] if len(args) > 2 else "default") else 1)
    elif cmd == "close" and len(args) >= 2:
        sys.exit(0 if ctl().Close(dbus.UInt32(int(args[1])), dbus.UInt32(int(args[2]) if len(args) > 2 else 2)) else 1)
    elif cmd == "inhibit" and len(args) == 2 and args[1] in ("on", "off"):
        ctl().SetInhibited(args[1] == "on")
    elif cmd == "wait":
        sys.exit(wait(args[1:]))
    else:
        print(__doc__)
        sys.exit(2)


if __name__ == "__main__":
    main()
