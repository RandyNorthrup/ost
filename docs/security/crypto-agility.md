# Cryptographic agility policy

This page sets out how OST chooses cryptographic algorithms, how it moves
to post-quantum cryptography (PQC) as Microsoft's services do, and how
often the choices are reviewed. The inventory it governs is in
[cryptography.md](cryptography.md) and in the CBOM (`cbom.cdx.json`, which
is attached to every release).

## Background

NSA's advisory *Immediate Actions to Push Toward Post-Quantum*
(PP-26-4956, December 2026) asks every product to:

- "ensure systems support cryptographic agility, including sufficient
  processing power, memory, and capacity for future algorithm updates"
  (press release, 2026-12-02);
- "inventory where cryptography is currently used" (section 1);
- move TLS to version 1.3, "enabling PQC settings where available;
  otherwise configure to the strongest approved classical options"
  (section 2);
- "re-sign software, firmware, and update packages using the new
  algorithms" (section 4);
- "update software or firmware to enable PQC if available ... Do not leave
  non-PQC defaults in place" (section 5).

The joint ONCD, NSA and CISA statement of the same day says recent advances
"do not present an immediate and widespread threat" to the cryptography in
use. Executive Order 14412 sets the federal deadlines: PQC key
establishment by 2030-12-31 and PQC signatures by 2031-12-31.

OST is not a National Security System product. It follows the advisory
because OST is used in enterprises that must account for their
cryptography.

## Who controls what

OST is a client of Microsoft's Teams service, so there are two kinds of
choice:

1. **Choices OST makes itself.**
   - What its TLS client offers.
   - How it stores tokens.
   - How it signs its releases.
   - Which hashes and random-number source it uses.

   For these, OST uses the strongest option that is widely deployed.
2. **Choices Microsoft's service or protocols dictate.**
   - Which TLS group and certificate Microsoft's servers pick.
   - Entra ID's token signatures.
   - What Teams' media stack negotiates (DTLS, SRTP, SDES, STUN and TURN).

   OST offers the strongest option the protocol allows and records what is
   actually negotiated. It never weakens interoperability to make a point:
   breaking calls or sign-in is not an option.

## How algorithms are chosen

- **Published standards only:** NIST FIPS and SP, IETF RFCs, and CNSA 1.0
  and 2.0. OST has no home-grown cryptography.
- **Platform libraries first.**
  - TLS goes through the system's OpenSSL (via native-tls), and the
    embedded browser uses QtWebEngine's BoringSSL. Security fixes and new
    algorithms then arrive through distribution updates.
  - The administrator's system crypto policy also applies to OST:
    Fedora's crypto-policies, an `openssl.cnf` `Groups =` or
    `MinProtocol =` line, or FIPS mode.
  - OST does not override the system's key-exchange groups or cipher
    suites.
  - OST does enforce TLS 1.2 as the minimum in its own code
    (`crate::tls::MIN_VERSION`), even where a system would allow less.
