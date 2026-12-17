# fidokey: a virtual FIDO2 security key

A software security key that the kernel sees as a real USB HID FIDO2 key, so QtWebEngine and Chromium
use it like a key in a USB port: passkey sign-in, "enter your PIN", account choice, touch prompts.

- **Transports:** served over USB/IP through `vhci_hcd` (WSL's kernel has vhci but no uhid) or
  through `uhid`. Either way it appears as `/dev/hidrawN`, owned by you. Use `--transport
  auto|usbip|uhid`; auto takes USB/IP when the kernel has `vhci_hcd`, else uhid. Ubuntu cloud kernels
  ship both modules only in `linux-modules-extra-$(uname -r)`.
- **What it speaks:** CTAP2.0 with PIN protocol 1, resident credentials (several per site, so account
  choice) and ES256 with packed self-attestation. Touch is automatic, on command, or never.

```
fidokey.sh start [--touch auto|manual] [--state FILE]   # plug it in (sudo); prints its hidraw
fidokey.sh ctl touch                  # the user touches it (manual mode)
fidokey.sh ctl mode manual|auto [MS]|deny
fidokey.sh ctl replug                 # unplug + plug: a power cycle, clears a PIN soft block
fidokey.sh ctl preset-pin 123456 | clear-pin | wipe | creds | status
fidokey.sh stop                       # unplug
fidokey.sh selftest [--transport usbip|uhid]
```

## WebAuthn states you can produce

- **Set a PIN:** `clear-pin`, then a create that needs a PIN.
- **Enter a PIN:** `preset-pin`.
- **Wrong PIN:** CTAP2_ERR_PIN_INVALID, and the page sees "N tries left" through getRetries.
- **Soft block:** 3 wrong in a row, until `replug`.
- **Hard block:** 8 wrong.
- **Account choice:** two resident credentials for one site.
- **Touch:** manual mode waits, with KEEPALIVE UPNEEDED, until `ctl touch`.
- **Cancel:** CTAPHID CANCEL, then CTAP2_ERR_KEEPALIVE_CANCEL.

## State

The default is `~/.local/state/ost-fidokey/state.json`, mode 0600. It holds the credentials' private
keys and the PIN hash, so it's a test key only. Each command and its result go to
`state.json.events.jsonl`. Don't keep the state in `/tmp`: on a sticky shared folder, root can't
reopen a user's file (`protected_regular`).

## Tests

- `python3 -m unittest tools/testinfra/fidokey/test_fidokey.py` needs no root or kernel device, only
  python3-cryptography. It covers CBOR, credentials, assertions with account choice, cancel, the
  state file, and the CTAPHID framing.
- `fidokey.sh selftest` drives the real device through python-fido2, an independent CTAP client. It
  makes 14 checks:
  - info;
  - set PIN;
  - two resident credentials with verified attestations;
  - PIN required once set;
  - an assertion with account choice, both signatures verified;
  - wrong PIN ×3 down to the soft block, then replug clearing it;
  - manual touch with keepalives;
  - CANCEL;
  - change PIN.

  It passed on a Windows 11 test PC's WSL (Ubuntu 26.04) in December 2026.
