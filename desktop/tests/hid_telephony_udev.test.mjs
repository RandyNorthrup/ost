// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// desktop/packaging/udev/ost-hid-telephony (TASK-0851): the helper
// 70-ost-hid-telephony.rules runs for a USB hidraw node, so the logged-in
// user gets access to headsets and speakerphones and to no other HID
// device. It must say yes only for a report descriptor with Input reports
// on the Telephony page (0x0B) and nothing of a keyboard or keypad, walking
// the descriptor item by item: not for 0x0B as another item's data, inside
// a long item, on a page that reports nothing, or in a descriptor cut
// short. Run with /bin/sh (dash on Debian and Ubuntu, as udev runs it)
// and with busybox sh where it is installed. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, writeFileSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const udev = join(dirname(fileURLToPath(import.meta.url)), "../packaging/udev");
const helper = join(udev, "ost-hid-telephony");
const shells = ["/bin/sh"];
if (spawnSync("busybox", ["sh", "-c", "true"]).status === 0) shells.push("busybox");

// The emulated Jabra headset's descriptor (src/calling/hid_telephony.rs'
// HEADSET): Telephony (05 0B) first, then LEDs, then a vendor page.
const HEADSET = [
  0x05, 0x0b, 0x09, 0x05, 0xa1, 0x01, 0x85, 0x02, 0x15, 0x00, 0x25, 0x01, 0x09, 0x20, 0x75,
  0x01, 0x95, 0x01, 0x81, 0x22, 0x09, 0x2f, 0x81, 0x06, 0x09, 0x21, 0x81, 0x06, 0x05, 0x09,
  0x09, 0x07, 0x81, 0x02, 0x95, 0x04, 0x81, 0x03, 0x05, 0x08, 0x85, 0x03, 0x09, 0x17, 0x09,
  0x18, 0x09, 0x09, 0x09, 0x20, 0x95, 0x04, 0x91, 0x22, 0x95, 0x04, 0x91, 0x03, 0xc0, 0x06,
  0x99, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x04, 0x09, 0x04, 0x15, 0x00, 0x25, 0x01, 0x75,
  0x01, 0x95, 0x01, 0x81, 0x22, 0x95, 0x07, 0x81, 0x03, 0x85, 0x9a, 0x09, 0x03, 0x15, 0x00,
  0x26, 0xff, 0x00, 0x75, 0x08, 0x95, 0x3f, 0xb1, 0x02, 0xc0,
];
// A boot mouse (HID 1.11, appendix E.10).
const MOUSE = [
  0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x09, 0x01, 0xa1, 0x00, 0x05, 0x09, 0x19, 0x01, 0x29,
  0x03, 0x15, 0x00, 0x25, 0x01, 0x95, 0x03, 0x75, 0x01, 0x81, 0x02, 0x95, 0x01, 0x75, 0x05,
  0x81, 0x01, 0x05, 0x01, 0x09, 0x30, 0x09, 0x31, 0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95,
  0x02, 0x81, 0x06, 0xc0, 0xc0,
];
// A boot keyboard's first items, with its LED output page (0x08), and a
// FIDO key (usage page 0xF1D0).
const KEYBOARD = [0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x05, 0x07, 0x19, 0xe0, 0x29, 0xe7, 0x05, 0x08, 0x19, 0x01, 0x29, 0x05, 0xc0];
const FIDO = [0x06, 0xd0, 0xf1, 0x09, 0x01, 0xa1, 0x01, 0x09, 0x20, 0x15, 0x00, 0x26, 0xff, 0x00, 0xc0];

// An Input item on the Telephony page (Hook Switch, 1 bit), as a
// descriptor's body.
const HOOK_INPUT = [0x09, 0x20, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x01, 0x81, 0x02];
// A keyboard's key array (page 0x07), as an interface that also has one
// would carry.
const KEYS = [0x05, 0x07, 0x19, 0x00, 0x29, 0x65, 0x15, 0x00, 0x25, 0x65, 0x75, 0x08, 0x95, 0x06, 0x81, 0x00];