- **Post-quantum first wherever OST controls the choice:**
  - Hybrid key exchange (`X25519MLKEM768`) is offered first for TLS 1.3.
    All of OST's supported distributions have OpenSSL 3.5 or later, which
    puts it first.
  - Releases are signed with ML-DSA-87 ([release-signing.md](release-signing.md)).
  - Symmetric keys that OST creates are 256-bit (AES-256-CTR with
    HMAC-SHA-256 for the Flatpak's sealed tokens).
- **Quantum-vulnerable algorithms stay only where a protocol or service
  requires them.**
  - Each one is listed in the inventory with who dictates it.
  - New code may not add a quantum-vulnerable algorithm that OST controls.
    A reviewer checks this against the inventory.
- **Hybrid before pure post-quantum.**
  - For key exchange, OST follows the IETF hybrids (RFC 10024).
  - A pure ML-KEM group is offered only once the system's TLS library
    offers it by default.
  - For signatures, OST's own release signature is pure ML-DSA-87. The
    Sigstore ECDSA attestations stay alongside it as the classical
    signature.
- **Agility in the code:**
  - Algorithm choices sit behind named constants and one function per
    concern:
    - `tls::MIN_VERSION` and `tls::HYBRID_GROUP`;
    - `trouter::websocket::tls_connector`;
    - `calling::webrtc_audio::SRTP_PROFILE`;
    - `DtlsIdentity::generate`;
    - the `CRYPTO_SUITE` in `calling::srtp`;
    - the release workflow's signing step.
  - Changing an algorithm is a reviewable one-place change, and the CBOM
    is updated in the same pull request.

## Following Microsoft's post-quantum rollout

What Microsoft's endpoints negotiated on 2026-12-03 is recorded in
[cryptography.md](cryptography.md#measured-tls-key-exchange):

- They picked P-384 or P-521 ECDHE. None of them accepted ML-KEM.
- Their certificates are RSA-2048.

OST already offers X25519MLKEM768 first, so it moves to post-quantum key
exchange with each endpoint as soon as that endpoint accepts it. No OST
release is needed for that. To notice the change and record it:

1. **Measure:** `teams-cli tls-check` reports, for each Microsoft service
   OST uses, the TLS version, group and cipher negotiated today. OST
   desktop logs the groups it offers at startup (`TLS:` in the log), and
   the parameters of every call's DTLS handshake (`DTLS-SRTP negotiated`).
2. **Check monthly** (the review below):
   - Run `teams-cli tls-check`.
   - Compare it with the table in cryptography.md.
   - Update the table and the CBOM's negotiated values in a pull request.
3. **Act when Microsoft moves.**
   - **TLS:** nothing to change in OST. Record the date an endpoint first
     negotiates ML-KEM.
   - **Certificates:** when Microsoft moves to ML-DSA or hybrid
     certificates, the system OpenSSL must verify them. OpenSSL 3.5 or
     later can. Check that it does with `tls-check`.
   - **Call media (DTLS, SRTP):** test any new parameters live against
     Teams desktop before adopting them. Examples are DTLS 1.3 with ML-KEM,
     ML-DSA certificates, and AES-256 SRTP profiles. The probes are the
     test-harness variables `OST_DTLS_SRTP_PROFILES` and
     `OST_DTLS_CERT_CURVE` (cryptography.md, "Call media").
   - **Tokens:** Entra ID's token signing keys are Microsoft's choice. OST
     never verifies them locally, because the services do. No change is
     needed.
4. **Vendor communication.** Where the inventory lists something as
   dictated by Microsoft, OST's maintainers track Microsoft's published
   quantum-safe roadmap. They raise blockers with Microsoft through its
   feedback channels, as the advisory's section 5 suggests for products
   with no update yet.

## Review cadence

- **Monthly:** a `teams-cli tls-check` run, and the cryptography.md table
  updated if anything changed.
- **Each release:**
  - The CBOM is regenerated from `docs/security/cbom.cdx.json`. CI checks
    that file on every pull request (`tools/ci/check-cbom.sh`).
  - SHA512SUMS and the CBOM are signed with ML-DSA-87.
  - A pull request that adds or changes cryptography must update
    cryptography.md and the CBOM.
- **Quarterly** (with the threat-model review):
  - Re-read the inventory against the current NSA, NIST and CISA guidance.
    This includes the CISA CBOM guidance that EO 14412 section 5(d) asks
    for.
  - Check the distributions' OpenSSL and QtWebEngine versions.
  - Review the release key's custody.
- **Immediately**, on any of these:
  - a new advisory, or a break of an algorithm OST uses;
  - an OpenSSL or Chromium security release that touches TLS;
  - Microsoft announcing PQC for a service OST uses.

The maintainer (SECURITY.md, "Reporting a vulnerability") owns the review.
Each review is a pull request that touches cryptography.md, so its date and
outcome stay in the history.
