# ostcast: a ScreenCast portal backend for tests (WSLg)

WSLg's compositor has no ScreenCast portal backend, so OST's screen share has no portal there.

ostcast is a test backend (`org.freedesktop.impl.portal.ScreenCast`). xdg-desktop-portal passes it
the app's Start, and it answers without a picker, with a PipeWire node playing a test pattern:
SMPTE bars scrolling, `ball`, or `file:` an image or video, at 1920x1080 BGRx.

Everything else is the real path: the portal's session, restore tokens (`OST_SCREENCAST_RESTORE`
works), OpenPipeWireRemote and the PipeWire stream. The node's role is Screen, so OST's camera list
ignores it.

```
ostcast.sh enable [--pattern smpte|ball|file:PATH] [--size WxH]   # before the share test
ostcast.sh disable                                                # after it, always
ostcast.sh status | selftest
```

It's disabled by default.

- **`enable`:**
  - Installs `/usr/share/xdg-desktop-portal/portals/ostcast.portal` (sudo), a D-Bus service file,
    and a `~/.config/xdg-desktop-portal/portals.conf` that names it for ScreenCast only.
  - Restarts xdg-desktop-portal.
  - Checks the portal gained exactly ScreenCast, and reverts otherwise.
- **`disable`:** removes all three and restarts the portal again.
- **Your own config:** it refuses to touch a `portals.conf` it didn't write.

Needs xdg-desktop-portal, python3-dbus, python3-gi, PipeWire and gstreamer1.0-pipewire.

`ostcast.sh selftest` runs the portal flow as ashpd runs it:
1. session;
2. sources with persist mode 2;
3. start;
4. restore token;
5. OpenPipeWireRemote.

It then takes 10 frames from the stream, checks the colour bars move, and disables itself. It passed
in a test PC's WSL.
