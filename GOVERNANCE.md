# Governance

How OST is run: who decides, who does what, and how the project carries on
if its maintainer can't.

## Model

OST is a single-maintainer project (sometimes called a "benevolent
dictator" model). The maintainer makes the final decision on everything in
the repository: what is built, what is merged, what is released and how the
community is moderated. Anyone may propose a change, and decisions are made
in public wherever they can be (security reports are the exception; see
[SECURITY.md](SECURITY.md)).

OST grew out of Mark Ruvald Pedersen's
[eisbaw/ost](https://github.com/eisbaw/ost). This repository,
[RandyNorthrup/ost](https://github.com/RandyNorthrup/ost), is maintained
independently of it.

## Roles

| Role | Who | Responsibilities |
|---|---|---|
| **Maintainer** | Randy Northrup ([RandyNorthrup](https://github.com/RandyNorthrup)), the repository owner | Sets the direction ([ROADMAP.md](ROADMAP.md)); reviews and merges pull requests; triages issues and discussions; handles security reports within the times in [SECURITY.md](SECURITY.md); publishes releases; looks after the repository's settings, CI and secrets; enforces the [Code of Conduct](CODE_OF_CONDUCT.md). |
| **Contributor** | Anyone who opens an issue, a discussion or a pull request | Follows [CONTRIBUTING.md](CONTRIBUTING.md) (tests with the change, code style, the [Developer Certificate of Origin](CONTRIBUTING.md#developer-certificate-of-origin)) and the Code of Conduct. |
| **Security reporter** | Anyone who reports a vulnerability privately | Reports as [SECURITY.md](SECURITY.md#reporting-a-vulnerability) describes and keeps the details private until the fix is released. Credited in [SECURITY.md](SECURITY.md#acknowledgements) unless they'd rather not be. |

The maintainer is the only person with write access to the repository
today. Everyone who has write access is named in the table above with their
role. Past contributors are on the
[contributors page](https://github.com/RandyNorthrup/ost/graphs/contributors).

The maintainer uses automated tools, including AI coding assistants, CI,
CodeQL and automated pull request reviews. They help find problems; they
don't replace the maintainer's decision, and the maintainer is responsible
for every change merged and every release.

## Access to sensitive resources

Everyone who can reach a sensitive resource of the project, and what they
can reach. Today that is one person.

| Resource | Who has access |
|---|---|
| Repository administration (settings, rulesets, branch protection, collaborators) | Randy Northrup (owner) |
| Write access and merging to `main`; pushing release tags | Randy Northrup |
| The `release` environment's secrets ([secrets and credentials](docs/security/secrets.md)) | Randy Northrup, and `release.yml` runs on a `v*` tag |
| Private vulnerability reports and draft security advisories | Randy Northrup |
| The project's [bestpractices.dev entry](https://www.bestpractices.dev/projects/17461) | Randy Northrup |

The person named under [Continuity](#continuity) holds the owner's
credentials only for an emergency and has no access in day-to-day work;
they aren't listed here by name.

## Granting access

Nobody gets any of the access above, or the right to approve or merge
changes, without these steps first:

1. **A track record in public.** Sustained contributions in this
   repository's pull requests, reviews and issues, as in
   [Becoming a maintainer](#becoming-a-maintainer).
2. **A known identity.** The maintainer confirms who the person is,
   beyond a GitHub handle: a real name, and a way to verify it (people
   who have met in person, a known employer or organization, or a
   long-standing public identity in other open-source projects).
3. **Two-factor authentication** on their GitHub account, as
   [below](#two-factor-authentication).
4. **The maintainer's decision, in writing.** The person is added to the
   tables in this file, in a pull request, before or with the access.
5. **Least privilege.** They get the lowest GitHub role that does the
   job, and only the secrets they need.

Access is removed when someone steps down or is removed
([Becoming a maintainer](#becoming-a-maintainer)), and the secrets they
could read are rotated ([secrets and credentials](docs/security/secrets.md#rotation)).

## Codebases

OST is developed in one repository,
[RandyNorthrup/ost](https://github.com/RandyNorthrup/ost). Everything
compiled into a release comes from it:

- the engine and terminal client (`src/`), the desktop app (`desktop/`)
  and the video effects (`vfx/`);
- three third-party crates kept in the tree under `vendor/`, copies at
  fixed upstream versions with OST's changes: `ksni` and
  `zbus-secret-service-keyring-store` (ported to zbus 6) and
  `qt-build-utils` (its QML compile step changed); see `Cargo.toml`'s
  `[patch.crates-io]`;
- the packaging for every format (`desktop/packaging/`), the AUR's
  `PKGBUILD`s included.

The [wiki](https://github.com/RandyNorthrup/ost/wiki) is the user
documentation; it is a separate Git repository but holds no code. Every
other dependency comes from crates.io, npm or the distributions, at the
versions and checksums in the lock files.

## How decisions are made

- **Day-to-day changes** are proposed as pull requests and decided by the
  maintainer when reviewing them ([code review](CONTRIBUTING.md#code-review)).
- **Larger changes** (a new feature area, a new dependency with a large
  footprint, a change to how OST is packaged or released) start as an issue
  or an [Ideas discussion](https://github.com/RandyNorthrup/ost/discussions/categories/ideas)
  so the approach is agreed before the work.
- **What OST does** is settled by Teams itself: OST aims to look and work
  like the Teams desktop app ([CONTRIBUTING.md](CONTRIBUTING.md#how-features-are-matched-to-teams)),
  so a disagreement about behaviour is usually resolved by checking what
  Teams does.
- **Disputes** are discussed in the issue or pull request. If they can't
  be resolved there, the maintainer decides and says why.
- **Code of Conduct** reports go to the maintainer as
  [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md#enforcement) describes.

## Becoming a maintainer

A contributor who has made sustained, significant contributions (reviews,
fixes, features or documentation over several months) and who follows the
Code of Conduct can be invited by the maintainer to become a co-maintainer.
A new maintainer:

1. is added to this file with their role and responsibilities;
2. gets write access to the repository, with two-factor authentication
   ([below](#two-factor-authentication));
3. may review and merge pull requests, triage issues and security reports
   and, once agreed with the existing maintainers, publish releases.

With more than one maintainer, decisions that can't be settled in
discussion are made by the maintainers together, with the repository owner
deciding a tie. A maintainer may step down at any time; a maintainer who
has been inactive for a year, or who breaks the Code of Conduct, can be
removed by the others. Removals are recorded in this file.

## Two-factor authentication

Everyone with write access to the repository, or access to its private
vulnerability reports, must have two-factor authentication turned on for
their GitHub account. It must use a cryptographic second factor: an
authenticator app (TOTP), a security key or a passkey, not SMS alone.

## Continuity

The project must be able to carry on if the maintainer dies, is
incapacitated, or otherwise can't or won't continue. For that:

- **A trusted person holds the repository owner's credentials** and can
  act on the project if the maintainer can't. Within a week of that being
  confirmed they can create and close issues, accept pull requests and
  publish releases, or hand the repository to a new maintainer.
- **Releases need no key that a person must hand over.** A release is
  built and published by
  [.github/workflows/release.yml](.github/workflows/release.yml) on GitHub's
  runners when a version tag is pushed. Its files are signed through
  Sigstore with GitHub's short-lived workflow identity
  ([Verifying a download](SECURITY.md#verifying-a-download)). The
  post-quantum ML-DSA-87 release key is an Actions secret of the
  repository's `release` environment
  ([release signing](docs/security/release-signing.md)), which the
  workflow uses itself. So whoever controls the repository can release.
- **Everything lives on GitHub**: code, issues, discussions, the wiki,
  releases and CI. There is no separate domain, website or server to keep
  running.
- **The licence allows anyone to continue.** OST is under the
  [MIT License](LICENSE); anyone may fork it and carry on.

## Changes to this document

Changes to this file are made by pull request, like any other change, and
are decided by the maintainer.
