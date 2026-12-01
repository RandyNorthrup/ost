# Changelog

Notable changes to OST, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Releases up to 0.4.0 are
described on their [GitHub release pages](https://github.com/RandyNorthrup/ost/releases).

## [Unreleased]

### Added

- A .deb for Ubuntu 26.10 (`ost-desktop_<version>-1.ubuntu26.10_amd64.deb`
  and `teams-cli_<version>-1.ubuntu26.10_amd64.deb`), built in Ubuntu 26.10
  against its Qt 6.11, in `SHA256SUMS` and with a build-provenance
  attestation like every release file. The Ubuntu 26.04 .deb doesn't
  install on 26.10: it needs Qt 6.10's private ABI. CI builds the 26.10
  package, installs it with apt and starts the app headless on every change.
