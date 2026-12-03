# OpenSSF Best Practices and Scorecard

Where OST meets the [OpenSSF Best Practices badge](https://www.bestpractices.dev/)
criteria at the **passing** level, and what
[OpenSSF Scorecard](https://scorecard.dev/) reports. The badge is a
self-certification: the maintainer answers each criterion on
bestpractices.dev, and this page is the evidence to answer it with. It was
checked against the criteria in
[criteria.yml](https://github.com/coreinfrastructure/best-practices-badge/blob/main/criteria/criteria.yml)
(passing level, as of 2026-12-03).

Status: every MUST criterion is met by the repository. The project isn't
registered on bestpractices.dev yet; that needs the maintainer's GitHub
sign-in ([Registering the badge](#registering-the-badge)). A few criteria
are statements about the maintainers themselves (secure-design knowledge,
response times), marked **maintainer confirms** below.

Links are to `main`; "the form" means the bestpractices.dev questionnaire.

## Basics

| Criterion | Level | Met | Evidence |
|---|---|---|---|
| `description_good`: what the software does | MUST | Yes | [README.md](../../README.md), first paragraph ("a native Linux clone of the Microsoft Teams desktop app") |
| `interact`: how to get it, give feedback, contribute | MUST | Yes | README ("Install", "Contributing"); [releases](https://github.com/RandyNorthrup/ost/releases); [issues](https://github.com/RandyNorthrup/ost/issues) |
| `contribution`: contribution process | MUST | Yes | https://github.com/RandyNorthrup/ost/blob/main/CONTRIBUTING.md |
| `contribution_requirements`: requirements for acceptable contributions | SHOULD | Yes | [CONTRIBUTING.md](../../CONTRIBUTING.md) "Code style", "Test", "Pull requests" (fmt, clippy `-D warnings`, tests, dependency policy) |
| `floss_license` | MUST | Yes | MIT ([LICENSE](../../LICENSE)) |
| `floss_license_osi` | SUGGESTED | Yes | MIT is OSI-approved |
| `license_location`: licence in a standard place | MUST | Yes | https://github.com/RandyNorthrup/ost/blob/main/LICENSE |
| `documentation_basics` | MUST | Yes | README, [docs/desktop.md](../desktop.md) (build, run, harness), the [wiki](https://github.com/RandyNorthrup/ost/wiki) (installation, building, usage) |
| `documentation_interface`: the external interface | MUST | Yes | `teams-cli --help` and its subcommands' help; [docs/desktop.md](../desktop.md) (launch options, environment variables); [hardening guide](hardening.md#environment-variables) |
| `sites_https` | MUST | Yes | Everything is on github.com (repository, releases, wiki, discussions), HTTPS only |
| `discussion`: searchable, URL-addressable discussion | MUST | Yes | [Issues](https://github.com/RandyNorthrup/ost/issues), [Discussions](https://github.com/RandyNorthrup/ost/discussions) |
| `english` | SHOULD | Yes | Documentation and issues in English |
| `maintained` | MUST | Yes | Commits and releases every week (0.4.0–0.4.2 in November–December 2026) |

## Change control

| Criterion | Level | Met | Evidence |
|---|---|---|---|
| `repo_public` | MUST | Yes | https://github.com/RandyNorthrup/ost |
| `repo_track`: who changed what, when | MUST | Yes | Git history; every change through a pull request |
| `repo_interim`: interim versions, not only releases | MUST | Yes | `main` and the pull request branches are public |
| `repo_distributed` | SUGGESTED | Yes | Git |
| `version_unique` | MUST | Yes | Every release has its own version (`Cargo.toml`; the release workflow refuses a tag that doesn't match it) |
| `version_semver` | SUGGESTED | Yes | [CHANGELOG.md](../../CHANGELOG.md) states Semantic Versioning |
| `version_tags` | SUGGESTED | Yes | `vX.Y.Z` tags; each release is built from its tag |
| `release_notes` | MUST | Yes | https://github.com/RandyNorthrup/ost/blob/main/CHANGELOG.md (Keep a Changelog) and each [release page](https://github.com/RandyNorthrup/ost/releases) |
| `release_notes_vulns`: fixed public vulnerabilities named | MUST | Yes | CHANGELOG's "Security" section per release (0.4.2, 0.4.1); SECURITY.md "Reporting a vulnerability" step 3 (advisory and CVE named in the release notes). No release so far fixed a vulnerability that had a CVE. |

## Reporting

| Criterion | Level | Met | Evidence |
|---|---|---|---|
| `report_process`: how to report bugs | MUST | Yes | https://github.com/RandyNorthrup/ost/issues/new/choose (the "Report a problem" form); CONTRIBUTING "Where to ask"; in the app, Settings and more ▸ Feedback ▸ Report a problem |
| `report_tracker` | SHOULD | Yes | GitHub Issues |
| `report_responses`: most bug reports in the last 2–12 months acknowledged | MUST | Yes, **maintainer confirms** | e.g. [#34](https://github.com/RandyNorthrup/ost/issues/34), [#35](https://github.com/RandyNorthrup/ost/issues/35), [#1](https://github.com/RandyNorthrup/ost/issues/1) were answered |
| `enhancement_responses` | SHOULD | Yes, **maintainer confirms** | Ideas in [Discussions](https://github.com/RandyNorthrup/ost/discussions/categories/ideas) and issues are answered |
| `report_archive`: public archive of reports | MUST | Yes | https://github.com/RandyNorthrup/ost/issues?q=is%3Aissue |
| `vulnerability_report_process` | MUST | Yes | https://github.com/RandyNorthrup/ost/blob/main/SECURITY.md#reporting-a-vulnerability |
| `vulnerability_report_private` | MUST | Yes | GitHub private vulnerability reporting is on: https://github.com/RandyNorthrup/ost/security/advisories/new |
| `vulnerability_report_response`: initial response within 14 days | MUST | Yes, **maintainer confirms** | SECURITY.md commits to acknowledging within 14 days; the two security reports so far (#34, #35, 2026-11-27) were answered the same week |

## Quality

| Criterion | Level | Met | Evidence |
|---|---|---|---|
| `build`: a working build system | MUST | Yes | Cargo (`cargo build -p ost-desktop`, `cargo build --bin teams-cli`); [docs/desktop.md](../desktop.md#build); packages: `desktop/packaging/build-*.sh` |
| `build_common_tools` | SUGGESTED | Yes | Cargo, CMake (Qt), `just` |
| `build_floss_tools` | SHOULD | Yes | Rust, Qt, GCC/Clang, CMake: all FLOSS |
| `test`: an automated test suite, documented | MUST | Yes | `cargo test` (engine, desktop backend, video effects), `node --test desktop/tests/*.test.mjs`; [CONTRIBUTING.md "Test"](../../CONTRIBUTING.md#test) |
| `test_invocation`: the standard way | SHOULD | Yes | `cargo test`, `node --test` |
| `test_most`: most of the code | SUGGESTED | Partly | Unit tests across the engine's parsers, protocol and calling code and the desktop backend; the QML UI is checked with the test harness (not all automated in CI) |
| `test_continuous_integration` | SUGGESTED | Yes | [.github/workflows/ci.yml](../../.github/workflows/ci.yml): every push and pull request |
| `test_policy`: tests added with new functionality | MUST | Yes | [CONTRIBUTING.md "Test"](../../CONTRIBUTING.md#test): "Tests come with the change" |
| `tests_are_added`: evidence the policy is followed | MUST | Yes | Changes land with their tests, e.g. TASK-0462 (12b79502: app host hardening, `desktop/tests/media_gate.test.mjs`), TASK-0483 (e451434a), TASK-0470 (420a5663); `git log --diff-filter=A -- desktop/tests` lists more, and the Rust tests sit in each module's `#[cfg(test)]` |
| `tests_documented_added`: the policy is in the contribution instructions | SUGGESTED | Yes | CONTRIBUTING.md "Test" and "Pull requests" |
| `warnings`: compiler warnings or a linter enabled | MUST | Yes | `cargo clippy --workspace --all-targets -- -D warnings` in CI (ci.yml "Clippy"), with the desktop test harness linted too |
| `warnings_fixed` | MUST | Yes | CI fails on any warning, so none are merged |
| `warnings_strict`: maximally strict where practical | SUGGESTED | Yes | Warnings are errors in CI; `clippy.toml` documents its one relaxed threshold |

## Security

| Criterion | Level | Met | Evidence |
|---|---|---|---|
| `know_secure_design` | MUST | Yes, **maintainer confirms** | The design documents applied in the code: [threat model](threat-model.md) (STRIDE per trust boundary), [data flows](data-flows.md), [hardening guide](hardening.md); least privilege (Flatpak permissions, token host allowlists), fail-safe defaults (release builds refuse test hooks) |
| `know_common_errors` | MUST | Yes, **maintainer confirms** | Mitigations for the common classes are in the threat model: injection into embedded pages (serialized values), URI-scheme links (#34), origin checks (#35), path traversal, log redaction of credentials, untrusted HTML sanitized |
| `crypto_published`: only published algorithms and protocols | MUST | Yes | TLS (system OpenSSL through `native-tls`), SRTP (RFC 3711: AES-CM, HMAC-SHA1), STUN/TURN message integrity (RFC 5389/5766), OAuth 2.0 with PKCE for sign-in; no home-grown cryptography |
| `crypto_call`: call dedicated crypto libraries | SHOULD | Yes | OpenSSL for TLS; RustCrypto's `aes`, `ctr`, `hmac`, `sha1`, `sha2`, `md-5` crates for SRTP and STUN/TURN; the keyring through the Secret Service |
| `crypto_floss` | MUST | Yes | OpenSSL (Apache-2.0), RustCrypto (MIT/Apache-2.0) |
| `crypto_keylength`: NIST minimum key lengths by default | MUST | Yes | TLS keys and suites from the system OpenSSL's defaults (which meet NIST 2030 minimums); SRTP uses 128-bit AES keys, as the protocol Teams negotiates |
| `crypto_working`: no broken algorithms by default | MUST | Yes | MD5 and HMAC-SHA1 appear only where the protocol requires them: TURN's long-term credential key (RFC 5766: MD5 of user, realm and password, a key derivation, not a signature) and STUN/SRTP message authentication (HMAC-SHA1, still unbroken as a MAC). Neither is used for anything else. |
| `crypto_weaknesses`: no algorithms with known serious weaknesses | SHOULD | Partly | As above: SHA-1 (as HMAC) and MD5 (TURN key) are required by the protocols Microsoft's media servers use; OST can't choose others |
| `crypto_pfs`: perfect forward secrecy for key agreement | SHOULD | Partly | TLS 1.2/1.3 with ECDHE (OpenSSL's defaults) for every service connection. Call media keys are SDES keys carried in the TLS-protected signalling (as Teams does), which has no forward secrecy of its own. |
| `crypto_password_storage` | MUST | N/A | OST never stores user passwords: sign-in is OAuth 2.0 in Microsoft's page; only tokens are kept, in the system keyring (SECURITY.md "Token storage") |
| `crypto_random`: a cryptographically secure RNG for keys and nonces | MUST | Yes | `getrandom` (the OS CSPRNG) for SRTP keys, SDP crypto keys and other secrets (`src/calling/srtp.rs`, `src/calling/sdp.rs`) |
| `delivery_mitm`: delivery resists MITM | MUST | Yes | Releases from GitHub over HTTPS, with Sigstore-signed build-provenance attestations (SECURITY.md "Verifying a download") |
| `delivery_unsigned`: no hashes over HTTP | MUST | Yes | `SHA256SUMS` is served over HTTPS and is itself attested |
| `vulnerabilities_fixed_60_days` | MUST | Yes | No open Dependabot or code scanning alert (2026-12-03). The open findings in the threat model's [risk register](threat-model.md#residual-risk-register) became public on 2026-12-03 (#166); see the note below |
| `vulnerabilities_critical_fixed` | SHOULD | Yes | Critical issues are fixed in the next release (SECURITY.md "Dependency policy") |
| `no_leaked_credentials` | MUST | Yes | Secret scanning and push protection are on; CONTRIBUTING forbids committing tokens; logs redact credentials |

Note on `vulnerabilities_fixed_60_days`: the residual risk register's open
medium items were published on 2026-12-03, so the 60-day window ends on
**2027-02-01**. They each have a fix task; the maintainer re-checks this
criterion against the register before answering it.

## Analysis

| Criterion | Level | Met | Evidence |
|---|---|---|---|
| `static_analysis`: a static analysis tool on every release | MUST | Yes | CodeQL (GitHub default setup: Rust, C/C++, JavaScript/TypeScript, Python, GitHub Actions) on every push and pull request; Clippy with warnings as errors in CI. Justification for the form: "CodeQL default setup and cargo clippy -D warnings run on every pull request and push to main (ci.yml)." |
| `static_analysis_common_vulnerabilities` | SUGGESTED | Yes | CodeQL's security queries; `cargo deny`/`cargo audit` for dependencies |
| `static_analysis_fixed`: medium+ findings fixed promptly | MUST | Yes | No open code scanning alert (2026-12-03); alerts are fixed, never dismissed without the maintainer's review |
| `static_analysis_often` | SUGGESTED | Yes | Every push and pull request |
| `dynamic_analysis`: a dynamic analysis tool before releases | SUGGESTED | Yes | Fuzzing of every parser of network input every week ([docs/fuzzing.md](../fuzzing.md), [.github/workflows/fuzz.yml](../../.github/workflows/fuzz.yml)); the test suites |
| `dynamic_analysis_unsafe`: memory-unsafe code checked with e.g. sanitizers | SUGGESTED | Partly | The fuzz targets run under AddressSanitizer (cargo-fuzz's default); sanitizer and Miri runs for the C++ glue and `unsafe` Rust are being added (TASK-0509) |
| `dynamic_analysis_enable_assertions` | SUGGESTED | Yes | Tests and fuzzing run with debug assertions on |
| `dynamic_analysis_fixed`: medium+ findings fixed promptly | MUST | Yes | Fuzz findings fail the weekly run and are fixed with a regression input in `fuzz/regressions` |

## OpenSSF Scorecard

[`.github/workflows/scorecard.yml`](../../.github/workflows/scorecard.yml)
runs Scorecard every week, on every push to `main` and when branch
protection changes, publishes the score (the README's badge) and puts the
findings in code scanning. Before it existed, Scorecard 5.7.0 was run by
hand against `main` (294dd1b9, 2026-12-03): **5.8 / 10**.

| Check | Before | What was done | Expected |
|---|---|---|---|
| Binary-Artifacts | 10 | — | 10 |
| Branch-Protection | 3 | Needs repository settings: [below](#repository-settings-for-the-maintainer) | up to 8–10 |
| CI-Tests | 10 | — | 10 |
| CII-Best-Practices | 0 | This page; registration needs the maintainer | 5 (passing badge) |
| Code-Review | 0 | Needs approving reviews on merged pull requests ([below](#repository-settings-for-the-maintainer)) | rises as reviewed PRs merge |
| Contributors | 6 | Not something the repository can change | 6 |
| Dangerous-Workflow | 10 | Checked: no `pull_request_target`, untrusted input only through environment variables | 10 |
| Dependency-Update-Tool | 10 | `.github/dependabot.yml` added (cargo, Actions, npm, pip) | 10 |
| Fuzzing | 10 | — | 10 |
| License | 10 | — | 10 |
| Maintained | 0 | The repository is under 90 days old; rises by itself after 2027-02-02 | 10 |
| Packaging | ? | Detects publishing to package registries; OST publishes GitHub releases and the AUR | ? |
| Pinned-Dependencies | 9 | fuzz.yml (and later sanitizers.yml) piped the rustup installer into `sh`; both now run a pinned rustup-init checked against its SHA-256. Every action in every workflow is pinned by full SHA. | 10 |
| SAST | 10 | — | 10 |
| Security-Policy | 10 | — | 10 |
| Signed-Releases | 0 | Releases now attach their Sigstore attestation bundles as `ost-<version>.intoto.jsonl`, which Scorecard counts as provenance; the score rises with each new release (it looks at the last 5). Immutable releases need a setting ([below](#repository-settings-for-the-maintainer)). | 10 after 5 releases |
| Token-Permissions | 0 | prune-runs.yml had `actions: write` at the top level; moved to its job. Every workflow's top level is read-only or empty. | 10 |
| Vulnerabilities | 6 | `ws` 8.21.3 (GHSA-37g9-w4hg-h9qr) in the Loop host's npm lock file: overridden to 8.23.0 (not in the browser bundle, which is byte-for-byte unchanged). The other three are RustSec "unmaintained" notices for zbus 5's dependencies, accepted until 2027-02-25 (deny.toml) | 7 until zbus 6 can be used |

Scorecard 5.7.0 run with `--local` on the branch afterwards:
Token-Permissions 10, Pinned-Dependencies 10, Dangerous-Workflow 10,
Dependency-Update-Tool 10 (with sanitizers.yml included, after #196).

## Repository settings for the maintainer

These need the repository owner and can't be changed from a pull request.

1. **Required checks** (Settings ▸ Branches ▸ `main` ▸ Require status
   checks): today Format, Clippy and Build and test. Add **Dependency
   audit**, **JavaScript tests**, **Release build refuses test-harness
   flags** and **Ubuntu 26.10 package**, and turn on **Require branches to
   be up to date before merging**. (CI's `changes` job skips these on a
   docs-only push after a passing run, and GitHub counts a skipped required
   check as passing, so this doesn't block documentation commits.)
2. **Require a pull request before merging** with **1 approval**,
   **Dismiss stale approvals when new commits are pushed**, **Require
   approval of the most recent reviewable push** and **Require review from
   Code Owners** (add a `.github/CODEOWNERS`, e.g. `* @RandyNorthrup`).
   Scorecard's Code-Review and Branch-Protection checks want these. With a
   single maintainer, approvals have to come from a second account or a
   trusted reviewer.
3. **Do not allow bypassing the above settings** (include administrators).
4. **Require conversation resolution before merging** (the coordinator's
   merge gate already asks for it).
5. **Immutable releases** (Settings ▸ General ▸ Releases ▸ Enable release
   immutability): a published release's files and tag can't be changed.
   Scorecard's Signed-Releases check looks for it. The release workflow
   already creates a new release as a draft, attaches every file and only
   then publishes it, as immutable releases need. Two things stop working
   on a published release once it's on, so do them first or not at all:
   the bundled-source backfill (`-f source_for_tag=...`, which attaches to
   an existing release; run the outstanding Q26 backfills before turning
   it on) and redoing a tag's release with `-f dry_run=false`. A release
   drafted by hand before its tag is pushed still works: the workflow
   attaches the files to the draft, and publishing it is the last step.
6. **Tag protection** (Settings ▸ Rules ▸ Rulesets ▸ a tag ruleset for
   `v*`): restrict creation, update and deletion of release tags to the
   maintainer, since a pushed tag starts a release.
7. Optional: **secret scanning for non-provider patterns** and **validity
   checks** (Settings ▸ Code security).

Already on: private vulnerability reporting, Dependabot alerts and security
updates, secret scanning with push protection, CodeQL default setup, force
pushes and deletion of `main` blocked.

## Registering the badge

1. Sign in at https://www.bestpractices.dev/ with the GitHub account that
   owns RandyNorthrup/ost.
2. **Get Your Badge Now** ▸ choose `RandyNorthrup/ost`; the form fills in
   what it can detect from the repository.
3. Answer each criterion with the evidence in the tables above (the URL
   column is what the form asks for where a URL is required). Answer the
   **maintainer confirms** rows from your own knowledge.
4. When it shows "passing", copy the project number from the badge URL and
   add the badge to the README next to the Scorecard badge:
   `[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/<N>/badge)](https://www.bestpractices.dev/projects/<N>)`.
   Scorecard's CII-Best-Practices check then reads it.
