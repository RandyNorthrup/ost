# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Self-test of mock_portal.py's app registration and its GlobalShortcuts
(the Coverage job runs it).

Starts the mock on a private session bus with
OST_MOCK_PORTAL_REQUIRE_REGISTRATION=1 and checks that it refuses what
xdg-desktop-portal refuses (a second Register, a Register after a portal
call, another app's ID) and, as the fixtures promise, a Camera call from a
connection that hasn't registered OST's ID, while a registered connection
gets the camera; and that GlobalShortcuts makes a session at the caller's
path, binds what it's asked (or nothing, when the control interface says
the bind is refused), keeps one connection out of another's session, sends
an activation to each session that bound the key (none for a key nobody
assigned), says so when a key is assigned meanwhile, and has
ConfigureShortcuts only from version 2 on; that the Secret portal hands
over its 64 bytes; and that ScreenCast and RemoteDesktop, each on a session
of its own, take the choices and answer Start as cancelled. And that the
test bus itself starts nothing of the machine's own: a name nobody owns is
ServiceUnknown there (private-bus.conf). Needs dbus-daemon, python3-dbus and python3-gi.

    python3 -I tools/coverage/test_mock_portal.py
"""

import os
import socket
import subprocess
import sys
import tempfile
import time

import dbus
import dbus.mainloop.glib
from gi.repository import GLib

HERE = os.path.dirname(os.path.abspath(__file__))
NAME = "org.freedesktop.portal.Desktop"
PATH = "/org/freedesktop/portal/desktop"
CAMERA = "org.freedesktop.portal.Camera"
REGISTRY = "org.freedesktop.host.portal.Registry"
SHORTCUTS = "org.freedesktop.portal.GlobalShortcuts"
SECRET = "org.freedesktop.portal.Secret"
SCREENCAST = "org.freedesktop.portal.ScreenCast"
REMOTE = "org.freedesktop.portal.RemoteDesktop"
REQUEST = "org.freedesktop.portal.Request"
CONTROL = "io.github.RandyNorthrup.ost.MockPortal"
APP_ID = "io.github.RandyNorthrup.ost"


def wait_for(what, ready, seconds=10):
    deadline = time.monotonic() + seconds
    while not ready():
        if time.monotonic() > deadline:
            sys.exit(f"test_mock_portal: {what} didn't come up")
        time.sleep(0.05)


def refused_with(call, name):
    try:
        call()
    except dbus.exceptions.DBusException as e:
        if e.get_dbus_name() != name:
            sys.exit(f"test_mock_portal: refused with {e.get_dbus_name()}, wanted {name}: {e}")
        return
    sys.exit(f"test_mock_portal: not refused, wanted {name}")


def private_bus_checks(address):
    """The test bus starts nothing of the machine's own (private-bus.conf):
    a name nobody owns, the portal's included, is ServiceUnknown."""
    bus = dbus.bus.BusConnection(address)
    for name in ("org.freedesktop.portal.Desktop", "org.freedesktop.Notifications"):
        refused_with(lambda name=name: bus.start_service_by_name(name), "org.freedesktop.DBus.Error.ServiceUnknown")


def checks(address):
    def connect():
        bus = dbus.bus.BusConnection(address)
        portal = bus.get_object(NAME, PATH)
        return bus, dbus.Interface(portal, REGISTRY), dbus.Interface(portal, CAMERA)

    options = dbus.Dictionary({}, signature="sv")
    not_allowed = "org.freedesktop.portal.Error.NotAllowed"
    failed = "org.freedesktop.portal.Error.Failed"

    # A connection that never registers: refused, and too late afterwards.
    _, registry, camera = connect()
    refused_with(lambda: camera.AccessCamera(options), not_allowed)
    refused_with(lambda: camera.OpenPipeWireRemote(options), not_allowed)
    refused_with(lambda: registry.Register(APP_ID, options), failed)

    # Another app's ID is refused; OST's is taken once.
    bus, registry, camera = connect()
    refused_with(
        lambda: registry.Register("org.example.Other", options), "org.freedesktop.portal.Error.InvalidArgument"
    )
    registry.Register(APP_ID, options)
    refused_with(lambda: registry.Register(APP_ID, options), failed)
    token = dbus.Dictionary({"handle_token": "t1"}, signature="sv")
    request = camera.AccessCamera(token)
    want = f"{PATH}/request/{bus.get_unique_name()[1:].replace('.', '_')}/t1"
    if str(request) != want:
        sys.exit(f"test_mock_portal: request at {request}, wanted {want}")

    props = dbus.Interface(bus.get_object(NAME, PATH), dbus.PROPERTIES_IFACE)
    if int(props.Get(REGISTRY, "version")) != 1:
        sys.exit("test_mock_portal: Registry version isn't 1")
    if int(props.Get(SHORTCUTS, "version")) != 1:
        sys.exit("test_mock_portal: GlobalShortcuts version isn't 1")

    ours, theirs = socket.socketpair()
    dbus.Interface(bus.get_object(NAME, PATH), SECRET).RetrieveSecret(dbus.types.UnixFd(theirs), options)
    theirs.close()
    with ours.makefile("rb") as secret:
        if secret.read() != bytes(range(64)):
            sys.exit("test_mock_portal: not the Secret portal's 64 bytes")

    shortcuts_checks(bus, address)
    share_checks(address)


