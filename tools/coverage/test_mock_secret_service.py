# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Self-test of mock_secret_service.py (the Coverage job runs it).

Starts the mock on a private session bus and checks what OST's keyring
store relies on: an encrypted (dh-ietf1024-sha256-aes128-cbc-pkcs7) session
whose secrets round-trip, CreateItem replacing an item with the same
attributes, a locked collection's items listed as locked and unreadable, an
Unlock prompt that completes unlocked or dismissed as told, and the control
interface's Forget and SetRefusing. Needs dbus-daemon, python3-dbus,
python3-gi and python3-cryptography.

    python3 -I tools/coverage/test_mock_secret_service.py
"""

import os
import secrets
import socket
import subprocess
import sys
import tempfile
import time

import dbus
import dbus.mainloop.glib
from cryptography.hazmat.primitives import padding
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes
from gi.repository import GLib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mock_secret_service import KEY_BYTES, PRIME, hkdf_sha256  # noqa: E402

NAME = "org.freedesktop.secrets"
ROOT = "/org/freedesktop/secrets"
SERVICE = "org.freedesktop.Secret.Service"
COLLECTION = "org.freedesktop.Secret.Collection"
ITEM = "org.freedesktop.Secret.Item"
PROMPT = "org.freedesktop.Secret.Prompt"
CONTROL = "org.ost.MockSecrets"


def fail(why):
    sys.exit(f"test_mock_secret_service: {why}")


def wait_for(what, ready, seconds=10):
    deadline = time.monotonic() + seconds
    while not ready():
        if time.monotonic() > deadline:
            fail(f"{what} didn't come up")
        time.sleep(0.05)


def refused_with(call, name):
    try:
        call()
    except dbus.exceptions.DBusException as e:
        if e.get_dbus_name() != name:
            fail(f"refused with {e.get_dbus_name()}, wanted {name}: {e}")
        return
    fail(f"not refused, wanted {name}")


class Client:
    """The secret-service crate's side: a DH session, then items."""

    def __init__(self, bus):
        self.bus = bus
        self.service = dbus.Interface(bus.get_object(NAME, ROOT), SERVICE)
        private = secrets.randbelow(PRIME - 3) + 2
        public = pow(2, private, PRIME).to_bytes(KEY_BYTES, "big")
        output, self.session = self.service.OpenSession(
            "dh-ietf1024-sha256-aes128-cbc-pkcs7", dbus.ByteArray(public, variant_level=1)
        )
        shared = pow(int.from_bytes(bytes(output), "big"), private, PRIME).to_bytes(KEY_BYTES, "big")
        self.key = hkdf_sha256(shared, 16)
        self.collection = self.service.ReadAlias("default")

    def seal(self, text):
        iv = os.urandom(16)
        padder = padding.PKCS7(128).padder()
        plain = padder.update(text.encode()) + padder.finalize()
        enc = Cipher(algorithms.AES(self.key), modes.CBC(iv)).encryptor()
        return dbus.Struct(
            (self.session, dbus.ByteArray(iv), dbus.ByteArray(enc.update(plain) + enc.finalize()), "text/plain"),
            signature="oayays",
        )

    def open(self, secret):
        dec = Cipher(algorithms.AES(self.key), modes.CBC(bytes(secret[1]))).decryptor()
        unpadder = padding.PKCS7(128).unpadder()
        return (unpadder.update(dec.update(bytes(secret[2])) + dec.finalize()) + unpadder.finalize()).decode()

    def create(self, attributes, text):
        props = dbus.Dictionary(
            {
                f"{ITEM}.Label": dbus.String("OST", variant_level=1),
                f"{ITEM}.Attributes": dbus.Dictionary(attributes, signature="ss", variant_level=1),
            },
            signature="sv",
        )
        collection = dbus.Interface(self.bus.get_object(NAME, self.collection), COLLECTION)
        item, _ = collection.CreateItem(props, self.seal(text), True)
        return item

    def read(self, item):
        return self.open(dbus.Interface(self.bus.get_object(NAME, item), ITEM).GetSecret(self.session))

    def unlock(self, objects):
        """Unlock, answering the prompt: (dismissed, unlocked)."""
        unlocked, prompt = self.service.Unlock(dbus.Array(objects, signature="o"))
        if prompt == "/":
            return False, list(unlocked)
        loop, got = GLib.MainLoop(), []

        def completed(dismissed, result):
            got.append((bool(dismissed), [str(o) for o in result]))
            loop.quit()

        self.bus.add_signal_receiver(completed, "Completed", PROMPT, NAME, prompt)
        dbus.Interface(self.bus.get_object(NAME, prompt), PROMPT).Prompt("")
        GLib.timeout_add(5000, loop.quit)
        loop.run()
        if not got:
            fail("the prompt never completed")
        return got[0]


def checks(address):
    bus = dbus.bus.BusConnection(address)
    control = dbus.Interface(bus.get_object(NAME, "/org/ost/MockSecrets"), CONTROL)
    c = Client(bus)
    who = {"service": "ost", "username": "teams-tokens"}
    item = c.create(who, '{"refresh_token":"one"}')
    if c.read(item) != '{"refresh_token":"one"}':
        fail("the secret didn't round-trip")
    if c.create(who, "two") != item or c.read(item) != "two":
        fail("CreateItem didn't replace the item with the same attributes")
    if list(control.Stored(who)) != ["two"]:
        fail("Stored doesn't show the secret")

    # Locked: listed as locked, unreadable; a dismissed prompt leaves it so.
    control.SetLocked(True)
    unlocked, locked = c.service.SearchItems(who)
    if list(unlocked) or [str(p) for p in locked] != [str(item)]:
        fail("a locked collection's item isn't listed as locked")
    refused_with(lambda: c.read(item), "org.freedesktop.Secret.Error.IsLocked")
    control.SetUnlockAnswer("dismiss")
    if c.unlock([item]) != (True, []):
        fail("a dismissed prompt didn't say so")
    refused_with(lambda: c.read(item), "org.freedesktop.Secret.Error.IsLocked")
    control.SetUnlockAnswer("unlock")
    if c.unlock([item]) != (False, [str(item)]):
        fail("an answered prompt didn't unlock")
    if c.read(item) != "two":
        fail("unlocked, the secret isn't readable")

    # Lost, then a keyring that fails every call.
    control.Forget(who)
    if list(c.service.SearchItems(who)[0]):
        fail("a forgotten item is still found")
    control.SetRefusing(True)
    refused_with(lambda: c.service.SearchItems(who), "org.freedesktop.DBus.Error.Failed")
    control.Reset()
    if list(c.service.SearchItems(who)[0]):
        fail("Reset kept items")


def main():
    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    with tempfile.TemporaryDirectory() as run:
        address = f"unix:path={run}/bus"
        env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, XDG_RUNTIME_DIR=run)
        procs = []
        try:
            procs.append(
                subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--nopidfile", f"--address={address}"])
            )
            # (Its socket's file is there before it listens.)
            wait_for("the bus", lambda: socket.socket(socket.AF_UNIX).connect_ex(f"{run}/bus") == 0)
            procs.append(
                subprocess.Popen([sys.executable, "-I", os.path.join(HERE, "mock_secret_service.py")], env=env)
            )
            watcher = dbus.bus.BusConnection(address)
            wait_for("the mock Secret Service", lambda: watcher.name_has_owner(NAME))
            checks(address)
        finally:
            for p in reversed(procs):
                p.terminate()
                p.wait()
    print("test_mock_secret_service: ok")


if __name__ == "__main__":
    main()
