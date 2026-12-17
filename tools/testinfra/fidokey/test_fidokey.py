#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""fidokey's authenticator and CTAPHID framing, without a kernel device or root:
python3 -m unittest tools/testinfra/fidokey/test_fidokey.py (needs python3-cryptography; the
whole USB/uhid path is covered by `fidokey.sh selftest` through python-fido2)."""

import hashlib
import os
import struct
import sys
import tempfile
import time
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fidokey  # noqa: E402

try:
    from cryptography.exceptions import InvalidSignature
    from cryptography.hazmat.primitives import hashes
    from cryptography.hazmat.primitives.asymmetric import ec

    HAVE_CRYPTO = True
except ImportError:  # pragma: no cover
    HAVE_CRYPTO = False

RP = {"id": "login.microsoft.com", "name": "Microsoft"}
ES256 = [{"alg": -7, "type": "public-key"}]


def cose_to_key(cose):
    x = int.from_bytes(cose[-2], "big")
    y = int.from_bytes(cose[-3], "big")
    return ec.EllipticCurvePublicNumbers(x, y, ec.SECP256R1()).public_key()


def verify(pub, sig, data):
    try:
        pub.verify(sig, data, ec.ECDSA(hashes.SHA256()))
        return True
    except InvalidSignature:
        return False


class Cbor(unittest.TestCase):
    def test_round_trip(self):
        v = {1: "packed", 2: b"\x00\xff" * 40, -3: [0, 23, 24, 255, 256, 65536, -1, -25, -1000],
             "rk": True, "up": False, "s": "é", 4: {"alg": -7}}
        out, end = fidokey.cbor_dec(fidokey.cbor_enc(v))
        self.assertEqual(out, v)
        self.assertEqual(end, len(fidokey.cbor_enc(v)))

    def test_canonical_map_order(self):
        # CTAP2 canonical CBOR: shorter keys first, then bytewise (1 < -1 < 2 ... text after ints)
        enc = fidokey.cbor_enc({"up": 1, 2: 0, 1: 0, -1: 0})
        dec, _ = fidokey.cbor_dec(enc)
        self.assertEqual(list(dec.keys()), [1, 2, -1, "up"])


@unittest.skipUnless(HAVE_CRYPTO, "needs python3-cryptography")
class Authenticator(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.auth = fidokey.Authenticator(os.path.join(self.dir.name, "state.json"), os.getuid(), os.getgid())
        self.auth.touch_delay = 0

    def tearDown(self):
        self.dir.cleanup()

    def make(self, user_id, name, rk=True):
        cdh = os.urandom(32)
        r = self.auth.handle(1, {1: cdh, 2: RP, 3: {"id": user_id, "name": name, "displayName": name}, 4: ES256,
                                 7: {"rk": rk}})
        return cdh, r

    def test_get_info(self):
        info = self.auth.handle(4, {})
        self.assertEqual(info[1], ["FIDO_2_0"])
        self.assertEqual(info[6], [1])
        self.assertFalse(info[4]["clientPin"])

    def test_make_credential_packed_self_attestation(self):
        cdh, r = self.make(b"u1", "ost-test1")
        self.assertEqual(r[1], "packed")
        ad = r[2]
        self.assertEqual(ad[:32], hashlib.sha256(RP["id"].encode()).digest())
        self.assertEqual(ad[32] & 0x41, 0x41)  # user present + attested credential data
        cid_len = struct.unpack(">H", ad[53:55])[0]
        cose, _ = fidokey.cbor_dec(ad[55 + cid_len:])
        self.assertTrue(verify(cose_to_key(cose), r[3]["sig"], ad + cdh))

    def test_two_accounts_then_next_assertion(self):
        _, a = self.make(b"u1", "ost-test1")
        time.sleep(0.01)
        _, b = self.make(b"u2", "ost-test2")
        cdh = os.urandom(32)
        first = self.auth.handle(2, {1: RP["id"], 2: cdh})
        self.assertEqual(first[5], 2)  # numberOfCredentials: the client offers an account choice
        second = self.auth.handle(8, {})
        users = {first[4]["id"], second[4]["id"]}
        self.assertEqual(users, {b"u1", b"u2"})
        self.assertGreater(struct.unpack(">I", second[2][33:37])[0], struct.unpack(">I", first[2][33:37])[0])
        with self.assertRaises(fidokey.CtapError) as e:
            self.auth.handle(8, {})
        self.assertEqual(e.exception.code, fidokey.NOT_ALLOWED)

    def test_no_credentials_and_unknown_command(self):
        with self.assertRaises(fidokey.CtapError) as e:
            self.auth.handle(2, {1: "example.org", 2: os.urandom(32)})
        self.assertEqual(e.exception.code, fidokey.NO_CREDENTIALS)
        with self.assertRaises(fidokey.CtapError) as e:
            self.auth.handle(0x40, {})
        self.assertEqual(e.exception.code, fidokey.INVALID_CMD)

    def test_cancel_while_waiting_for_touch(self):
        self.auth.touch_mode = "manual"
        self.auth.cancel.set()
        with self.assertRaises(fidokey.CtapError) as e:
            self.make(b"u1", "ost-test1")
        self.assertEqual(e.exception.code, fidokey.KEEPALIVE_CANCEL)

    def test_reset_clears_a_soft_pin_block(self):
        # (Codex review) three wrong PINs leave a soft block; a reset is a fresh key, so none is left
        self.auth.s["pin_hash"] = "00" * 16
        self.auth.consecutive = 3
        self.assertIsNone(self.auth.handle(7, {}))
        self.assertEqual(self.auth.consecutive, 0)
        self.assertIsNone(self.auth.s["pin_hash"])
        self.assertEqual(self.auth.s["retries"], 8)

    def test_reset_drops_a_pending_next_assertion(self):
        # (Codex review) a reset mid account choice must not let getNextAssertion sign with a deleted key
        self.make(b"u1", "ost-test1")
        time.sleep(0.01)
        self.make(b"u2", "ost-test2")
        self.assertEqual(self.auth.handle(2, {1: RP["id"], 2: os.urandom(32)})[5], 2)
        self.auth.handle(7, {})
        with self.assertRaises(fidokey.CtapError) as e:
            self.auth.handle(8, {})
        self.assertEqual(e.exception.code, fidokey.NOT_ALLOWED)

    def test_reset_invalidates_a_held_pin_token(self):
        # (Codex review) a pinToken from before a reset must not authorise anything after it
        old = self.auth.pin_token
        self.auth.handle(7, {})
        self.assertNotEqual(self.auth.pin_token, old)
        cdh = os.urandom(32)
        with self.assertRaises(fidokey.CtapError) as e:
            self.auth.handle(1, {1: cdh, 2: RP, 3: {"id": b"u1", "name": "x"}, 4: ES256,
                                 8: fidokey.mac16(old, cdh), 9: 1})
        self.assertEqual(e.exception.code, fidokey.PIN_AUTH_INVALID)

    def pin_client(self):
        # the platform side of PIN protocol 1, enough for setPIN / getPINToken / changePIN
        cose = fidokey.cose_pub(ec.generate_private_key(ec.SECP256R1()).public_key(), -25)
        return cose, self.auth.shared_secret(cose)

    def test_change_pin_invalidates_a_held_pin_token(self):
        # (Codex review) a pinToken from before a PIN change must not authorise anything after it
        cose, secret = self.pin_client()
        enc = fidokey.aes(secret, b"1234".ljust(64, b"\0"), False)
        self.auth.handle(6, {1: 1, 2: 3, 3: cose, 4: fidokey.mac16(secret, enc), 5: enc})
        hash_enc = fidokey.aes(secret, hashlib.sha256(b"1234").digest()[:16], False)
        token = fidokey.aes(secret, self.auth.handle(6, {1: 1, 2: 5, 3: cose, 6: hash_enc})[2], True)
        enc2 = fidokey.aes(secret, b"5678".ljust(64, b"\0"), False)
        self.auth.handle(6, {1: 1, 2: 4, 3: cose, 4: fidokey.mac16(secret, enc2 + hash_enc), 5: enc2, 6: hash_enc})
        cdh = os.urandom(32)
        with self.assertRaises(fidokey.CtapError) as e:
            self.auth.handle(1, {1: cdh, 2: RP, 3: {"id": b"u1", "name": "x"}, 4: ES256,
                                 8: fidokey.mac16(token, cdh), 9: 1})
        self.assertEqual(e.exception.code, fidokey.PIN_AUTH_INVALID)

    def test_state_file_is_private_and_persists(self):
        self.make(b"u1", "ost-test1")
        path = os.path.join(self.dir.name, "state.json")
        self.assertEqual(os.stat(path).st_mode & 0o777, 0o600)
        again = fidokey.Authenticator(path, os.getuid(), os.getgid())
        self.assertEqual(len(again.s["creds"]), 1)


@unittest.skipUnless(HAVE_CRYPTO, "needs python3-cryptography")
class Hid(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        auth = fidokey.Authenticator(os.path.join(self.dir.name, "state.json"), os.getuid(), os.getgid())
        self.sent = []
        self.hid = fidokey.CtapHid(auth, self.sent.append)

    def tearDown(self):
        self.dir.cleanup()

    def test_init_allocates_a_channel_and_ping_echoes_across_frames(self):
        nonce = os.urandom(8)
        self.hid.report(struct.pack(">IBH", 0xFFFFFFFF, 0x86, 8) + nonce + b"\0" * 49)
        r = self.sent.pop(0)
        self.assertEqual(r[4], 0x86)
        self.assertEqual(r[7:15], nonce)
        cid = struct.unpack(">I", r[15:19])[0]
        self.assertNotEqual(cid, 0xFFFFFFFF)
        payload = bytes(range(100))  # 57 bytes in the first frame, 43 in a continuation
        self.hid.report((struct.pack(">IBH", cid, 0x81, len(payload)) + payload[:57]).ljust(64, b"\0"))
        self.hid.report((struct.pack(">IB", cid, 0) + payload[57:]).ljust(64, b"\0"))
        self.assertEqual(len(self.sent), 2)
        self.assertTrue(all(len(f) == 64 for f in self.sent))
        echoed = self.sent[0][7:64] + self.sent[1][5:5 + 43]
        self.assertEqual(echoed, payload)

    def test_wrong_sequence_is_an_error(self):
        cid = 0x01020304
        self.hid.report((struct.pack(">IBH", cid, 0x81, 100) + b"\0" * 57).ljust(64, b"\0"))
        self.hid.report((struct.pack(">IB", cid, 5) + b"\0" * 59).ljust(64, b"\0"))
        self.assertEqual(self.sent[-1][4], 0xBF)
        self.assertEqual(self.sent[-1][7], fidokey.INVALID_SEQ)


if __name__ == "__main__":
    unittest.main()