def share_checks(address):
    """Sharing and control, up to the desktop's dialog, which is cancelled."""
    bus = dbus.bus.BusConnection(address, mainloop=dbus.mainloop.glib.DBusGMainLoop())
    portal = bus.get_object(NAME, PATH)
    dbus.Interface(portal, REGISTRY).Register(APP_ID, dbus.Dictionary({}, signature="sv"))
    me = bus.get_unique_name()[1:].replace(".", "_")
    answers = {}

    def answered(response, results, path):
        mine, _, token = str(path).rpartition("/")
        if mine == f"{PATH}/request/{me}":
            answers[token] = int(response)

    bus.add_signal_receiver(answered, "Response", REQUEST, path_keyword="path")
    steps = [
        (SCREENCAST, "a", [("SelectSources", False), ("Start", True)]),
        (REMOTE, "b", [("SelectDevices", False), ("Start", True)]),
    ]
    for interface, letter, calls in steps:
        api = dbus.Interface(portal, interface)
        made = dbus.Dictionary({"handle_token": letter + "0", "session_handle_token": letter}, signature="sv")
        api.CreateSession(made)
        session = dbus.ObjectPath(f"{PATH}/session/{me}/{letter}")
        for n, (call, window) in enumerate(calls, 1):
            token = dbus.Dictionary({"handle_token": f"{letter}{n}"}, signature="sv")
            api.get_dbus_method(call)(session, *([""] if window else []), token)
    # (Control's dialog lists the screens too: ScreenCast's call on its session.)
    more = dbus.Dictionary({"handle_token": "b3"}, signature="sv")
    dbus.Interface(portal, SCREENCAST).SelectSources(dbus.ObjectPath(f"{PATH}/session/{me}/b"), more)
    want = {"a0": 0, "a1": 0, "a2": 1, "b0": 0, "b1": 0, "b2": 1, "b3": 0}
    context = GLib.MainContext.default()
    deadline = time.monotonic() + 10
    while answers != want:
        if time.monotonic() > deadline:
            sys.exit(f"test_mock_portal: sharing and control answered {answers}, wanted {want}")
        context.iteration(False)
        time.sleep(0.01)


