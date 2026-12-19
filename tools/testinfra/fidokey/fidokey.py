#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""fidokey.py: a virtual FIDO2 security key (CTAP2.0, PIN protocol 1, resident credentials, ES256)
that the kernel sees as a real USB HID key: it is served over USB/IP through vhci_hcd (no uhid
needed, so it works in WSL), and appears as /dev/hidrawN to browsers and QtWebEngine.

  sudo fidokey.py serve --state FILE --owner USER [--touch auto|manual|deny] [--touch-delay MS]
                       [--transport auto|usbip|uhid]   (auto: USB/IP through vhci_hcd when the kernel
                       has it, else uhid; both give a real /dev/hidrawN)
      attach the key and serve it until `stop`; the hidraw node and control socket are given to
      USER; events (each CTAP command and its result) go to FILE's .events.jsonl
  fidokey.py ctl touch | mode auto [MS] | mode manual | mode deny | status | creds | replug |
                 preset-pin PIN | clear-pin | wipe | stop
      touch: the user touches the key (manual mode); replug: unplug and plug in again (a power
      cycle: PIN soft block cleared); preset-pin: a PIN already set, for "enter your PIN" tests

Touch modes: auto (touched MS after the request, default 300), manual (waits for `ctl touch`, up to
30 s, then CTAP2_ERR_USER_ACTION_TIMEOUT), deny (never). While waiting it sends KEEPALIVE
UPNEEDED, and a CTAPHID CANCEL ends the wait with CTAP2_ERR_KEEPALIVE_CANCEL.

Test key only: the credentials' private keys sit in the state file (mode 0600)."""

import base64
import hashlib
import hmac
import json
import os
import queue
import secrets
import socket
import struct
import subprocess
import sys
import threading
import time

VID, PID = 0x1209, 0x0001  # pid.codes test VID/PID
CTL = "/run/ost-fidokey/ctl.sock"
VHCI = "/sys/devices/platform/vhci_hcd.0"

# ---------------------------------------------------------------- CBOR (the subset CTAP2 uses)


def cbor_enc(v):
    def head(major, n):
        if n < 24:
            return bytes([major << 5 | n])
        for ai, fmt in ((24, ">B"), (25, ">H"), (26, ">I"), (27, ">Q")):
            if n < 1 << (8 * struct.calcsize(fmt)):
                return bytes([major << 5 | ai]) + struct.pack(fmt, n)
        raise ValueError("too big")

    if v is True:
        return b"\xf5"
    if v is False:
        return b"\xf4"
    if v is None:
        return b"\xf6"
    if isinstance(v, int):
        return head(0, v) if v >= 0 else head(1, -1 - v)
    if isinstance(v, (bytes, bytearray)):
        return head(2, len(v)) + bytes(v)
    if isinstance(v, str):
        b = v.encode()
        return head(3, len(b)) + b
    if isinstance(v, (list, tuple)):
        return head(4, len(v)) + b"".join(cbor_enc(x) for x in v)
    if isinstance(v, dict):
        items = sorted(
            ((cbor_enc(k), cbor_enc(x)) for k, x in v.items()),
            key=lambda kv: (len(kv[0]), kv[0]),
        )
        return head(5, len(items)) + b"".join(k + x for k, x in items)
    raise TypeError(type(v))


def cbor_dec(data, i=0):
    """(value, next index)"""
    ib = data[i]
    major, ai = ib >> 5, ib & 31
    i += 1
    if ai < 24:
        n = ai
    elif ai in (24, 25, 26, 27):
        size = 1 << (ai - 24)
        n = int.from_bytes(data[i : i + size], "big")
        i += size
    else:
        raise ValueError("indefinite length")
    if major == 0:
        return n, i
    if major == 1:
        return -1 - n, i
    if major == 2:
        return bytes(data[i : i + n]), i + n
    if major == 3:
        return bytes(data[i : i + n]).decode(), i + n
    if major == 4:
        out = []
        for _ in range(n):
            x, i = cbor_dec(data, i)
            out.append(x)
        return out, i
    if major == 5:
        out = {}
        for _ in range(n):
            k, i = cbor_dec(data, i)
            out[k], i = cbor_dec(data, i)
        return out, i
    if major == 6:
        return cbor_dec(data, i)
    if major == 7:
        return {20: False, 21: True, 22: None, 23: None}.get(ai), i
    raise ValueError("cbor")


# ---------------------------------------------------------------- crypto


def crypto():
    from cryptography.hazmat.primitives import hashes, serialization
    from cryptography.hazmat.primitives.asymmetric import ec
    from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes

    return hashes, serialization, ec, Cipher, algorithms, modes


def cose_pub(pub, alg=-7):
    n = pub.public_numbers()
    return {
        1: 2,
        3: alg,
        -1: 1,
        -2: n.x.to_bytes(32, "big"),
        -3: n.y.to_bytes(32, "big"),
    }


