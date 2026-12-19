# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Self-test of mock_portal.py's app registration (the Coverage job runs it).

Starts the mock on a private session bus with
OST_MOCK_PORTAL_REQUIRE_REGISTRATION=1 and checks that it refuses what
xdg-desktop-portal refuses (a second Register, a Register after a portal
call, another app's ID) and, as the fixtures promise, a Camera call from a
connection that hasn't registered OST's ID, while a registered connection
gets the camera. Needs dbus-daemon, python3-dbus and python3-gi.

    python3 -I tools/coverage/test_mock_portal.py
"""

import os
import subprocess
import sys
import tempfile
import time

import dbus

HERE = os.path.dirname(os.path.abspath(__file__))
NAME = "org.freedesktop.portal.Desktop"
PATH = "/org/freedesktop/portal/desktop"
CAMERA = "org.freedesktop.portal.Camera"
REGISTRY = "org.freedesktop.host.portal.Registry"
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
                subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--nopidfile", f"--address={address}"])
            )
            wait_for("the bus", lambda: os.path.exists(f"{run}/bus"))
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
