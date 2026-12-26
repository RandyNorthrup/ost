#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# The dependency policy check (SECURITY.md, "Dependency policy"): every crate
# in Cargo.lock, for every workspace member, and the npm packages of the Loop
# host's bundle, against
#   - cargo deny: RustSec advisories (vulnerable, unmaintained, unsound or
#     yanked crates), licences (deny.toml's allow list), sources (crates.io
#     only) and bans;
#   - cargo audit: RustSec vulnerabilities;
#   - npm audit: the GitHub Advisory Database, for the Loop host's bundle
#     (desktop/vendor/fluid-loader);
#   - the review dates of the advisories deny.toml and .cargo/audit.toml
#     accept: an exception past its "Review by" date fails until someone
#     looks at it again.
# Each failure says what it means and how to fix it.
#
#   sh tools/ci/dependency-audit.sh [--install <dir>]
#
# --install downloads cargo-deny and cargo-audit (the exact releases below,
# checked against their SHA-256) into <dir>/bin and uses them; without it
# they must be on PATH. CI's "Dependency audit" job runs it on every push
# and pull request, and the Advisories workflow every day on main.
set -u

CARGO_DENY_URL=https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.1/cargo-deny-0.22.1-x86_64-unknown-linux-musl.tar.gz
CARGO_DENY_SHA256=13f7e825e9cb811c2f8de63f29b0f45851dfb53004029f0f2501af524728364d
CARGO_AUDIT_URL=https://github.com/rustsec/rustsec/releases/download/cargo-audit/v0.23.0/cargo-audit-x86_64-unknown-linux-musl-v0.23.0.tgz
CARGO_AUDIT_SHA256=4f01c74ed84b2dffd0b1d37012a62cdf2a92c96e25bdf8eec7fcc0d4d3eb7811

POLICY="SECURITY.md#dependency-policy"

if [ "${1:-}" = --install ]; then
  d=${2:?--install needs a directory}
  set -e
  mkdir -p "$d/bin"
  curl -fsSL --retry 5 --retry-all-errors --connect-timeout 30 -o "$d/deny.tar.gz" "$CARGO_DENY_URL"
  curl -fsSL --retry 5 --retry-all-errors --connect-timeout 30 -o "$d/audit.tar.gz" "$CARGO_AUDIT_URL"
  printf '%s  %s\n' "$CARGO_DENY_SHA256" "$d/deny.tar.gz" "$CARGO_AUDIT_SHA256" "$d/audit.tar.gz" | sha256sum -c -
  tar -xzf "$d/deny.tar.gz" -C "$d/bin" --strip-components=1 --wildcards '*/cargo-deny'
  tar -xzf "$d/audit.tar.gz" -C "$d/bin" --strip-components=1 --wildcards '*/cargo-audit'
  set +e
  PATH="$d/bin:$PATH"
  export PATH
fi

failed=""

# fail <title> <message>: a GitHub annotation in CI, a plain line elsewhere.
fail() {
  failed="$failed $1"
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    echo "::error title=$1::$2"
  else
    echo "error: $1: $2" >&2
  fi
}

for check in advisories licenses sources bans; do
  echo "== cargo deny check $check"
  if ! cargo deny --workspace --locked check "$check"; then
    case $check in
      advisories) fail "cargo deny: advisories" "a crate in Cargo.lock has a RustSec advisory (vulnerable, unmaintained, unsound or yanked; the report above names it). Update it (cargo update -p <crate>, or a newer version of the crate that pulls it in) or replace it. Only when no fixed version exists yet: add the advisory to deny.toml [advisories] ignore AND .cargo/audit.toml with the reason and a 'Review by' date at most 3 months out ($POLICY)." ;;
      licenses) fail "cargo deny: licenses" "a crate's licence isn't in deny.toml's [licenses] allow list (the report above names the crate and licence). Use another crate, or, if the licence is compatible with OST's MIT licence and the packages' notices, add a reviewed exception to deny.toml and regenerate the notices with 'just notices' ($POLICY)." ;;
      sources) fail "cargo deny: sources" "a crate comes from somewhere other than crates.io (a git repository or another registry). Depend on a crates.io release instead ($POLICY)." ;;
      bans) fail "cargo deny: bans" "a banned crate or a wildcard version requirement is in the graph (the report above names it); see deny.toml [bans] ($POLICY)." ;;
    esac
  fi