const cases = [
  ["a headset", HEADSET, true],
  ["Telephony as a 2-byte page (06 0B 00)", [0x06, 0x0b, 0x00, ...HOOK_INPUT], true],
  ["Telephony as a 4-byte page (07 0B 00 00 00)", [0x07, 0x0b, 0x00, 0x00, 0x00, ...HOOK_INPUT], true],
  ["Telephony after a long item", [0xfe, 0x02, 0x10, 0x05, 0x01, 0x05, 0x0b, ...HOOK_INPUT], true],
  ["a 4-byte Usage naming the Telephony page (0B:0020) on another page", [0x05, 0x0c, 0x0b, 0x20, 0x00, 0x0b, 0x00, 0x75, 0x01, 0x95, 0x01, 0x81, 0x02], true],
  ["Telephony kept across Push and Pop", [0x05, 0x0b, 0xa4, 0x05, 0x08, 0xb4, ...HOOK_INPUT], true],
  ["Telephony usages as a range (19 20 29 21)", [0x05, 0x0b, 0x19, 0x20, 0x29, 0x21, 0x75, 0x01, 0x95, 0x02, 0x81, 0x02], true],
  // Not telephony devices.
  ["a mouse", MOUSE, false],
  ["a keyboard (LED page 0x08)", KEYBOARD, false],
  ["a FIDO key", FIDO, false],
  ["0x0B as a Usage, not a page (09 0B)", [0x05, 0x01, 0x09, 0x0b, 0xa1, 0x01, 0xc0], false],
  ["0x0B as a logical maximum (25 0B)", [0x05, 0x01, 0x25, 0x0b, 0xc0], false],
  ["05 0B inside a long item's data", [0xfe, 0x02, 0x10, 0x05, 0x0b, 0x05, 0x01, 0xc0], false],
  ["a page 0x010B (06 0B 01)", [0x06, 0x0b, 0x01, ...HOOK_INPUT], false],
  ["a Usage Page with no data (04)", [0x04, 0x05, 0x01, 0xc0], false],
  // A Telephony page that reports nothing: no Input on it.
  ["a Telephony page with only an Output (LED-like) item", [0x05, 0x0b, 0x09, 0x20, 0x75, 0x01, 0x95, 0x01, 0x91, 0x02], false],
  ["a Telephony page left before its Input (Pop)", [0x05, 0x01, 0xa4, 0x05, 0x0b, 0xb4, ...HOOK_INPUT], false],
  // Telephony and a keyboard on the same interface (Codex security review
  // on #730): refused, so a user who kept the node open can't read the
  // next user's keystrokes.
  ["Telephony plus a keyboard's keys", [...HEADSET, ...KEYS], false],
  ["Telephony plus a Generic Desktop Keyboard collection", [0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0xc0, 0x05, 0x0b, ...HOOK_INPUT], false],
  ["Telephony plus a keypad (Generic Desktop 0x07)", [0x05, 0x0b, ...HOOK_INPUT, 0x05, 0x01, 0x09, 0x07, 0xa1, 0x01, 0xc0], false],
  ["Telephony plus a 4-byte keyboard Usage (0007:0004)", [0x05, 0x0b, ...HOOK_INPUT, 0x0b, 0x04, 0x00, 0x07, 0x00, 0x81, 0x00], false],
  ["cut short in a Usage Page", [0x05, 0x0b, ...HOOK_INPUT, 0x06, 0x0b], false],
  ["cut short in a long item", [0x05, 0x0b, ...HOOK_INPUT, 0xfe, 0x09, 0x10, 0x05, 0x0b], false],
  ["empty", [], false],
];

function run(shell, file) {
  const args = shell === "busybox" ? ["sh", helper, file] : [helper, file];
  return spawnSync(shell, args, { encoding: "utf8", env: { PATH: "/usr/bin:/bin" } }).status;
}

for (const shell of shells) {
  test(`ost-hid-telephony (${shell}) says yes for the Telephony page only`, () => {
    const dir = mkdtempSync(join(tmpdir(), "ost-hid-"));
    try {
      for (const [name, bytes, telephony] of cases) {
        const f = join(dir, "report_descriptor");
        writeFileSync(f, Buffer.from(bytes));
        assert.equal(run(shell, f), telephony ? 0 : 1, name);
      }
      // No file (a node gone before the rule ran): no.
      assert.equal(run(shell, join(dir, "missing")), 1, "a missing descriptor");
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}

test("70-ost-hid-telephony.rules: USB hidraw nodes, the helper, uaccess and nothing else", () => {
  const rules = readFileSync(join(udev, "70-ost-hid-telephony.rules"), "utf8")
    .split("\n")
    .filter((l) => l.trim() && !l.startsWith("#"));
  assert.deepEqual(rules, [
    'ACTION=="remove", GOTO="ost_hid_telephony_end"',
    'SUBSYSTEM=="hidraw", SUBSYSTEMS=="usb", PROGRAM=="ost-hid-telephony %S%p/device/report_descriptor", TAG+="uaccess"',
    'LABEL="ost_hid_telephony_end"',
  ]);
  if (spawnSync("udevadm", ["--version"]).status === 0) {
    const v = spawnSync("udevadm", ["verify", join(udev, "70-ost-hid-telephony.rules")], { encoding: "utf8" });
    // (udevadm verify is systemd 254 and later.)
    if (!/Unknown command|unrecognized/i.test(v.stderr)) assert.equal(v.status, 0, v.stdout + v.stderr);
  }
});
