#!/bin/sh
# Verify an OST release's post-quantum signature (ML-DSA-87, FIPS 204) and
# checksums (docs/security/release-signing.md):
#   1. the public key is OST's release key (its SHA-256 fingerprint below,
#      also in SECURITY.md and docs/security/release-signing.md);
#   2. SHA512SUMS.mldsa87.sig is that key's signature over SHA512SUMS (and
#      ost-<version>.cbom.cdx.json.mldsa87.sig over the CBOM, when both are
#      there);
#   3. every file listed in SHA512SUMS that is in the folder matches it.
#
# Usage: verify-release.sh [folder] (default: the current folder), with the
# downloaded files in it. The public key is the folder's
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

# Only the files that were downloaded; at least one must be there.
cd "$dir"
if command -v sha512sum >/dev/null; then check() { sha512sum -c --ignore-missing --quiet SHA512SUMS; }
else check() { shasum -a 512 -c --ignore-missing --quiet SHA512SUMS; }; fi
n=0
while read -r _ f; do [ -f "$f" ] && n=$((n + 1)); done < SHA512SUMS
[ "$n" -gt 0 ] || fail "none of the files SHA512SUMS lists is in $dir"
check || fail "a file does not match SHA512SUMS"
echo "checksums: $n file(s) match SHA512SUMS"
echo "OK"
