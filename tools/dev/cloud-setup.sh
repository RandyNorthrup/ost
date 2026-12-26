#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Builds and tests the desktop part in a cloud container that has docker but
# isn't CI's Ubuntu 26.04: a container of CI's own image (ubuntu:26.04) with
# the packages ci.yml's jobs install, kept between runs.
#
#   sh tools/dev/cloud-setup.sh                  set up (again: only starts it)
#   sh tools/dev/cloud-setup.sh run <command>    run in it, in this checkout
#   e.g. ... run sh tools/ci/qml-tests.sh desktop/tests/tst_app_rail_badge.qml
#
# It's for your own code, or code you have read: it is NOT a sandbox. Never run
# a stranger's change with it before reading it. The checkout is writable in
# there, because the build writes into it, and what is left in it runs outside
# too. Only .git is read-only, so that hooks and git's settings can't be
# changed. `git checkout -- <file>` doesn't work in there for the same reason:
# take a drill back with `git apply -R`, or outside.
#
# As root (it starts dockerd when none runs). Tested on Ubuntu 24.04 with 4
# cores (a Claude Code cloud session, 2026-12-26): 2.5 minutes from nothing,
# under a second again.
set -eu
src=$(cd "$(dirname "$0")/../.." && pwd)
# One container for each checkout: it holds that checkout's folder alone.
name=ost-ubuntu-26.04-$(printf %s "$src" | cksum | cut -d ' ' -f 1)

if ! docker info > /dev/null 2>&1; then
  setsid dockerd > /var/log/ost-dockerd.log 2>&1 < /dev/null &
  n=0
  until docker info > /dev/null 2>&1; do
    n=$((n + 1))
    [ "$n" -lt 60 ] || { echo "cloud-setup: dockerd didn't start:" >&2; tail -n 20 /var/log/ost-dockerd.log >&2; exit 1; }
    sleep 1
  done
fi

# The host's network, and the session's proxy settings and CA bundle
# (/root/.ccr) as they are now: a cloud session's proxy is on 127.0.0.1.
enter() {
  docker exec -w "$src" -e QMAKE=/usr/lib/qt6/bin/qmake6 -e CARGO_INCREMENTAL=0 -e GIT_OPTIONAL_LOCKS=0 \
    -e RUFF=/opt/ost-lint/bin/ruff \
    -e CARGO_PROFILE_DEV_DEBUG=0 -e CARGO_PROFILE_TEST_DEBUG=0 \
    -e HTTPS_PROXY -e NO_PROXY -e CARGO_HTTP_CAINFO -e SSL_CERT_FILE -e NODE_EXTRA_CA_CERTS \
    -e PIP_CERT -e GIT_SSL_CAINFO "$name" "$@"
}

if ! docker inspect "$name" > /dev/null 2>&1; then
  mkdir -p /root/.ccr
  # git's data, read-only. In a git worktree .git is a file, and the folder it
  # names lies in the main checkout: that one too, at its own path.
  git_ro=
  common_ro=
  if [ -e "$src/.git" ]; then
    git_ro=$src/.git:$src/.git:ro
    common=$(git -c safe.directory='*' -C "$src" rev-parse --git-common-dir)
    common=$(cd "$src" && cd "${common:?}" && pwd)
    [ "$common" = "$src/.git" ] || common_ro=$common:$common:ro
  fi
  docker create --name "$name" --init --network host -v "$src:$src" ${git_ro:+-v "$git_ro"} \
    ${common_ro:+-v "$common_ro"} -v /root/.ccr:/root/.ccr:ro \
    ubuntu:26.04 sleep infinity > /dev/null
fi
docker start "$name" > /dev/null

if [ "${1:-}" = run ]; then
  shift
  enter test -f /.ost-ready || { echo "cloud-setup: not set up yet: sh $0" >&2; exit 1; }
  enter "$@"
  exit
fi
if ! enter test -f /.ost-ready; then
  # ci.yml's packages: the build's (debian/control), the app's own (its
  # ost-desktop Depends), then the Lint, Clippy, Format and JavaScript jobs'.
  enter sh desktop/packaging/build-deb.sh --deps-only
  run=$(sed -n '/^Package: ost-desktop$/,/^Description:/p' "$src/desktop/packaging/debian/control" \
    | sed -n '/^Depends:/,/^[A-Z][A-Za-z-]*:/p' | sed '1s/^Depends://; $d' \
    | tr ',' '\n' | sed 's/(.*)//; s/|.*//; s/[[:space:]]//g' | grep -v '^[$]{' | grep .)
  # shellcheck disable=SC2086  # one package per word
  enter sh tools/ci/apt-install.sh install -y -q --no-install-recommends $run \
    qml6-module-qttest clang-format clang-tidy shellcheck nodejs npm python3-venv python3-pil \
    rust-clippy rustfmt ccache cpio curl desktop-file-utils python3-gi gir1.2-glib-2.0
  # ESLint and Ruff as ci.yml's Lint job installs them, each pinned by its file.
  enter npm ci --prefix tools/lint --ignore-scripts --no-audit --no-fund
  enter python3 -m venv /opt/ost-lint
  enter /opt/ost-lint/bin/pip install --quiet --no-cache-dir --require-hashes -r tools/lint/requirements.txt
  enter git config --system --add safe.directory "$src"
  enter touch /.ost-ready
fi
echo "cloud-setup: $name is ready ($(enter /usr/lib/qt6/bin/qmllint --version))"
