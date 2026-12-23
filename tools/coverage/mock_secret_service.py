# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""The device fixtures' desktop keyring (tools/coverage/fixtures.sh): a
Secret Service (org.freedesktop.secrets, the freedesktop Secret Service API
0.2) on the fixtures' private session bus, as gnome-keyring or KeePassXC
answers OST's keyring store (keyring 4's zbus Secret Service store over the
secret-service crate).

- Sessions: "plain", and "dh-ietf1024-sha256-aes128-cbc-pkcs7" (the one
  OST's store opens): the 1024-bit Second Oakley group, HKDF-SHA256 with no
  salt and no info to a 128-bit AES key, AES-CBC with PKCS#7 padding, the
  IV in the secret's parameters.
- One collection, "login", the "default" alias; items in it with their
  attributes, label, secret and content type. SearchItems, CreateItem
  (replacing an item with the same attributes), GetSecret(s), SetSecret,
  Delete, and the properties the store reads.
- Locking: a locked collection's items are listed as locked and can't be
  read or written (org.freedesktop.Secret.Error.IsLocked). Unlock answers
  with a Prompt; its Prompt() completes shortly after, unlocked or
  dismissed as the control interface says (a person typing the keyring's
  password, or closing the dialog).

A test sets the keyring's state through org.ost.MockSecrets at
/org/ost/MockSecrets on the same name:
- Reset(): unlocked, unlocks when asked, answering, no items.
- SetLocked(b): lock or unlock the collection now.
- SetUnlockAnswer(s): "unlock" or "dismiss" for the next prompts.
- SetRefusing(b): every Secret Service call fails
  (org.freedesktop.DBus.Error.Failed), as a keyring daemon that is broken.
- Forget(a{ss}): remove the items with these attributes (lost from the
  keyring: removed by hand, or another keyring).
- Stored(a{ss}) -> as: the secrets (as text) of the items with these
  attributes, read without unlocking.

Run by fixtures.sh with the fixtures' environment; stops with its bus.
"""

import hashlib
import hmac
import os
import secrets
import time

import dbus
import dbus.mainloop.glib
import dbus.service
from cryptography.hazmat.primitives import padding
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes
from gi.repository import GLib

NAME = "org.freedesktop.secrets"
ROOT = "/org/freedesktop/secrets"
SERVICE = "org.freedesktop.Secret.Service"
COLLECTION = "org.freedesktop.Secret.Collection"
ITEM = "org.freedesktop.Secret.Item"
SESSION = "org.freedesktop.Secret.Session"
PROMPT = "org.freedesktop.Secret.Prompt"
CONTROL = "org.ost.MockSecrets"
CONTROL_PATH = "/org/ost/MockSecrets"
DH = "dh-ietf1024-sha256-aes128-cbc-pkcs7"

# RFC 2409's Second Oakley Group (1024-bit MODP), generator 2.
PRIME = int(
    "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD1"
    "29024E088A67CC74020BBEA63B139B22514A08798E3404DD"
    "EF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245"
    "E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7ED"
    "EE386BFB5A899FA5AE9F24117C4B1FE649286651ECE65381"
    "FFFFFFFFFFFFFFFF",
    16,
)
KEY_BYTES = 128


def error(name, message):
    return dbus.exceptions.DBusException(message, name=name)


def hkdf_sha256(ikm, length):
    """RFC 5869 with no salt (a hash-length of zeros) and no info."""
    prk = hmac.new(b"\0" * 32, ikm, hashlib.sha256).digest()
    out, block, n = b"", b"", 1
    while len(out) < length:
        block = hmac.new(prk, block + bytes([n]), hashlib.sha256).digest()
        out += block
        n += 1
    return out[:length]


class Session(dbus.service.Object):
    def __init__(self, bus, path, key):
        super().__init__(bus, path)
        self.path = path
        # None for a plain session.
        self.key = key

    def seal(self, secret, content_type):
        if self.key is None:
            params, value = b"", secret
        else:
            params = os.urandom(16)
            padder = padding.PKCS7(128).padder()
            plain = padder.update(secret) + padder.finalize()
            enc = Cipher(algorithms.AES(self.key), modes.CBC(params)).encryptor()
            value = enc.update(plain) + enc.finalize()
        return dbus.Struct(
            (
                dbus.ObjectPath(self.path),
                dbus.ByteArray(params),
                dbus.ByteArray(value),
                dbus.String(content_type),
            ),
            signature="oayays",
        )

    def open(self, struct):
        params, value = bytes(struct[1]), bytes(struct[2])
        if self.key is None:
            return value
        dec = Cipher(algorithms.AES(self.key), modes.CBC(params)).decryptor()
        unpadder = padding.PKCS7(128).unpadder()
        return unpadder.update(dec.update(value) + dec.finalize()) + unpadder.finalize()

    @dbus.service.method(SESSION)
    def Close(self):  # noqa: N802 (D-Bus names)
        self.remove_from_connection()


class Prompt(dbus.service.Object):
    def __init__(self, bus, path, keyring, objects):
        super().__init__(bus, path)
        self.keyring = keyring
        self.objects = objects

    @dbus.service.signal(PROMPT, signature="bv")
    def Completed(self, dismissed, result):  # noqa: N802
        pass

    @dbus.service.method(PROMPT, in_signature="s")
    def Prompt(self, window_id):  # noqa: N802
        def answer():
            if self.keyring.unlock_answer == "unlock":
                self.keyring.locked = False
                self.Completed(False, dbus.Array(self.objects, signature="o", variant_level=1))
            else:
                self.Completed(True, dbus.Array([], signature="o", variant_level=1))
            self.remove_from_connection()
            return False

        GLib.timeout_add(50, answer)

    @dbus.service.method(PROMPT)
    def Dismiss(self):  # noqa: N802
        self.Completed(True, dbus.Array([], signature="o", variant_level=1))
        self.remove_from_connection()


class Properties:
    """org.freedesktop.DBus.Properties over a dict of getters."""

    def props(self, interface):
        raise NotImplementedError

    def get_all(self, interface):
        self.keyring.check()
        return dbus.Dictionary({k: get() for k, get in self.props(interface).items()}, signature="sv")


class Item(dbus.service.Object, Properties):
    def __init__(self, bus, path, keyring, attributes, label, secret, content_type):
        super().__init__(bus, path)
        self.path = path
        self.keyring = keyring
        self.attributes = dict(attributes)
        self.label = label
        self.secret = secret
        self.content_type = content_type
        self.created = self.modified = int(time.time())

    def props(self, interface):
        if interface != ITEM:
            raise error("org.freedesktop.DBus.Error.UnknownInterface", interface)
        return {
            "Locked": lambda: dbus.Boolean(self.keyring.locked),
            "Attributes": lambda: dbus.Dictionary(self.attributes, signature="ss"),
            "Label": lambda: dbus.String(self.label),
            "Created": lambda: dbus.UInt64(self.created),
            "Modified": lambda: dbus.UInt64(self.modified),
        }

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ss", out_signature="v")
    def Get(self, interface, prop):  # noqa: N802
        return self.get_all(interface)[prop]

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):  # noqa: N802
        return self.get_all(interface)

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ssv")
    def Set(self, interface, prop, value):  # noqa: N802
        self.keyring.check_unlocked()
        if prop == "Attributes":
            self.attributes = {str(k): str(v) for k, v in value.items()}
        elif prop == "Label":
            self.label = str(value)
        self.modified = int(time.time())

    @dbus.service.method(ITEM, in_signature="o", out_signature="(oayays)")
    def GetSecret(self, session):  # noqa: N802
        self.keyring.check_unlocked()
        return self.keyring.session(session).seal(self.secret, self.content_type)

    @dbus.service.method(ITEM, in_signature="(oayays)")
    def SetSecret(self, secret):  # noqa: N802
        self.keyring.check_unlocked()
        self.secret = self.keyring.session(secret[0]).open(secret)
        self.content_type = str(secret[3])
        self.modified = int(time.time())

    @dbus.service.method(ITEM, out_signature="o")
    def Delete(self):  # noqa: N802
        self.keyring.check_unlocked()
        self.keyring.remove(self)
        return dbus.ObjectPath("/")


class Collection(dbus.service.Object, Properties):
    def __init__(self, bus, path, keyring):
        super().__init__(bus, path)
        self.path = path
        self.keyring = keyring
        self.created = int(time.time())

    def props(self, interface):
        if interface != COLLECTION:
            raise error("org.freedesktop.DBus.Error.UnknownInterface", interface)
        return {
            "Items": lambda: dbus.Array([i.path for i in self.keyring.items], signature="o"),
            "Label": lambda: dbus.String("Login"),
            "Locked": lambda: dbus.Boolean(self.keyring.locked),
            "Created": lambda: dbus.UInt64(self.created),
            "Modified": lambda: dbus.UInt64(self.created),
        }

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ss", out_signature="v")
    def Get(self, interface, prop):  # noqa: N802
        return self.get_all(interface)[prop]

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):  # noqa: N802
        return self.get_all(interface)

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ssv")
    def Set(self, interface, prop, value):  # noqa: N802
        self.keyring.check_unlocked()

    @dbus.service.method(COLLECTION, in_signature="a{ss}", out_signature="ao")
    def SearchItems(self, attributes):  # noqa: N802
        self.keyring.check()
        return dbus.Array([i.path for i in self.keyring.matching(attributes)], signature="o")

    @dbus.service.method(COLLECTION, in_signature="a{sv}(oayays)b", out_signature="oo")
    def CreateItem(self, properties, secret, replace):  # noqa: N802
        self.keyring.check_unlocked()
        attributes = {
            str(k): str(v) for k, v in properties.get(f"{ITEM}.Attributes", {}).items()
        }
        label = str(properties.get(f"{ITEM}.Label", ""))
        value = self.keyring.session(secret[0]).open(secret)
        same = [i for i in self.keyring.items if i.attributes == attributes]
        if replace and same:
            item = same[0]
            item.label, item.secret, item.content_type = label, value, str(secret[3])
            item.modified = int(time.time())
        else:
            item = self.keyring.add(attributes, label, value, str(secret[3]))
        return item.path, dbus.ObjectPath("/")

    @dbus.service.method(COLLECTION, out_signature="o")
    def Delete(self):  # noqa: N802
        raise error("org.freedesktop.DBus.Error.NotSupported", "the default collection stays")


class Keyring(dbus.service.Object):
    def __init__(self, bus):
        super().__init__(bus, ROOT)
        self.bus = bus
        self.counter = 0
        self.sessions = {}
        self.collection = Collection(bus, f"{ROOT}/collection/login", self)
        self.items = []
        self.reset()

    def reset(self):
        for i in list(self.items):
            self.remove(i)
        self.locked = False
        self.unlock_answer = "unlock"
        self.refusing = False

    def next_path(self, kind):
        self.counter += 1
        return f"{ROOT}/{kind}/{self.counter}"

    def check(self):
        if self.refusing:
            raise error("org.freedesktop.DBus.Error.Failed", "the keyring daemon failed")

    def check_unlocked(self):
        self.check()
        if self.locked:
            raise error("org.freedesktop.Secret.Error.IsLocked", "the collection is locked")

    def session(self, path):
        s = self.sessions.get(str(path))
        if s is None:
            raise error("org.freedesktop.Secret.Error.NoSession", f"no session {path}")
        return s

    def matching(self, attributes):
        want = {str(k): str(v) for k, v in attributes.items()}
        return [i for i in self.items if all(i.attributes.get(k) == v for k, v in want.items())]

    def add(self, attributes, label, secret, content_type):
        path = f"{self.collection.path}/{self.next_path('item').rsplit('/', 1)[1]}"
        item = Item(self.bus, path, self, attributes, label, secret, content_type)
        self.items.append(item)
        return item

    def remove(self, item):
        self.items.remove(item)
        item.remove_from_connection()

    @dbus.service.method(SERVICE, in_signature="sv", out_signature="vo")
    def OpenSession(self, algorithm, value):  # noqa: N802
        self.check()
        path = self.next_path("session")
        if algorithm == "plain":
            self.sessions[path] = Session(self.bus, path, None)
            return dbus.String("", variant_level=1), dbus.ObjectPath(path)
        if algorithm != DH:
            raise error("org.freedesktop.DBus.Error.NotSupported", f"algorithm {algorithm}")
        theirs = int.from_bytes(bytes(value), "big")
        private = secrets.randbelow(PRIME - 3) + 2
        public = pow(2, private, PRIME)
        shared = pow(theirs, private, PRIME).to_bytes(KEY_BYTES, "big")
        self.sessions[path] = Session(self.bus, path, hkdf_sha256(shared, 16))
        return (
            dbus.ByteArray(public.to_bytes(KEY_BYTES, "big"), variant_level=1),
            dbus.ObjectPath(path),
        )

    @dbus.service.method(SERVICE, in_signature="a{sv}s", out_signature="oo")
    def CreateCollection(self, properties, alias):  # noqa: N802
        self.check()
        return dbus.ObjectPath(self.collection.path), dbus.ObjectPath("/")

    @dbus.service.method(SERVICE, in_signature="a{ss}", out_signature="aoao")
    def SearchItems(self, attributes):  # noqa: N802
        self.check()
        found = [i.path for i in self.matching(attributes)]
        unlocked, locked = ([], found) if self.locked else (found, [])
        return dbus.Array(unlocked, signature="o"), dbus.Array(locked, signature="o")

    @dbus.service.method(SERVICE, in_signature="ao", out_signature="aoo")
    def Unlock(self, objects):  # noqa: N802
        self.check()
        if not self.locked:
            return dbus.Array(objects, signature="o"), dbus.ObjectPath("/")
        path = self.next_path("prompt")
        Prompt(self.bus, path, self, list(objects))
        return dbus.Array([], signature="o"), dbus.ObjectPath(path)

    @dbus.service.method(SERVICE, in_signature="ao", out_signature="aoo")
    def Lock(self, objects):  # noqa: N802
        self.check()
        self.locked = True
        return dbus.Array(objects, signature="o"), dbus.ObjectPath("/")

    @dbus.service.method(SERVICE, in_signature="aoo", out_signature="a{o(oayays)}")
    def GetSecrets(self, items, session):  # noqa: N802
        self.check_unlocked()
        s = self.session(session)
        out = {}
        for i in self.items:
            if i.path in [str(p) for p in items]:
                out[dbus.ObjectPath(i.path)] = s.seal(i.secret, i.content_type)
        return dbus.Dictionary(out, signature="o(oayays)")

    @dbus.service.method(SERVICE, in_signature="s", out_signature="o")
    def ReadAlias(self, name):  # noqa: N802
        self.check()
        return dbus.ObjectPath(self.collection.path if name == "default" else "/")

    @dbus.service.method(SERVICE, in_signature="so")
    def SetAlias(self, name, collection):  # noqa: N802
        self.check()

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ss", out_signature="v")
    def Get(self, interface, prop):  # noqa: N802
        return self.GetAll(interface)[prop]

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):  # noqa: N802
        self.check()
        if interface != SERVICE:
            raise error("org.freedesktop.DBus.Error.UnknownInterface", interface)
        return {"Collections": dbus.Array([self.collection.path], signature="o")}


class Control(dbus.service.Object):
    def __init__(self, bus, keyring):
        super().__init__(bus, CONTROL_PATH)
        self.keyring = keyring

    @dbus.service.method(CONTROL)
    def Reset(self):  # noqa: N802
        self.keyring.reset()

    @dbus.service.method(CONTROL, in_signature="b")
    def SetLocked(self, locked):  # noqa: N802
        self.keyring.locked = bool(locked)

    @dbus.service.method(CONTROL, in_signature="s")
    def SetUnlockAnswer(self, answer):  # noqa: N802
        if answer not in ("unlock", "dismiss"):
            raise error("org.freedesktop.DBus.Error.InvalidArgs", f"answer {answer!r}")
        self.keyring.unlock_answer = str(answer)

    @dbus.service.method(CONTROL, in_signature="b")
    def SetRefusing(self, refusing):  # noqa: N802
        self.keyring.refusing = bool(refusing)

    @dbus.service.method(CONTROL, in_signature="a{ss}")
    def Forget(self, attributes):  # noqa: N802
        for i in self.keyring.matching(attributes):
            self.keyring.remove(i)

    @dbus.service.method(CONTROL, in_signature="a{ss}", out_signature="as")
    def Stored(self, attributes):  # noqa: N802
        return dbus.Array(
            [i.secret.decode("utf-8", "replace") for i in self.keyring.matching(attributes)],
            signature="s",
        )


def main():
    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    name = dbus.service.BusName(NAME, bus)  # noqa: F841 (held while it runs)
    Control(bus, Keyring(bus))
    GLib.MainLoop().run()


if __name__ == "__main__":
    main()