def aes(key, data, decrypt):
    _, _, _, Cipher, algorithms, modes = crypto()
    c = Cipher(algorithms.AES(key), modes.CBC(b"\0" * 16))
    o = c.decryptor() if decrypt else c.encryptor()
    return o.update(data) + o.finalize()


def mac16(key, data):
    return hmac.new(key, data, hashlib.sha256).digest()[:16]


# CTAP2 status codes
OK, INVALID_CMD, INVALID_PAR, INVALID_LEN, INVALID_SEQ, CHANNEL_BUSY = (
    0x00,
    0x01,
    0x02,
    0x03,
    0x04,
    0x06,
)
INVALID_CBOR, MISSING_PARAM, CRED_EXCLUDED, UNSUPPORTED_ALG = 0x12, 0x14, 0x19, 0x26
UNSUPPORTED_OPTION, INVALID_OPTION, KEEPALIVE_CANCEL, NO_CREDENTIALS = (
    0x2B,
    0x2C,
    0x2D,
    0x2E,
)
USER_ACTION_TIMEOUT, NOT_ALLOWED, PIN_INVALID, PIN_BLOCKED, PIN_AUTH_INVALID = (
    0x2F,
    0x30,
    0x31,
    0x32,
    0x33,
)
PIN_AUTH_BLOCKED, PIN_NOT_SET, PIN_REQUIRED, PIN_POLICY_VIOLATION = (
    0x34,
    0x35,
    0x36,
    0x37,
)


class CtapError(Exception):
    def __init__(self, code, what=""):
        super().__init__(what)
        self.code, self.what = code, what


# ---------------------------------------------------------------- the authenticator


