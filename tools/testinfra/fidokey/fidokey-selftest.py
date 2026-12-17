#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""The virtual FIDO2 key's self-test, through python-fido2 (an independent CTAP client) over the
key's /dev/hidrawN: info, set PIN, two resident credentials, an assertion with account choice and
verified signatures, wrong PINs to the soft block, replug, manual touch with keepalives, cancel,
change PIN. Run by fidokey.sh selftest with a fresh state."""

import hashlib
import json
import os
import subprocess
import sys
import threading
import time

from fido2.ctap import CtapError
from fido2.ctap2 import Ctap2
from fido2.ctap2.pin import ClientPin, PinProtocolV1
from fido2.hid import CtapHidDevice

KEY = sys.argv[1]
ok = True


def check(what, cond, detail=""):
    global ok
    print(
        f"  {'ok  ' if cond else 'FAIL'} {what}{(' (' + detail + ')') if detail else ''}",
        flush=True,
    )
    ok = ok and bool(cond)


def ctl(*words):
    out = subprocess.run(
        [sys.executable, "-I", KEY, "ctl", *words],
        capture_output=True,
        text=True,
        check=False,
    ).stdout
    return json.loads(out or "{}")


def device():
    for _ in range(50):
        devs = [
            d
            for d in CtapHidDevice.list_devices()
            if d.descriptor.vid == 0x1209 and d.descriptor.pid == 0x0001
        ]
        if devs:
            return devs[0]
        time.sleep(0.1)
    raise SystemExit("no virtual key found by python-fido2")


def err(f):
    try:
        f()
    except CtapError as e:
        return e.code
    return None


dev = device()
print(f"== fidokey selftest ({dev.descriptor.path})")
ctap = Ctap2(dev)
info = ctap.get_info()
check(
    "getInfo FIDO_2_0, rk, no PIN yet",
    "FIDO_2_0" in info.versions
    and info.options.get("rk")
    and info.options.get("clientPin") is False,
)
pin = ClientPin(ctap, PinProtocolV1())
pin.set_pin("1234")
check(
    "set PIN",
    Ctap2(dev).get_info().options.get("clientPin") is True
    and pin.get_pin_retries()[0] == 8,
)

rp = {"id": "fidokey.test", "name": "fidokey test"}
cdh = hashlib.sha256(b"client data").digest()
keys = {}
for name in ("alice", "bob"):
    token = pin.get_pin_token("1234")
    att = ctap.make_credential(
        cdh,
        rp,
        {
            "id": name.encode(),
            "name": f"{name}@fidokey.test",
            "displayName": name.title(),
        },
        [{"type": "public-key", "alg": -7}],
        options={"rk": True},
        pin_uv_param=PinProtocolV1().authenticate(token, cdh),
        pin_uv_protocol=1,
    )
    cd = att.auth_data.credential_data
    pub = cd.public_key
    try:
        pub.verify(bytes(att.auth_data) + cdh, att.att_stmt["sig"])
        sig_ok = True
    except Exception:
        sig_ok = False
    keys[cd.credential_id] = pub
    check(
        f"makeCredential rk {name}: packed self attestation verifies, UV",
        att.fmt == "packed" and sig_ok and att.auth_data.is_user_verified(),
    )
check(
    "makeCredential without PIN when one is set: PIN_REQUIRED",
    err(
        lambda: ctap.make_credential(
            cdh, rp, {"id": b"x", "name": "x"}, [{"type": "public-key", "alg": -7}]
        )
    )
    == 0x36,
)

token = pin.get_pin_token("1234")
a = ctap.get_assertion(
    rp["id"],
    cdh,
    pin_uv_param=PinProtocolV1().authenticate(token, cdh),
    pin_uv_protocol=1,
)
users = [a.user]
sigs = [(a.credential["id"], a.auth_data, a.signature)]
for _ in range((a.number_of_credentials or 1) - 1):
    n = ctap.get_next_assertion()
    users.append(n.user)
    sigs.append((n.credential["id"], n.auth_data, n.signature))
verified = 0
for cid, ad, sig in sigs:
    try:
        keys[cid].verify(bytes(ad) + cdh, sig)
        verified += 1
    except Exception:
        pass
check(
    "getAssertion: 2 accounts (getNextAssertion), names after PIN, both signatures verify",
    a.number_of_credentials == 2
    and {u.get("name") for u in users} == {"alice@fidokey.test", "bob@fidokey.test"}
    and verified == 2,
)

codes = [err(lambda: pin.get_pin_token("0000")) for _ in range(3)]
# CTAP status codes by number (python-fido2 names some by their CTAP 2.1 names)
PIN_INVALID, PIN_AUTH_BLOCKED, KEEPALIVE_CANCEL = 0x31, 0x34, 0x2D
check(
    "wrong PIN x3: PIN_INVALID, PIN_INVALID, PIN_AUTH_BLOCKED",
    codes == [PIN_INVALID, PIN_INVALID, PIN_AUTH_BLOCKED],
    str(codes),
)
check("retries now 5", pin.get_pin_retries()[0] == 5)
check(
    "soft block: even the right PIN is refused",
    err(lambda: pin.get_pin_token("1234")) == PIN_AUTH_BLOCKED,
)
r = ctl("replug")
dev.close()
time.sleep(1)
dev = device()
ctap = Ctap2(dev)
pin = ClientPin(ctap, PinProtocolV1())
check(
    "replug (power cycle) clears the soft block",
    r.get("ok")
    and err(lambda: pin.get_pin_token("1234")) is None
    and pin.get_pin_retries()[0] == 8,
)

ctl("mode", "manual")
keepalives = []
result = {}


def assertion():
    t = pin.get_pin_token("1234")
    try:
        result["a"] = ctap.get_assertion(
            rp["id"],
            cdh,
            pin_uv_param=PinProtocolV1().authenticate(t, cdh),
            pin_uv_protocol=1,
            on_keepalive=keepalives.append,
        )
    except CtapError as e:
        result["e"] = e.code


th = threading.Thread(target=assertion)
th.start()
time.sleep(1.0)
waiting = th.is_alive()
ctl("touch")
th.join(10)
check(
    "manual touch: waits with KEEPALIVE UPNEEDED, finishes on `ctl touch`",
    waiting and 2 in keepalives and "a" in result,
    f"keepalives {sorted(set(keepalives))}",
)

cancel = threading.Event()
result.clear()


def cancelled():
    try:
        ctap.get_assertion(rp["id"], cdh, event=cancel)
    except CtapError as e:
        result["e"] = e.code


th = threading.Thread(target=cancelled)
th.start()
time.sleep(0.8)
cancel.set()
th.join(10)
check(
    "CTAPHID CANCEL while waiting: KEEPALIVE_CANCEL",
    result.get("e") == KEEPALIVE_CANCEL,
    str(result.get("e")),
)
ctl("mode", "auto")

pin.change_pin("1234", "567890")
check(
    "change PIN: the new PIN works, the old one doesn't",
    err(lambda: pin.get_pin_token("567890")) is None
    and err(lambda: pin.get_pin_token("1234")) == PIN_INVALID,
)
st = ctl("status")
check(
    "status",
    st.get("ok") and st.get("credentials") == 2 and st.get("pin_set"),
    json.dumps({k: st.get(k) for k in ("hidraw", "retries", "credentials")}),
)
dev.close()
print("SELFTEST " + ("PASS" if ok else "FAIL") + " (fidokey)", flush=True)
os._exit(0 if ok else 1)