done

echo "== cargo audit"
if ! cargo audit; then
  fail "cargo audit" "a crate in Cargo.lock has a RustSec vulnerability (the report above names the advisory and the fixed versions). Update it; only when no fix exists yet, add it to .cargo/audit.toml AND deny.toml with the reason and a 'Review by' date ($POLICY)."
fi

# The npm packages OST ships: the Loop host's bundle (desktop/vendor/fluid-
# loader, built into ost-desktop). The linters' npm and pip packages and the
# Actions never ship; Dependabot alerts cover those.
echo "== npm audit (desktop/vendor/fluid-loader)"
if ! command -v npm >/dev/null 2>&1; then
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    fail "npm audit" "npm isn't installed, so the Loop host's npm packages weren't checked."
  else
    echo "warning: npm isn't installed; the Loop host's npm packages weren't checked" >&2
  fi
elif ! (cd desktop/vendor/fluid-loader && npm audit --package-lock-only --omit=dev); then
  fail "npm audit" "an npm package in the Loop host's bundle (desktop/vendor/fluid-loader/package-lock.json) has a known vulnerability (the report above names it). Update it in package.json/package-lock.json (an 'overrides' entry for a nested package), rebuild the bundle as desktop/vendor/fluid-loader/PROVENANCE.md describes, and regenerate the notices ($POLICY)."
fi

echo "== review dates of the accepted advisories"
# words <lines>: the lines on one line, separated by spaces.
words() { printf '%s' "$1" | tr '\n' ' '; }
today=$(date -u +%Y-%m-%d)
overdue=$(grep -ho 'RUSTSEC-[0-9]*-[0-9]*.*Review by [0-9]\{4\}-[0-9]\{2\}-[0-9]\{2\}' deny.toml .cargo/audit.toml \
  | sed 's/^\(RUSTSEC-[0-9]*-[0-9]*\).*Review by \([0-9-]*\)$/\2 \1/' | sort -u \
  | awk -v t="$today" '$1 < t { print $2 " (review by " $1 ")" }')
ids_deny=$(grep -o 'id = "RUSTSEC-[0-9]*-[0-9]*"' deny.toml | grep -o 'RUSTSEC-[0-9-]*' | sort -u)
ids_audit=$(grep -o '"RUSTSEC-[0-9]*-[0-9]*"' .cargo/audit.toml | tr -d '"' | sort -u)
undated=$(grep 'id = "RUSTSEC-' deny.toml | grep -v 'Review by [0-9]\{4\}-[0-9]\{2\}-[0-9]\{2\}' | grep -o 'RUSTSEC-[0-9-]*')
if [ -n "$undated" ]; then
  fail "accepted advisory undated" "deny.toml accepts these advisories without a 'Review by YYYY-MM-DD' date in their reason: $(words "$undated") ($POLICY)."
elif [ -n "$overdue" ]; then
  fail "accepted advisory overdue" "these accepted advisories are past their review date: $(words "$overdue")- check whether a fix exists now; update the crate, or renew the date in deny.toml and .cargo/audit.toml with the reason ($POLICY)."
elif [ "$ids_deny" != "$ids_audit" ]; then
  fail "accepted advisories differ" "deny.toml [advisories] ignore and .cargo/audit.toml [advisories] ignore must list the same advisories (deny.toml: $(words "$ids_deny"); audit.toml: $(words "$ids_audit")) ($POLICY)."
else
  echo "every accepted advisory is within its review date: $(words "$ids_deny")"
fi

if [ -n "$failed" ]; then
  echo "dependency policy check failed:$failed" >&2
  exit 1
fi
echo "dependency policy check passed"