class Authenticator:
    def __init__(self, state_path, owner_uid, owner_gid):
        self.path, self.uid, self.gid = state_path, owner_uid, owner_gid
        self.lock = threading.Lock()
        self.touch_mode, self.touch_delay = "auto", 0.3
        self.touched = threading.Event()
        self.cancel = threading.Event()
        self.keepalive = None  # set by the transport: keepalive(status)
        self.load()
        self.power_cycle()

    def load(self):
        try:
            with open(self.path, encoding="utf-8") as f:
                self.s = json.load(f)
        except FileNotFoundError:
            self.s = {
                "aaguid": secrets.token_hex(16),
                "pin_hash": None,
                "retries": 8,
                "counter": 0,
                "creds": [],
            }
            self.save()

    def save(self):
        tmp = self.path + ".tmp"
        fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            json.dump(self.s, f, indent=1)
        os.chown(tmp, self.uid, self.gid)
        os.replace(tmp, self.path)

    def event(self, **e):
        e["time"] = round(time.time(), 3)
        try:
            with open(self.path + ".events.jsonl", "a", encoding="utf-8") as f:
                f.write(json.dumps(e) + "\n")
            os.chown(self.path + ".events.jsonl", self.uid, self.gid)
        except OSError as x:  # the log must never stop the key
            print(f"fidokey: event log: {x}", file=sys.stderr, flush=True)

    def forget_pin_state(self):
        """What a reset or a new PIN must not carry over: the soft PIN block, the pinToken a client
        may still hold, and the rest of a multi-account answer."""
        self.consecutive = 0
        self.pin_token = secrets.token_bytes(32)
        self.next_assertions = None

    def power_cycle(self):
        _, _, ec, *_ = crypto()
        self.ka = ec.generate_private_key(ec.SECP256R1())
        self.pin_token = secrets.token_bytes(32)
        self.consecutive = 0
        self.next_assertions = None

    # -- user presence
    def wait_touch(self):
        if self.touch_mode == "auto":
            end = time.time() + self.touch_delay
        else:
            self.touched.clear()
            end = time.time() + 30
        while True:
            if self.cancel.is_set():
                raise CtapError(KEEPALIVE_CANCEL, "cancelled while waiting for touch")
            if self.touch_mode == "auto" and time.time() >= end:
                break
            if self.touch_mode == "manual" and self.touched.is_set():
                break
            if time.time() >= end and self.touch_mode != "auto":
                raise CtapError(USER_ACTION_TIMEOUT, "no touch")
            if self.keepalive:
                self.keepalive(2)
            time.sleep(0.1)
        self.event(what="touched")

    # -- CTAP2 commands
    def handle(self, cmd, params):
        name = {
            1: "makeCredential",
            2: "getAssertion",
            4: "getInfo",
            6: "clientPIN",
            7: "reset",
            8: "getNextAssertion",
        }.get(cmd)
        if not name:
            raise CtapError(INVALID_CMD, f"command {cmd}")
        return getattr(self, name)(params or {})

    def getInfo(self, p):
        return {
            1: ["FIDO_2_0"],
            2: [],
            3: bytes.fromhex(self.s["aaguid"]),
            4: {
                "rk": True,
                "up": True,
                "plat": False,
                "clientPin": self.s["pin_hash"] is not None,
            },
            5: 1200,
            6: [1],
        }

    def check_pin_auth(self, p, cdh, k_auth, k_proto):
        """True when a valid pinAuth came; raises for a bad or required one."""
        auth = p.get(k_auth)
        if auth is not None and len(auth) == 0:
            # "touch to select": a touch, then whether a PIN is set
            self.wait_touch()
            raise CtapError(
                PIN_INVALID if self.s["pin_hash"] else PIN_NOT_SET, "selection touch"
            )
        if auth is None:
            return False
        if p.get(k_proto) != 1:
            raise CtapError(INVALID_PAR, "pin protocol")
        if not hmac.compare_digest(mac16(self.pin_token, cdh), auth):
            raise CtapError(PIN_AUTH_INVALID, "pinAuth")
        return True

    def makeCredential(self, p):
        cdh, rp, user, algs = p.get(1), p.get(2), p.get(3), p.get(4)
        if cdh is None or rp is None or user is None or algs is None:
            raise CtapError(MISSING_PARAM)
        opts = p.get(7) or {}
        if opts.get("uv"):
            raise CtapError(UNSUPPORTED_OPTION, "uv")
        if "up" in opts:
            raise CtapError(INVALID_OPTION, "up")
        if not any(a.get("alg") == -7 and a.get("type") == "public-key" for a in algs):
            raise CtapError(UNSUPPORTED_ALG)
        rpid = rp["id"]
        excluded = {
            base64.b64decode(c["id"]) for c in self.s["creds"] if c["rp"] == rpid
        }
        uv = self.check_pin_auth(p, cdh, 8, 9)
        if self.s["pin_hash"] and not uv:
            raise CtapError(PIN_REQUIRED)
        if any(e.get("id") in excluded for e in p.get(5) or []):
            self.wait_touch()
            raise CtapError(CRED_EXCLUDED)
        self.wait_touch()
        hashes, serialization, ec, *_ = crypto()
        key = ec.generate_private_key(ec.SECP256R1())
        cid = secrets.token_bytes(32)
        rk = bool(opts.get("rk"))
        if rk:
            self.s["creds"] = [
                c
                for c in self.s["creds"]
                if not (
                    c["rk"]
                    and c["rp"] == rpid
                    and c["user"]["id"] == base64.b64encode(user["id"]).decode()
                )
            ]
        self.s["creds"].append(
            {
                "id": base64.b64encode(cid).decode(),
                "rp": rpid,
                "rk": rk,
                "user": {
                    "id": base64.b64encode(user["id"]).decode(),
                    "name": user.get("name"),
                    "displayName": user.get("displayName"),
                },
                "key": key.private_bytes(
                    serialization.Encoding.PEM,
                    serialization.PrivateFormat.PKCS8,
                    serialization.NoEncryption(),
                ).decode(),
                "created": time.time(),
            }
        )
        self.s["counter"] += 1
        self.save()
        flags = 0x01 | (0x04 if uv else 0) | 0x40
        auth_data = (
            hashlib.sha256(rpid.encode()).digest()
            + bytes([flags])
            + struct.pack(">I", self.s["counter"])
            + bytes.fromhex(self.s["aaguid"])
            + struct.pack(">H", len(cid))
            + cid
            + cbor_enc(cose_pub(key.public_key()))
        )
        sig = key.sign(auth_data + cdh, ec.ECDSA(hashes.SHA256()))
        self.event(what="makeCredential", rp=rpid, user=user.get("name"), rk=rk, uv=uv)
        return {1: "packed", 2: auth_data, 3: {"alg": -7, "sig": sig}}

    def assertion(self, cred, rpid, cdh, up, uv, count=None):
        hashes, serialization, ec, *_ = crypto()
        key = serialization.load_pem_private_key(cred["key"].encode(), None)
        self.s["counter"] += 1
        self.save()
        flags = (0x01 if up else 0) | (0x04 if uv else 0)
        auth_data = (
            hashlib.sha256(rpid.encode()).digest()
            + bytes([flags])
            + struct.pack(">I", self.s["counter"])
        )
        out = {
            1: {"id": base64.b64decode(cred["id"]), "type": "public-key"},
            2: auth_data,
            3: key.sign(auth_data + cdh, ec.ECDSA(hashes.SHA256())),
        }
        if cred["rk"]:
            u = {"id": base64.b64decode(cred["user"]["id"])}
            if uv:
                u.update(
                    {
                        k: cred["user"][k]
                        for k in ("name", "displayName")
                        if cred["user"].get(k)
                    }
                )
            out[4] = u
        if count:
            out[5] = count
        return out

    def getAssertion(self, p):
        rpid, cdh = p.get(1), p.get(2)
        if rpid is None or cdh is None:
            raise CtapError(MISSING_PARAM)
        opts = p.get(5) or {}
        if opts.get("uv"):
            raise CtapError(UNSUPPORTED_OPTION, "uv")
        if "rk" in opts:
            raise CtapError(INVALID_OPTION, "rk")
        up = opts.get("up", True)
        allow = [e.get("id") for e in p.get(3) or []]
        if allow:
            creds = [
                c
                for c in self.s["creds"]
                if c["rp"] == rpid and base64.b64decode(c["id"]) in allow
            ]
        else:
            creds = sorted(
                (c for c in self.s["creds"] if c["rp"] == rpid and c["rk"]),
                key=lambda c: -c["created"],
            )
        uv = self.check_pin_auth(p, cdh, 6, 7)
        if not creds:
            if up:
                self.wait_touch()
            raise CtapError(NO_CREDENTIALS)
        if up:
            self.wait_touch()
        self.next_assertions = (
            (creds[1:], rpid, cdh, up, uv, time.time())
            if not allow and len(creds) > 1
            else None
        )
        self.event(what="getAssertion", rp=rpid, credentials=len(creds), uv=uv, up=up)
        return self.assertion(
            creds[0],
            rpid,
            cdh,
            up,
            uv,
            len(creds) if not allow and len(creds) > 1 else None,
        )

    def getNextAssertion(self, p):
        n = self.next_assertions
        if not n or not n[0] or time.time() - n[5] > 30:
            raise CtapError(NOT_ALLOWED, "no next assertion")
        cred = n[0].pop(0)
        self.event(what="getNextAssertion", rp=n[1])
        return self.assertion(cred, n[1], n[2], n[3], n[4])

    def shared_secret(self, cose):
        _, _, ec, *_ = crypto()
        peer = ec.EllipticCurvePublicNumbers(
            int.from_bytes(cose[-2], "big"),
            int.from_bytes(cose[-3], "big"),
            ec.SECP256R1(),
        ).public_key()
        return hashlib.sha256(self.ka.exchange(ec.ECDH(), peer)).digest()

    def check_pin_hash(self, secret, pin_hash_enc):
        if self.s["retries"] <= 0:
            raise CtapError(PIN_BLOCKED)
        if self.consecutive >= 3:
            raise CtapError(PIN_AUTH_BLOCKED, "soft block: replug")
        self.s["retries"] -= 1
        self.save()
        if not hmac.compare_digest(
            aes(secret, pin_hash_enc, True), bytes.fromhex(self.s["pin_hash"])
        ):
            _, _, ec, *_ = crypto()
            self.ka = ec.generate_private_key(ec.SECP256R1())
            self.consecutive += 1
            self.event(
                what="wrong PIN",
                retries=self.s["retries"],
                consecutive=self.consecutive,
            )
            if self.s["retries"] <= 0:
                raise CtapError(PIN_BLOCKED)
            if self.consecutive >= 3:
                raise CtapError(PIN_AUTH_BLOCKED)
            raise CtapError(PIN_INVALID)
        self.s["retries"], self.consecutive = 8, 0
        self.save()

    def set_new_pin(self, secret, new_pin_enc):
        pin = aes(secret, new_pin_enc, True).rstrip(b"\0")
        if len(new_pin_enc) < 64 or len(pin) < 4:
            raise CtapError(PIN_POLICY_VIOLATION)
        self.s["pin_hash"], self.s["retries"] = (
            hashlib.sha256(pin).digest()[:16].hex(),
            8,
        )
        self.save()
        # (a new PIN: a pinToken issued before it must not authorise anything after it)
        self.pin_token = secrets.token_bytes(32)

    def clientPIN(self, p):
        if p.get(1) != 1:
            raise CtapError(INVALID_PAR, "pin protocol")
        sub = p.get(2)
        if sub == 1:
            return {3: self.s["retries"]}
        if sub == 2:
            return {1: cose_pub(self.ka.public_key(), -25)}
        if sub not in (3, 4, 5) or 3 not in p:
            raise CtapError(MISSING_PARAM if sub in (3, 4, 5) else INVALID_PAR)
        secret = self.shared_secret(p[3])
        if sub == 3:
            if self.s["pin_hash"]:
                raise CtapError(NOT_ALLOWED, "PIN already set")
            if not hmac.compare_digest(mac16(secret, p[5]), p[4]):
                raise CtapError(PIN_AUTH_INVALID)
            self.set_new_pin(secret, p[5])
            self.event(what="setPIN")
            return None
        if not self.s["pin_hash"]:
            raise CtapError(PIN_NOT_SET)
        if sub == 4:
            if not hmac.compare_digest(mac16(secret, p[5] + p[6]), p[4]):
                raise CtapError(PIN_AUTH_INVALID)
            self.check_pin_hash(secret, p[6])
            self.set_new_pin(secret, p[5])
            self.event(what="changePIN")
            return None
        self.check_pin_hash(secret, p[6])
        self.pin_token = secrets.token_bytes(32)
        self.event(what="getPINToken")
        return {2: aes(secret, self.pin_token, False)}

    def reset(self, p):
        self.wait_touch()
        self.s.update(pin_hash=None, retries=8, creds=[])
        self.forget_pin_state()  # (a fresh key: no soft block, pinToken or pending answer from before)
        self.save()
        self.event(what="reset")
        return None


