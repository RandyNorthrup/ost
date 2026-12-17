# notifycap: a notification capture server

WSL's session bus and a compositor sandbox's private bus have no notification server. So OST's
desktop notifications (GNOME Wayland, or `OST_SYSTEM_NOTIFICATIONS=1`) go nowhere there.

notifycap owns `org.freedesktop.Notifications` on that bus. It records every notification as JSON
and clicks, closes or inhibits on command:

```
notifycap.py serve [--log FILE] [--inhibited] &   # refuses (exit 3) if a server already owns the name
notifycap.py wait --match "OST Test 2" --timeout 60   # the next matching notification, as JSON
notifycap.py invoke <id> [default|join|...]       # ActivationToken + ActionInvoked + closed (2)
notifycap.py close <id> [1|2|3]   notifycap.py inhibit on|off   notifycap.py list|last
notifycap.py selftest                             # on a private bus
```

It also offers KDE's `Inhibited` property, which OST reads for Do Not Disturb. Stop it after your
run: a WSL user bus is shared by everything in that distro.

Needs python3-dbus and python3-gi.

`notifycap.py selftest` covers capture with actions and hints, replaces_id, invoke signals in
order, Inhibited, and the log. It passed on Arch Linux and in a test PC's WSL.
