#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Verify an OST release's post-quantum signature (ML-DSA-87, FIPS 204) and
# checksums (docs/security/release-signing.md):
#   1. the public key is OST's release key (its SHA-256 fingerprint below,
#      also in SECURITY.md and docs/security/release-signing.md);
#   2. SHA512SUMS.mldsa87.sig is that key's signature over SHA512SUMS (and
#      ost-<version>.cbom.cdx.json.mldsa87.sig over the CBOM, when both are
#      there);
#   3. every file checked is listed in SHA512SUMS and matches it: the files
#      named after the folder, or else every file in the folder except the
#      signatures, the key, the two sums files and the attestation bundle
#      (ost-<version>.intoto.jsonl, checked with gh attestation verify). A
#      file SHA512SUMS doesn't list fails the check: it isn't part of the
#      release this signature covers.
#
# Usage: verify-release.sh [folder [file ...]] (default: the current
# folder), with the downloaded files in it. Name the files to check when the
# folder holds other files too. The public key is the folder's
# ost-release-mldsa87.pub.pem, or the file OST_RELEASE_PUBKEY names (for
# example docs/security/keys/ost-release-mldsa87.pub.pem from the
# repository). Needs OpenSSL 3.5 or later (ML-DSA) and sha512sum (or
# shasum on macOS). Exits non-zero on any failure.
set -eu

# SHA-256 of the DER SubjectPublicKeyInfo of OST's release key
# (openssl pkey -pubin -in ost-release-mldsa87.pub.pem -outform DER | sha256sum).
FINGERPRINT=dec8d6e10c462bd18e7ad2dc7c0d0c4dd1fc56a41af4c9d377ff8a5b9aa36088

dir=${1:-.}
pub=${OST_RELEASE_PUBKEY:-$dir/ost-release-mldsa87.pub.pem}
fail() { echo "verify-release: $*" >&2; exit 1; }

command -v openssl >/dev/null || fail "openssl not found"
openssl list -signature-algorithms 2>/dev/null | grep -qi 'ML-DSA-87' \
  || fail "$(openssl version) has no ML-DSA-87; OpenSSL 3.5 or later is needed"

sha256() { if command -v sha256sum >/dev/null; then sha256sum | cut -d' ' -f1; else shasum -a 256 | cut -d' ' -f1; fi; }
[ -f "$pub" ] || fail "no public key at $pub"
fp=$(openssl pkey -pubin -in "$pub" -outform DER | sha256)
[ "$fp" = "$FINGERPRINT" ] || fail "$pub is not OST's release key (fingerprint $fp)"
echo "public key: OST release key (ML-DSA-87), fingerprint $fp"

verify() { # <file>: its .mldsa87.sig must verify
  [ -f "$1.mldsa87.sig" ] || fail "no signature $1.mldsa87.sig"
  openssl pkeyutl -verify -rawin -pubin -inkey "$pub" -in "$1" -sigfile "$1.mldsa87.sig" >/dev/null 2>&1 \
    || fail "BAD SIGNATURE on $1"
  echo "signature: $(basename "$1") verified (ML-DSA-87)"
}
[ -f "$dir/SHA512SUMS" ] || fail "no SHA512SUMS in $dir"
verify "$dir/SHA512SUMS"
for cbom in "$dir"/ost-*.cbom.cdx.json; do
  [ -f "$cbom" ] && verify "$cbom"
done

# The files to check: the ones named, else everything in the folder but the
# release's own signing and attestation files. Each must be listed in
# SHA512SUMS and match it.
[ $# -gt 0 ] && shift
cd "$dir"
if command -v sha512sum >/dev/null; then sha512() { sha512sum < "$1" | cut -d' ' -f1; }
else sha512() { shasum -a 512 < "$1" | cut -d' ' -f1; }; fi
# The sum SHA512SUMS lists for <name> ("<sum>  <name>" or "<sum> *<name>").
listed() {
  awk -v f="$1" '{ n = substr($0, length($1) + 3) } n == f { print $1; exit }' SHA512SUMS
}
release_metadata() {
  case $1 in
    SHA256SUMS | SHA512SUMS | *.mldsa87.sig | ost-release-mldsa87.pub.pem | ost-*.intoto.jsonl) return 0 ;;
  esac
  return 1
}
if [ $# -eq 0 ]; then
  for f in *; do
    if [ -f "$f" ] && ! release_metadata "$f"; then set -- "$@" "$f"; fi
  done
fi
[ $# -gt 0 ] || fail "no release files to check in $dir"
n=0
for f in "$@"; do
  [ -f "$f" ] || fail "no file $f in $dir"
  want=$(listed "$f")
  [ -n "$want" ] || fail "$f is not listed in SHA512SUMS: it isn't a file of this release"
  [ "$(sha512 "$f")" = "$want" ] || fail "$f does not match SHA512SUMS"
  echo "checksum: $f matches SHA512SUMS"
  n=$((n + 1))
done
echo "checksums: $n file(s) match SHA512SUMS"
echo "OK"