# ---------------------------------------------------------------- CTAPHID over 64-byte reports


class CtapHid:
    def __init__(self, auth, send_report):
        self.auth, self.send_report = auth, send_report
        self.partial = {}
        self.busy_cid = None
        self.work = queue.Queue()
        auth.keepalive = lambda status: (
            self.busy_cid and self.reply(self.busy_cid, 0x3B, bytes([status]))
        )
        threading.Thread(target=self.worker, daemon=True).start()

    def reply(self, cid, cmd, data):
        pkt = struct.pack(">IBH", cid, 0x80 | cmd, len(data)) + data[:57]
        self.send_report(pkt.ljust(64, b"\0"))
        rest, seq = data[57:], 0
        while rest:
            self.send_report(
                (struct.pack(">IB", cid, seq) + rest[:59]).ljust(64, b"\0")
            )
            rest, seq = rest[59:], seq + 1

    def error(self, cid, code):
        self.reply(cid, 0x3F, bytes([code]))

    def report(self, r):
        cid = struct.unpack(">I", r[:4])[0]
        if r[4] & 0x80:
            cmd, n = r[4] & 0x7F, struct.unpack(">H", r[5:7])[0]
            if cmd == 0x11:  # CANCEL
                if cid == self.busy_cid:
                    self.auth.cancel.set()
                return
            if self.busy_cid is not None and cid != self.busy_cid and cmd != 0x06:
                return self.error(cid, CHANNEL_BUSY)
            self.partial[cid] = [cmd, n, bytearray(r[7 : 7 + min(n, 57)]), 0]
        else:
            p = self.partial.get(cid)
            if not p:
                return
            if r[4] != p[3]:
                self.partial.pop(cid, None)
                return self.error(cid, INVALID_SEQ)
            p[2] += r[5 : 5 + min(59, p[1] - len(p[2]))]
            p[3] += 1
        p = self.partial.get(cid)
        if p and len(p[2]) >= p[1]:
            del self.partial[cid]
            self.message(cid, p[0], bytes(p[2]))

    def message(self, cid, cmd, data):
        if cmd == 0x06:  # INIT
            if len(data) != 8:
                return self.error(cid, INVALID_LEN)
            new = secrets.randbits(32) if cid == 0xFFFFFFFF else cid
            return self.reply(
                cid,
                0x06,
                data + struct.pack(">I", new) + bytes([2, 1, 0, 0, 0x01 | 0x04 | 0x08]),
            )
        if cid == 0xFFFFFFFF:
            return self.error(cid, 0x0B)
        if cmd == 0x01:  # PING
            return self.reply(cid, 0x01, data)
        if cmd in (0x08, 0x04):  # WINK, LOCK
            return self.reply(cid, cmd, b"")
        if cmd != 0x10:
            return self.error(cid, INVALID_CMD)
        if self.busy_cid is not None:
            return self.error(cid, CHANNEL_BUSY)
        self.busy_cid = cid
        self.auth.cancel.clear()
        self.work.put((cid, data))

    def worker(self):
        while True:
            cid, data = self.work.get()
            name = data[0] if data else None
            try:
                params = cbor_dec(data, 1)[0] if len(data) > 1 else {}
                with self.auth.lock:
                    res = self.auth.handle(data[0], params)
                out = bytes([OK]) + (cbor_enc(res) if res is not None else b"")
            except CtapError as e:
                self.auth.event(
                    what="error", command=name, code=hex(e.code), detail=e.what
                )
                out = bytes([e.code])
            except (ValueError, IndexError, KeyError, TypeError) as e:
                self.auth.event(what="error", command=name, code="0x12", detail=repr(e))
                out = bytes([INVALID_CBOR])
            except Exception as e:  # a bug here must answer, not kill the worker (the host would wait forever)
                import traceback

                traceback.print_exc()
                self.auth.event(what="error", command=name, code="0x7f", detail=repr(e))
                out = bytes([0x7F])
            self.busy_cid = None
            self.reply(cid, 0x10, out)


