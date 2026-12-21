#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Check OST's CBOM (docs/security/cbom.cdx.json, and the copy each release
# attaches): a CycloneDX 1.6 BOM whose subject is ost-desktop, whose
# cryptographic assets each say what they are (CycloneDX 1.6's
# cryptoProperties, with its enumerations), who controls them and whether a
# quantum computer breaks them, and whose references all resolve.
# Usage: check-cbom.sh <file>. Needs jq.
set -eu
f=$1
fail() { echo "::error::$f: $*" >&2; exit 1; }

jq -e '.bomFormat == "CycloneDX" and .specVersion == "1.6" and (.version | type == "number")
       and .metadata.component.name == "ost-desktop"' "$f" >/dev/null \
  || fail "not a CycloneDX 1.6 BOM of ost-desktop"

# bom-refs unique; every reference (dependencies, algorithmRef, the
# protocols' cipher-suite algorithms, certificates' keys) resolves.
dups=$(jq -r '[.. | objects | ."bom-ref"? // empty] | group_by(.) | map(select(length > 1) | .[0]) | join(" ")' "$f")
[ -z "$dups" ] || fail "duplicate bom-ref: $dups"
missing=$(jq -r '
  ([.. | objects | ."bom-ref"? // empty] + [.metadata.component."bom-ref"]) as $refs
  | [ (.dependencies[]? | .ref, .dependsOn[]?, .provides[]?),
      (.components[].cryptoProperties? // empty
        | .relatedCryptoMaterialProperties.algorithmRef?,
          .certificateProperties.signatureAlgorithmRef?,
          .certificateProperties.subjectPublicKeyRef?,
          .protocolProperties.cipherSuites[]?.algorithms[]?)
    ] | map(select(. != null)) | map(select(. as $r | $refs | index($r) | not)) | unique | join(" ")' "$f")
[ -z "$missing" ] || fail "references that resolve to nothing: $missing"

# Every cryptographic asset: a known asset type with its properties, a
# description, and OST's two properties.
bad=$(jq -r '
  def oneof($xs): . as $v | $xs | index($v) != null;
  [ .components[] | select(.type == "cryptographic-asset")
    | select(
        (.name | type) != "string" or (.description | type) != "string"
        or (.cryptoProperties.assetType | oneof(["algorithm", "certificate", "protocol", "related-crypto-material"]) | not)
        or (.cryptoProperties.assetType == "algorithm" and
              ((.cryptoProperties.algorithmProperties.primitive | oneof(["drbg", "mac", "block-cipher", "stream-cipher",
                 "signature", "hash", "pke", "xof", "kdf", "key-agree", "kem", "ae", "combiner", "other", "unknown"]) | not)
               or ((.cryptoProperties.algorithmProperties.nistQuantumSecurityLevel | type) != "number")))
        or (.cryptoProperties.assetType == "protocol" and
              (.cryptoProperties.protocolProperties.type | oneof(["tls", "ssh", "ipsec", "ike", "sstp", "wpa", "other", "unknown"]) | not))
        or (.cryptoProperties.assetType == "related-crypto-material" and
              (.cryptoProperties.relatedCryptoMaterialProperties.type | oneof(["private-key", "public-key", "secret-key", "key",
                 "ciphertext", "signature", "digest", "initialization-vector", "nonce", "seed", "salt", "shared-secret", "tag",
                 "additional-data", "password", "credential", "token", "other", "unknown"]) | not))
        or ([.properties[]? | select(.name == "ost:controlled-by") | .value | oneof(["OST", "Microsoft", "platform", "GitHub", "distribution"])] != [true])
        or ([.properties[]? | select(.name == "ost:quantum-vulnerable") | .value | oneof(["yes", "no", "n/a"])] != [true])
      ) | ."bom-ref" ] | join(" ")' "$f")
[ -z "$bad" ] || fail "assets missing or misdescribing cryptoProperties / ost:controlled-by / ost:quantum-vulnerable: $bad"

n=$(jq '[.components[] | select(.type == "cryptographic-asset")] | length' "$f")
[ "$n" -ge 20 ] || fail "only $n cryptographic assets"
echo "$f: CycloneDX 1.6 CBOM, $n cryptographic assets"
