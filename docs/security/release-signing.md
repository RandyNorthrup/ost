# Release signing (post-quantum)

Every OST release from 0.5.0 on carries a post-quantum signature next to
its GitHub build-provenance attestations (SECURITY.md, "Verifying a
download"):

| File | What it is |
|---|---|
| `SHA256SUMS` | SHA-256 of every released file (as before) |
| `SHA512SUMS` | SHA-512 of every released file (CNSA 2.0 lists SHA-384 and SHA-512) |
| `SHA512SUMS.mldsa87.sig` | ML-DSA-87 (FIPS 204) signature over `SHA512SUMS` |
| `ost-<version>.cbom.cdx.json` | The cryptography bill of materials ([cryptography.md](cryptography.md)) |
| `ost-<version>.cbom.cdx.json.mldsa87.sig` | ML-DSA-87 signature over the CBOM |
| `ost-release-mldsa87.pub.pem` | OST's release public key (also in the repository) |

The Sigstore attestations are signed with ECDSA P-256 (Fulcio's
certificates and the Rekor log), which a large quantum computer could
forge. The ML-DSA-87 signature is the one that stays sound then. ML-DSA-87
is the CNSA 2.0 signature algorithm "for all classification levels". NSA's
advisory of 2026-12-02 asks vendors to "re-sign software, firmware, and
update packages using the new algorithms" (PP-26-4956, section 4).

## OST's release key

- **Algorithm:** ML-DSA-87 (FIPS 204), pure mode with an empty context.
  The signature is over the file's bytes, with no pre-hash.
- **Public key:** [`keys/ost-release-mldsa87.pub.pem`](keys/ost-release-mldsa87.pub.pem).
  It is attached to each release as `ost-release-mldsa87.pub.pem`.
- **Fingerprint** (SHA-256 of the DER SubjectPublicKeyInfo):

  ```
  dec8d6e10c462bd18e7ad2dc7c0d0c4dd1fc56a41af4c9d377ff8a5b9aa36088
  ```

  To compute it yourself:
  `openssl pkey -pubin -in ost-release-mldsa87.pub.pem -outform DER | sha256sum`
- **Private key:**
  - It lives only in the Actions secret `OST_RELEASE_MLDSA87_KEY` of the
    repository's `release` environment, and in the maintainer's offline
    backup. Only runs on a `v*` tag may use that environment; release.yml's
    `release` job asks for it only on a tag, and a dry run never gets the
    key. There is no AUR deploy key today (without one, the `aur` job
    notes that the AUR packages were not updated); when one is added as
    `AUR_SSH_KEY`, it goes in the same environment, which the `aur` job
    also asks for only on a tag.
  - It was created on 2026-12-03 with OpenSSL 3.6
    (`openssl genpkey -algorithm ML-DSA-87`).
  - It never appears in the repository, a log or an artifact.
- **Where it's used:** release.yml's release job, step
  "ML-DSA-87 signatures". The runner's own OpenSSL is 3.0, which has no
  ML-DSA, so the step works like this:
  1. It writes the key to a temporary 0700 folder.
  2. It signs in an Ubuntu 26.04 container (OpenSSL 3.5) that has no
     network, with the key mounted read-only.
  3. It runs `tools/verify-release.sh` on the result, so the published
     key, the signatures and the sums are checked before anything is
     attached.
  4. It removes the key.

  A release without the secret fails. A dry run (which may run on any
  branch) never gets the key and is never signed with it, so a signature
  by this key always means a tagged release's files.

## Verifying a download

You need OpenSSL 3.5 or later, which has ML-DSA. That is Ubuntu 26.04,
Debian 13, Fedora 43 or later, Arch, or Homebrew's `openssl@3` on macOS.

1. Download the files you want, plus `SHA512SUMS`,
   `SHA512SUMS.mldsa87.sig` and `ost-release-mldsa87.pub.pem`, into one
   folder.
2. Run the script:

   ```
   sh verify-release.sh <folder> [<file> ...]
   ```

   The script is [`tools/verify-release.sh`](../../tools/verify-release.sh).
   Without file names it checks every file in the folder, so keep only
   the release's files there or name the ones to check. It does three
   checks:
   - The public key's fingerprint is the one above. The fingerprint is
     pinned in the script, and you can check it against this page or
     SECURITY.md.
   - The signature over `SHA512SUMS` verifies, and the CBOM's does too
     when the CBOM was downloaded.
   - Every file it checks is listed in `SHA512SUMS` and matches it; it
     names each one. A file the sums don't list fails: the signature
     doesn't cover it.

   Set `OST_RELEASE_PUBKEY` to use the key from a repository checkout
   instead of the downloaded copy.

By hand:

```
openssl pkey -pubin -in ost-release-mldsa87.pub.pem -outform DER | sha256sum   # the fingerprint above
openssl pkeyutl -verify -rawin -pubin -inkey ost-release-mldsa87.pub.pem \
  -in SHA512SUMS -sigfile SHA512SUMS.mldsa87.sig                              # "Signature Verified Successfully"
sha512sum -c --ignore-missing SHA512SUMS
```

## Signed tags

Release tags (`v*`) from v0.6.0 on are signed with an SSH key, so anyone can
check that a tag was made by the maintainer and not just pushed by someone
with access to the repository. Tags up to v0.5.0 were annotated but not
signed, and stay that way (release tags can't be moved or replaced):
`verify-tag` says `error: no signature found` for them.

- **The keys** allowed to sign a release tag are in
  [`.github/release-tag-signers`](../../.github/release-tag-signers)
  (git's allowed-signers format). Today that is one Ed25519 key:

  ```
  SHA256:OLTGrX/p0vds944AUztHhIEPOM80JwLsPaE+rgib6U8
  ```

  Its private half is on the maintainer's release machine only
  (`~/.ssh/ost_release_tag_signing`, readable by its owner alone), not in
  the repository or in CI.
- **Making a release tag:** the repository is set up with
  `gpg.format=ssh`, `user.signingKey` pointing at the key and
  `tag.gpgSign=true`, so `git tag -a vX.Y.Z -m "OST X.Y.Z"` (or
  `git tag -s`) signs it.
- **Enforced:** release.yml's first job checks the pushed tag with
  `git verify-tag` against `.github/release-tag-signers` as it is on
  `main` (not the tagged commit's copy), and checks that the signed tag
  object carries this tag's own name and points at the commit being
  released. An unsigned tag, a lightweight tag, one signed by any other
  key, or a signed tag pushed again under another name (say a
  `-rc1` tag pushed as the final version) stops the release before
  anything is built.
- **Verify a tag yourself:**

  ```sh
  git clone https://github.com/RandyNorthrup/ost && cd ost
  git -c gpg.ssh.allowedSignersFile=.github/release-tag-signers verify-tag v0.6.0
  ```

  It prints `Good "git" signature for randy.northrup@gmail.com with
  ED25519 key SHA256:OLTGrX/p0vds944AUztHhIEPOM80JwLsPaE+rgib6U8`.
- **Adding or replacing a signer** (a new maintainer, a new machine, a
  lost key) is a pull request that changes `.github/release-tag-signers`;
  remove a lost or leaked key the same way, and say so in CHANGELOG.md.
  Tags signed by a removed key still verify against the file from their
  release's time in the repository's history.

## Rotating or revoking the key

- **To rotate:**
  1. Generate a new key the same way.
  2. Replace the secret and `keys/ost-release-mldsa87.pub.pem`.
  3. Update the fingerprint here, in SECURITY.md, in
     `tools/verify-release.sh` and in release.yml's release notes.
  4. Note the change in CHANGELOG.md.

  Releases signed with the old key stay verifiable with the old public
  key from the repository's history.
- **If the private key leaks:**
  1. Delete the secret.
  2. Rotate the key.
  3. Publish a security advisory that names the affected releases.
  4. Re-sign the current release's `SHA512SUMS` with the new key.

  The Sigstore attestations stay an independent second check.
- **If ML-DSA ever needs a companion:** the same step can add an SLH-DSA
  (FIPS 205) signature as a second `.sig`. SLH-DSA is a stateless
  hash-based signature, and OpenSSL 3.5 supports it. See
  [crypto-agility.md](crypto-agility.md).