def shortcuts_checks(bus, address):
    portal = bus.get_object(NAME, PATH)
    shortcuts = dbus.Interface(portal, SHORTCUTS)
    control = dbus.Interface(portal, CONTROL)
    me = bus.get_unique_name()[1:].replace(".", "_")

    def sessions():
        return {str(p): sorted(str(i) for i in ids) for p, ids in control.Sessions()}

    def opts(**kw):
        return dbus.Dictionary({k: dbus.String(v) for k, v in kw.items()}, signature="sv")

    def keys(*ids):
        return dbus.Array(
            [
                dbus.Struct(
                    (
                        i,
                        dbus.Dictionary(
                            {"description": "d " + i, "preferred_trigger": "CTRL+SHIFT+" + i[0]}, signature="sv"
                        ),
                    )
                )
                for i in ids
            ],
            signature="(sa{sv})",
        )

    request = shortcuts.CreateSession(opts(handle_token="c1", session_handle_token="s1"))
    if str(request) != f"{PATH}/request/{me}/c1":
        sys.exit(f"test_mock_portal: CreateSession's request at {request}")
    s1 = f"{PATH}/session/{me}/s1"
    if sessions() != {s1: []}:
        sys.exit(f"test_mock_portal: sessions {sessions()}, wanted {s1} with nothing bound")
    shortcuts.BindShortcuts(dbus.ObjectPath(s1), keys("accept-audio", "decline"), "", opts(handle_token="b1"))
    if sessions()[s1] != ["accept-audio", "decline"]:
        sys.exit(f"test_mock_portal: bound {sessions()[s1]}")
    # Refused or cancelled: nothing more is bound.
    control.SetBindAnswer(dbus.UInt32(2), dbus.Dictionary({}, signature="ss"))
    shortcuts.CreateSession(opts(handle_token="c2", session_handle_token="s2"))
    s2 = f"{PATH}/session/{me}/s2"
    shortcuts.BindShortcuts(dbus.ObjectPath(s2), keys("decline"), "", opts(handle_token="b2"))
    if sessions()[s2] != []:
        sys.exit("test_mock_portal: a refused bind bound something")
    control.SetBindAnswer(dbus.UInt32(0), dbus.Dictionary({}, signature="ss"))
    # Each session that bound the key hears it.
    if int(control.Activate("decline")) != 1 or int(control.Activate("join-from-toast")) != 0:
        sys.exit("test_mock_portal: Activate went to the wrong sessions")
    # Nobody assigned Decline: it can't be pressed until somebody does.
    control.ChangeTriggers(dbus.Dictionary({"decline": ""}, signature="ss"))
    if int(control.Activate("decline")) != 0:
        sys.exit("test_mock_portal: a key nobody assigned was pressed")
    if int(control.ChangeTriggers(dbus.Dictionary({"decline": "F9"}, signature="ss"))) != 1:
        sys.exit("test_mock_portal: ShortcutsChanged went to the wrong sessions")
    if int(control.Activate("decline")) != 1:
        sys.exit("test_mock_portal: the key assigned meanwhile wasn't pressed")
    # ConfigureShortcuts came with version 2.
    refused_with(
        lambda: shortcuts.ConfigureShortcuts(dbus.ObjectPath(s1), "", opts()),
        "org.freedesktop.DBus.Error.UnknownMethod",
    )
    control.SetVersion(dbus.UInt32(2))
    shortcuts.ConfigureShortcuts(dbus.ObjectPath(s1), "", opts())
    control.SetConfigureAnswer(dbus.UInt32(2), dbus.Dictionary({}, signature="ss"))
    refused_with(
        lambda: shortcuts.ConfigureShortcuts(dbus.ObjectPath(s1), "", opts()),
        "org.freedesktop.portal.Error.Failed",
    )
    if int(control.Configured()) != 2:
        sys.exit(f"test_mock_portal: ConfigureShortcuts counted {control.Configured()} times, wanted 2")
    # Another connection can't use this one's session.
    other = dbus.bus.BusConnection(address)
    dbus.Interface(other.get_object(NAME, PATH), REGISTRY).Register(APP_ID, dbus.Dictionary({}, signature="sv"))
    theirs = dbus.Interface(other.get_object(NAME, PATH), SHORTCUTS)
    refused_with(
        lambda: theirs.ListShortcuts(dbus.ObjectPath(s1), opts(handle_token="l1")),
        "org.freedesktop.portal.Error.NotFound",
    )
    # Nor one that hasn't named itself (OST_MOCK_PORTAL_REQUIRE_REGISTRATION).
    unnamed = dbus.Interface(dbus.bus.BusConnection(address).get_object(NAME, PATH), SHORTCUTS)
    refused_with(
        lambda: unnamed.CreateSession(opts(handle_token="c3", session_handle_token="s3")),
        "org.freedesktop.portal.Error.NotAllowed",
    )


def main():
    with tempfile.TemporaryDirectory() as run:
        address = f"unix:path={run}/bus"
        env = dict(
            os.environ,
            DBUS_SESSION_BUS_ADDRESS=address,
            XDG_RUNTIME_DIR=run,
            OST_MOCK_PORTAL_REQUIRE_REGISTRATION="1",
        )
        procs = []
        try:
            procs.append(
                subprocess.Popen(
                    [
                        "dbus-daemon",
                        f"--config-file={os.path.join(HERE, 'private-bus.conf')}",
                        "--nofork",
                        "--nopidfile",
                        f"--address={address}",
                    ]
                )
            )
            # (Its socket's file is there before it listens.)
            wait_for("the bus", lambda: socket.socket(socket.AF_UNIX).connect_ex(f"{run}/bus") == 0)
            private_bus_checks(address)
            procs.append(subprocess.Popen([sys.executable, "-I", os.path.join(HERE, "mock_portal.py")], env=env))
            watcher = dbus.bus.BusConnection(address)
            wait_for("the mock portal", lambda: watcher.name_has_owner(NAME))
            checks(address)
        finally:
            for p in reversed(procs):
                p.terminate()
                p.wait()
    print("test_mock_portal: ok")


if __name__ == "__main__":
    main()
