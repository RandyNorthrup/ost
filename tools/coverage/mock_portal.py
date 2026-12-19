# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""The device fixtures' desktop portal (tools/coverage/fixtures.sh): the
Camera portal (org.freedesktop.portal.Camera, version 1) on the fixtures'
private session bus, as xdg-desktop-portal answers it for a sandboxed app
that may use the camera.

- IsCameraPresent: true (the fixtures' PipeWire camera).
- AccessCamera: grants at once. The Request object goes at the path the
  caller computes from its bus name and handle_token, and its Response
  (0, the access given) follows shortly after the reply.
- OpenPipeWireRemote: a new connection to the fixtures' PipeWire server
  ($XDG_RUNTIME_DIR/pipewire-0), handed over as a file descriptor.

- org.freedesktop.host.portal.Registry.Register(app_id, options): a host
  (unsandboxed) app naming itself, as ashpd::register_host_app does. As in
  xdg-desktop-portal, a bus connection is associated with an app once: a
  second Register, or a Register after a Camera call, fails ("Connection
  already associated with an application ID"). The ID must be OST's
  (APP_ID); another fails the call.
- With OST_MOCK_PORTAL_REQUIRE_REGISTRATION=1 in its environment, the
  Camera calls are refused (org.freedesktop.portal.Error.NotAllowed) on a
  connection that hasn't registered OST's ID, so a missing registration
  fails the test.

Run by fixtures.sh with the fixtures' environment; stops with its bus.
"""

import os
import socket

import dbus
import dbus.mainloop.glib
import dbus.service
from gi.repository import GLib

NAME = "org.freedesktop.portal.Desktop"
PATH = "/org/freedesktop/portal/desktop"
CAMERA = "org.freedesktop.portal.Camera"
REQUEST = "org.freedesktop.portal.Request"
REGISTRY = "org.freedesktop.host.portal.Registry"
# OST's app ID (src/calling/global_shortcuts.rs APP_ID, its .desktop file).
APP_ID = "io.github.RandyNorthrup.ost"
REQUIRE_REGISTRATION = os.environ.get("OST_MOCK_PORTAL_REQUIRE_REGISTRATION") == "1"


def refused(name, message):
    return dbus.exceptions.DBusException(message, name=name)


class Request(dbus.service.Object):
    @dbus.service.signal(REQUEST, signature="ua{sv}")
    def Response(self, response, results):  # noqa: N802 (D-Bus names)
        pass

    @dbus.service.method(REQUEST)
    def Close(self):  # noqa: N802
        self.remove_from_connection()


class Portal(dbus.service.Object):
    def __init__(self, bus):
        super().__init__(bus, PATH)
        self.bus = bus
        self.requests = []
        # The app ID each bus connection is associated with: the one it
        # registered, or "" when a Camera call came first.
        self.apps = {}

    def portal_call(self, sender):
        app = self.apps.setdefault(sender, "")
        if REQUIRE_REGISTRATION and app != APP_ID:
            raise refused(
                "org.freedesktop.portal.Error.NotAllowed",
                f"{sender} made a portal call without registering {APP_ID} (org.freedesktop.host.portal.Registry)",
            )

    @dbus.service.method(REGISTRY, in_signature="sa{sv}", out_signature="", sender_keyword="sender")
    def Register(self, app_id, options, sender=None):  # noqa: N802
        if sender in self.apps:
            raise refused("org.freedesktop.portal.Error.Failed", "Connection already associated with an application ID")
        if str(app_id) != APP_ID:
            raise refused("org.freedesktop.portal.Error.InvalidArgument", f"app ID {app_id!r}, not {APP_ID!r}")
        self.apps[sender] = APP_ID

    @dbus.service.method(CAMERA, in_signature="a{sv}", out_signature="o", sender_keyword="sender")
    def AccessCamera(self, options, sender=None):  # noqa: N802
        self.portal_call(sender)
        token = str(options.get("handle_token", "ost"))
        path = f"{PATH}/request/{sender[1:].replace('.', '_')}/{token}"
        request = Request(self.bus, path)
        self.requests.append(request)

        def respond():
            request.Response(dbus.UInt32(0), dbus.Dictionary({}, signature="sv"))
            return False

        GLib.timeout_add(50, respond)
        return dbus.ObjectPath(path)

    @dbus.service.method(CAMERA, in_signature="a{sv}", out_signature="h", sender_keyword="sender")
    def OpenPipeWireRemote(self, options, sender=None):  # noqa: N802
        self.portal_call(sender)
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], "pipewire-0"))
        fd = dbus.types.UnixFd(s.fileno())
        s.close()
        return fd

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ss", out_signature="v")
    def Get(self, interface, prop):  # noqa: N802
        return self.GetAll(interface)[prop]

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):  # noqa: N802
        if interface == CAMERA:
            return {"IsCameraPresent": dbus.Boolean(True), "version": dbus.UInt32(1)}
        if interface == REGISTRY:
            return {"version": dbus.UInt32(1)}
        raise refused("org.freedesktop.DBus.Error.UnknownInterface", f"no interface {interface}")


def main():
    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    name = dbus.service.BusName(NAME, bus)  # noqa: F841 (held while it runs)
    Portal(bus)
    GLib.MainLoop().run()


if __name__ == "__main__":
    main()