# ---------------------------------------------------------------- the USB device over USB/IP

REPORT_DESC = bytes.fromhex(
    "06d0f1 0901 a101 0920 1500 26ff00 7508 9540 8102 0921 1500 26ff00 7508 9540 9102 c0".replace(
        " ", ""
    )
)
DEVICE_DESC = struct.pack(
    "<BBHBBBBHHHBBBB", 18, 1, 0x0200, 0, 0, 0, 64, VID, PID, 0x0100, 1, 2, 3, 1
)
CONFIG_DESC = (
    struct.pack("<BBHBBBBB", 9, 2, 41, 1, 1, 0, 0x80, 50)
    + struct.pack("<BBBBBBBBB", 9, 4, 0, 0, 2, 3, 0, 0, 0)
    + struct.pack("<BBHBBBH", 9, 0x21, 0x0111, 0, 1, 0x22, len(REPORT_DESC))
    + struct.pack("<BBBBHB", 7, 5, 0x81, 3, 64, 5)
    + struct.pack("<BBBBHB", 7, 5, 0x01, 3, 64, 5)
)
STRINGS = {1: "OST testinfra", 2: "OST virtual FIDO2 key", 3: "0001"}


def string_desc(i):
    if i == 0:
        return bytes([4, 3, 0x09, 0x04])
    s = STRINGS.get(i, "").encode("utf-16-le")
    return bytes([2 + len(s), 3]) + s


