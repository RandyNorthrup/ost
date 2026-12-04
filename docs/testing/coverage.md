# Test coverage

OST's target is **80% of statements** in the Rust code (CONTRIBUTING.md,
"Test"; the OpenSSF Best Practices silver criterion
`test_statement_coverage80`).

## How it's measured

The [Coverage workflow](../../.github/workflows/coverage.yml) runs the unit
tests of the engine (`teams-cli`), the desktop backend (`ost-desktop`) and
the video effects (`ost-vfx`) under
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov), with the
features CI tests (`teams-cli/audio,video,screencast`), in the same Ubuntu
26.04 container and distribution Rust as CI. Statement coverage is
llvm-cov's **line** coverage: the share of source lines with code that ran
at least once. Like every cargo-llvm-cov report, the count includes the
`#[cfg(test)]` modules compiled into the crates.

It runs on every push to `main`, every Monday, by hand, and on pull
requests that change the workflow. The run's summary has the totals and a
per-file table; the `coverage-lcov` artifact has `lcov.info` for editors and
other tools.

**The floor.** The run fails when line coverage is below
`COVERAGE_FLOOR` in the workflow. Raise the floor as coverage grows; never
lower it to make a run pass: add tests instead.

Run it locally (it needs `llvm-cov`/`llvm-profdata` matching rustc's LLVM;
on Ubuntu 26.04 that's the `llvm-21` package):

```bash
LLVM_COV=/usr/bin/llvm-cov-21 LLVM_PROFDATA=/usr/bin/llvm-profdata-21 \
cargo llvm-cov --lib --bins -p teams-cli -p ost-desktop -p ost-vfx \
  --features teams-cli/audio,teams-cli/video,teams-cli/screencast --summary-only
```

## Testing network code

Most of the engine talks to Microsoft's services. Its tests run the real
request code against a local HTTPS server instead
([`src/test_support.rs`](../../src/test_support.rs), test builds only):

- `MockServer::start()` starts a server with its own certificate authority
  and points the test thread's shared HTTP clients
  (`token_hosts::http_client`, `transfer_client`, `plain_client`) at it.
  They keep every production setting (https only, the redirect policy, the
  timeouts) but resolve every host to the server and trust only its
  authority, which signs a certificate for whatever host is asked for.
- `server.sign_in()` gives the thread a signed-in test configuration in
  place of the user's profile and keyring (`Config::shared`/`load` return
  it, `Config::save` replaces it) and returns a `TeamsClient` over it.
- Routes answer by method and URL prefix (`server.json`, `server.on`,
  `server.sequence`); unmatched requests get a 404 naming them.
  `server.requests()` returns what was sent (method, URL, headers, body)
  for the test to check.

Tests that use it run on one thread (plain `#[tokio::test]`). Nothing they
do reaches the network, the keyring or the real configuration.

## Left out of the measurement

Only code that can't run in CI is left out: it needs hardware (cameras,
audio devices, HID telephony headsets, Bluetooth), a desktop portal, or a
live Microsoft service. CI's distribution Rust has no `#[coverage(off)]`,
so these are whole files, matched by `COVERAGE_IGNORE` in the workflow.
Whatever in them can run without the device (parsers, state) is still
tested.

| File | Why it can't run in CI |
|------|------------------------|
| _(none yet)_ | |
