# Secrets and credentials

How the project stores, uses, limits and rotates the secrets and
credentials it needs to build, test and release OST. Secrets that belong to
OST's users (their sign-in tokens) are a different subject: see
[SECURITY.md, "Data, tokens and system changes"](../../SECURITY.md#data-tokens-and-system-changes).

## The rules

- **Never in the repository.** No secret, token, password, private key or
  test-account credential is committed, not even in tests, fixtures,
  examples or logs. Tests use made-up values (`src/test_support.rs` signs
  in with a fake configuration against a local server).
- **Caught before it lands.** GitHub secret scanning with push protection
  is on for the repository, so a push that contains a recognised secret is
  refused. Code review checks for secrets as well
  ([CONTRIBUTING.md, "Code review"](../../CONTRIBUTING.md#code-review)).
- **Least privilege.**
  - Every workflow starts with read-only token permissions. A job that
    needs to write asks for that one permission itself.
  - The repository's default `GITHUB_TOKEN` permission is read-only.
  - Workflows never run on `pull_request_target`, so code from a pull
    request never runs with a secret.
  - Checkouts don't keep the token (`persist-credentials: false`).
- **Scoped to releases.** CI secrets live in the `release` environment,
  which only runs on `v*` tags. A dry run or a pull request never sees
  them.
- **Short-lived where possible.** Release files are signed through
  Sigstore with GitHub's short-lived workflow identity, so most signing
  needs no stored key at all.

## What exists and where

| Secret | Used for | Stored in | Who can use it |
|---|---|---|---|
| `GITHUB_TOKEN` | CI and release jobs (read, plus per-job writes such as attaching release files and attestations) | Issued by GitHub per run, expires when the run ends | The run that received it |
| Sigstore signing identity | Build-provenance and SBOM attestations on every release file | Nothing stored: Fulcio issues a certificate for the run's OIDC identity | `release.yml`'s attesting jobs: on a `v*` tag, on a branch dry run started by hand with `attest_dry_run`, and the bundled-source backfill on `main`. Each attestation names the workflow run and ref it came from, so a dry run's can't pass for a release's (`--source-ref refs/tags/...`) |
| `OST_RELEASE_MLDSA87_KEY` | The ML-DSA-87 signatures on `SHA512SUMS` and the CBOM ([release-signing.md](release-signing.md)) | The `release` environment's secrets (deployment limited to `v*` tags), plus the maintainer's offline backup | `release.yml`'s `release` job on a tag |
| Release tag signing key (SSH, Ed25519, `SHA256:OLTGrX/p0vds944AUztHhIEPOM80JwLsPaE+rgib6U8`) | Signing `v*` tags; release.yml refuses a tag it didn't sign ([release-signing.md](release-signing.md#signed-tags)) | The maintainer's release machine only (`~/.ssh/ost_release_tag_signing`, owner-only); the public key in `.github/release-tag-signers` | The maintainer |
| `AUR_SSH_KEY` (not created yet) | Publishing the AUR packages | Would go in the same `release` environment | `release.yml`'s `aur` job on a tag |
| The maintainer's GitHub account | Repository administration, merging, releases, private vulnerability reports | GitHub, protected by two-factor authentication ([GOVERNANCE.md](../../GOVERNANCE.md#two-factor-authentication)) | The maintainer |
| Test-account credentials (Microsoft 365 test tenant) | Live checks against Teams | The maintainer's password store, outside the repository and CI | The maintainer and the tools the maintainer runs |

The list of people with access to these is in
[GOVERNANCE.md, "Access to sensitive resources"](../../GOVERNANCE.md#access-to-sensitive-resources).
Today that is the maintainer alone.

## Adding a secret

1. Prefer a design that needs none (keyless signing, the run's own token).
2. Put it in the `release` environment (or a new environment with its own
   deployment rule), never in a repository-wide secret, unless every
   workflow needs it.
3. Pass it to the one step that uses it, through an environment variable.
   Never print it, never write it into an artifact, and remove any file
   that held it when the step ends.
4. Add it to the table above in the same pull request.

## Rotation

- **On a schedule.** The quarterly threat-model review
  ([crypto-agility.md](crypto-agility.md#review-cadence)) checks each entry
  above: whether it's still needed, who holds it, and whether to rotate it.
- **On suspicion.** If a secret may have leaked (it appeared in a log, an
  artifact, a commit or a report, or a machine that held it was
  compromised):
  1. Revoke it at once: delete the Actions secret, revoke the token or
     key, or change the password.
  2. Create a new one and store it as above.
  3. Find what it could reach and check for misuse: the audit log,
     releases and their attestations, the AUR and the test tenant.
  4. If a release could have been signed by someone else, publish a
     security advisory naming the affected releases. The ML-DSA key has its
     own steps in [release-signing.md](release-signing.md#rotating-or-revoking-the-key).
- **When someone leaves.** Remove their access, then rotate every secret
  they could read.