class UsbIpDevice:
    def __init__(self, auth):
        self.auth = auth
        self.sock = None
        self.port = None
        self.send_lock = threading.Lock()
        self.in_reports = []
        self.pending_in = []
        self.q_lock = threading.Lock()
        self.hid = CtapHid(auth, self.queue_report)

    def queue_report(self, r):
        with self.q_lock:
            if self.pending_in:
                seq = self.pending_in.pop(0)
                self.ret_submit(seq, 0, r)
            else:
                self.in_reports.append(r)

    def send(self, b):
        with self.send_lock:
            if self.sock:
                self.sock.sendall(b)

    def ret_submit(self, seq, status, data=b"", out_len=None):
        n = out_len if out_len is not None else len(data)
        self.send(
            struct.pack(">IIIIIiiiii", 3, seq, 0, 0, 0, status, n, 0, 0, 0)
            + b"\0" * 8
            + data
        )

    def control(self, seq, setup, out):
        rt, req, value, index, length = struct.unpack("<BBHHH", setup)
        dtype, didx = value >> 8, value & 0xFF
        data = None
        if req == 6 and rt in (0x80, 0x81):  # GET_DESCRIPTOR
            data = {
                1: DEVICE_DESC,
                2: CONFIG_DESC,
                0x22: REPORT_DESC,
                0x21: CONFIG_DESC[18:27],
            }.get(dtype)
            if dtype == 3:
                data = string_desc(didx)
        elif req == 0 and rt & 0x80:  # GET_STATUS
            data = b"\0\0"
        elif req == 8 and rt == 0x80:
            data = b"\x01"
        elif (rt, req) in (
            (0x00, 9),
            (0x01, 11),
            (0x21, 0x0A),
            (0x21, 0x0B),
        ):  # SET_CONFIGURATION/INTERFACE, SET_IDLE/PROTOCOL
            data = b""
        elif (rt, req) == (0x21, 0x09):  # SET_REPORT: a report over the control pipe
            self.hid.report(out.ljust(64, b"\0")[:64])
            return self.ret_submit(seq, 0, b"", len(out))
        if data is None:
            return self.ret_submit(seq, -32)  # stall
        self.ret_submit(seq, 0, data[:length])

    def serve_socket(self):
        f = self.sock.makefile("rb")
        while True:
            h = f.read(48)
            if len(h) < 48:
                return
            cmd, seq, devid, direction, ep = struct.unpack(">IIIII", h[:20])
            if cmd == 1:
                flags, length, sf, npk, interval = struct.unpack(">iiiii", h[20:40])
                setup = h[40:48]
                out = f.read(length) if direction == 0 and length > 0 else b""
                if ep == 0:
                    self.control(seq, setup, out)
                elif direction == 0:
                    self.ret_submit(seq, 0, b"", len(out))
                    self.hid.report(out.ljust(64, b"\0")[:64])
                else:
                    with self.q_lock:
                        if self.in_reports:
                            self.ret_submit(seq, 0, self.in_reports.pop(0))
                        else:
                            self.pending_in.append(seq)
            elif cmd == 2:
                target = struct.unpack(">I", h[20:24])[0]
                with self.q_lock:
                    found = target in self.pending_in
                    if found:
                        self.pending_in.remove(target)
                self.send(
                    struct.pack(">IIIIIi", 4, seq, 0, 0, 0, -104 if found else 0)
                    + b"\0" * 24
                )

    def attach(self):
        status = open(f"{VHCI}/status").read().splitlines()
        free = [
            ln.split()
            for ln in status[1:]
            if ln.startswith("hs") and ln.split()[2] == "004"
        ]
        if not free:
            raise SystemExit("fidokey: no free vhci port")
        self.port = int(free[0][1])
        ours, kern = socket.socketpair(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock = ours
        self.in_reports, self.pending_in = [], []
        with open(f"{VHCI}/attach", "w") as f:
            f.write(f"{self.port} {kern.fileno()} {(1 << 16) | 2} 2")
        kern.close()
        threading.Thread(target=self.serve_socket, daemon=True).start()

    def detach(self):
        if self.port is not None:
            try:
                with open(f"{VHCI}/detach", "w") as f:
                    f.write(str(self.port))
            except OSError:
                pass
        with self.send_lock:
            if self.sock:
                self.sock.close()
            self.sock = None
        self.port = None

    def hidraw(self):
        for name in sorted(os.listdir("/sys/class/hidraw")):
            try:
                with open(f"/sys/class/hidraw/{name}/device/uevent") as f:
                    if f"HID_ID=0003:{VID:08X}:{PID:08X}" in f.read():
                        return "/dev/" + name
            except OSError:
                pass
        return None


class UhidDevice:
    """The same key as a uhid HID device (/dev/uhid): no USB stack, for kernels without vhci_hcd
    (cloud images). Still a real /dev/hidrawN with the FIDO usage page, bus USB."""

    EV = 4376  # sizeof(struct uhid_event): u32 type + the largest member (uhid_create2_req)

    def __init__(self, auth):
        self.auth, self.fd, self.port = auth, None, None
        self.wlock = threading.Lock()
        self.hid = CtapHid(auth, self.queue_report)

    def write_event(self, etype, body):
        ev = struct.pack("<I", etype) + body
        with self.wlock:
            if self.fd is not None:
                os.write(self.fd, ev.ljust(self.EV, b"\0"))

    def queue_report(self, r):
        self.write_event(12, struct.pack("<H", len(r)) + r)  # UHID_INPUT2

    def reader(self, fd):
        while True:
            try:
                ev = os.read(fd, self.EV)
            except OSError:
                return
            if not ev:
                return
            etype = struct.unpack_from("<I", ev)[0]
            if etype == 6:  # UHID_OUTPUT: data[4096], size u16, rtype u8
                size = struct.unpack_from("<H", ev, 4 + 4096)[0]
                data = ev[4 : 4 + size]
                if (
                    len(data) == 65 and data[0] == 0
                ):  # hidraw's report-number byte (unnumbered reports)
                    data = data[1:]
                self.hid.report(data.ljust(64, b"\0")[:64])
            elif (
                etype == 9
            ):  # UHID_GET_REPORT: answer EIO (a FIDO key has no feature reports)
                rid = struct.unpack_from("<I", ev, 4)[0]
                self.write_event(10, struct.pack("<IHH", rid, 5, 0))
            elif etype == 13:  # UHID_SET_REPORT
                rid = struct.unpack_from("<I", ev, 4)[0]
                self.write_event(14, struct.pack("<IH", rid, 5))

    def attach(self):
        fd = os.open("/dev/uhid", os.O_RDWR | os.O_CLOEXEC)
        self.fd, self.port = fd, "uhid"
        name, phys, uniq = (
            b"OST testinfra OST virtual FIDO2 key",
            b"ost-fidokey",
            b"0001",
        )
        body = (
            name.ljust(128, b"\0")
            + phys.ljust(64, b"\0")
            + uniq.ljust(64, b"\0")
            + struct.pack("<HHIIII", len(REPORT_DESC), 0x03, VID, PID, 0x0100, 0)
            + REPORT_DESC.ljust(4096, b"\0")
        )
        self.write_event(11, body)  # UHID_CREATE2
        threading.Thread(target=self.reader, args=(fd,), daemon=True).start()

    def detach(self):
        if self.fd is not None:
            try:
                self.write_event(1, b"")  # UHID_DESTROY
            except OSError:
                pass
            with self.wlock:
                os.close(self.fd)
                self.fd = None
        self.port = None

    hidraw = UsbIpDevice.hidraw


def serve(args):
    import grp
    import pwd

    def opt(k, d):
        return args[args.index(k) + 1] if k in args else d

    if os.geteuid() != 0:
        raise SystemExit("fidokey serve: needs root (sudo): it attaches a USB device")
    owner = pwd.getpwnam(opt("--owner", os.environ.get("SUDO_USER", "root")))
    state = os.path.abspath(opt("--state", ""))
    if not state or state == os.path.abspath(""):
        raise SystemExit("fidokey serve: --state FILE")
    parent = os.stat(os.path.dirname(state))
    if parent.st_mode & 0o1002 == 0o1002:
        # root can't reopen a user's file in a sticky world-writable folder (fs.protected_regular)
        raise SystemExit(
            "fidokey serve: --state must not be in a shared folder like /tmp"
        )
    transport = opt("--transport", "auto")
    if transport not in ("auto", "usbip", "uhid"):
        raise SystemExit("fidokey serve: --transport auto|usbip|uhid")
    for m in ("vhci-hcd", "usbhid", "uhid", "hid-generic"):
        subprocess.run(["modprobe", m], check=False, stderr=subprocess.DEVNULL)
    if transport == "auto":
        transport = "usbip" if os.path.isdir(VHCI) else "uhid"
    if transport == "uhid" and not os.path.exists("/dev/uhid"):
        raise SystemExit(
            "fidokey serve: no /dev/uhid (and no vhci_hcd): this kernel can't host the key"
        )
    auth = Authenticator(state, owner.pw_uid, owner.pw_gid)
    auth.touch_mode = opt("--touch", "auto")
    auth.touch_delay = int(opt("--touch-delay", "300")) / 1000
    dev = UsbIpDevice(auth) if transport == "usbip" else UhidDevice(auth)

    def plug():
        dev.attach()
        node = None
        for _ in range(100):
            node = dev.hidraw()
            if node:
                break
            time.sleep(0.1)
        if not node:
            raise SystemExit("fidokey: no hidraw node appeared")
        subprocess.run(["udevadm", "settle", "-t", "5"], check=False)
        os.chown(node, owner.pw_uid, grp.getgrnam("root").gr_gid)
        os.chmod(node, 0o600)
        auth.event(what="plugged", hidraw=node, port=dev.port)
        return node

    node = plug()
    os.makedirs(os.path.dirname(CTL), exist_ok=True)
    if os.path.exists(CTL):
        os.unlink(CTL)
    srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    srv.bind(CTL)
    os.chown(CTL, owner.pw_uid, owner.pw_gid)
    os.chmod(CTL, 0o600)
    srv.listen(4)
    print(
        json.dumps({"hidraw": node, "port": dev.port, "ctl": CTL, "state": state}),
        flush=True,
    )
    running = True
    while running:
        conn, _ = srv.accept()
        with conn:
            words = conn.makefile("r").readline().split()
            res = {"ok": True}
            try:
                c = words[0] if words else ""
                if c == "touch":
                    auth.touched.set()
                elif (
                    c == "mode"
                    and len(words) >= 2
                    and words[1] in ("auto", "manual", "deny")
                ):
                    auth.touch_mode = words[1]
                    if len(words) > 2:
                        auth.touch_delay = int(words[2]) / 1000
                elif c == "status":
                    res.update(
                        hidraw=dev.hidraw(),
                        port=dev.port,
                        touch=auth.touch_mode,
                        pin_set=auth.s["pin_hash"] is not None,
                        retries=auth.s["retries"],
                        consecutive_wrong=auth.consecutive,
                        credentials=len(auth.s["creds"]),
                    )
                elif c == "creds":
                    res["creds"] = [
                        {"rp": x["rp"], "user": x["user"]["name"], "rk": x["rk"]}
                        for x in auth.s["creds"]
                    ]
                elif c == "replug":
                    dev.detach()
                    time.sleep(0.5)
                    with auth.lock:
                        auth.power_cycle()
                    node = plug()
                    res["hidraw"] = node
                elif c == "preset-pin" and len(words) == 2 and len(words[1]) >= 4:
                    with auth.lock:
                        auth.s["pin_hash"], auth.s["retries"] = (
                            hashlib.sha256(words[1].encode()).digest()[:16].hex(),
                            8,
                        )
                        auth.forget_pin_state()
                        auth.save()
                elif c == "clear-pin":
                    with auth.lock:
                        auth.s["pin_hash"], auth.s["retries"] = None, 8
                        auth.forget_pin_state()
                        auth.save()
                elif c == "wipe":
                    with auth.lock:
                        auth.s.update(pin_hash=None, retries=8, creds=[])
                        auth.forget_pin_state()
                        auth.save()
                elif c == "stop":
                    running = False
                else:
                    res = {"ok": False, "error": "unknown command"}
            except Exception as e:  # report it to the caller; the key keeps running
                res = {"ok": False, "error": repr(e)}
            conn.sendall((json.dumps(res) + "\n").encode())
    dev.detach()
    os.unlink(CTL)
    auth.event(what="stopped")


def ctl(words):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.connect(CTL)
    s.sendall((" ".join(words) + "\n").encode())
    out = s.makefile("r").readline().strip()
    print(out)
    return 0 if json.loads(out).get("ok") else 1


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "serve":
        serve(a[1:])
    elif a and a[0] == "ctl" and len(a) > 1:
        sys.exit(ctl(a[1:]))
    else:
        print(__doc__)
        sys.exit(2)
