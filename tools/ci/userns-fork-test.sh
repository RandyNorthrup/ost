#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# TASK-1215: WebEngine's user-namespace check through glibc's fork (desktop/src/userns_check.c).
#
#   sh tools/ci/userns-fork-test.sh             the reproducer (tools/ci/userns-fork-test.c)
#   sh tools/ci/userns-fork-test.sh --binary <ost-desktop>   the binary exports clone, and only that
#
# The reproducer, from the top of the tree, with cc: a shared library calls clone(CLONE_NEWUSER |
# SIGCHLD) as WebEngine does, its child allocates 21 bytes as Chromium's does, while 4 threads
# allocate in malloc's one arena. Built plain it must hang within 2000 rounds (the test's own
# proof); linked with userns_check.c it must not hang in 20000. The harness build's switch
# (OST_USERNS_CHECK=clone) must hang again, and with user namespaces refused by a seccomp filter
# both builds must give the caller the same answer (-1, the same errno). Where user namespaces
# are refused (a container's seccomp filter) nothing can be tested: it says so and exits 77,
# never 0.
#
# --binary: `nm -D --defined-only` of an ost-desktop finds clone in its text, and no other defined
# dynamic symbol of its own: the C++ objects every Qt program exports (GNU unique "u" and weak "V"
# template statics from Qt's headers) and the linker's own (listed below) aside.
set -eu

# exports_check <name>: reads "<type> <symbol>" lines (nm -D --defined-only's last two columns).
exports_check() {
  syms=$(cat)
  echo "$syms" | grep -qx 'T clone' || { echo "error: $1 doesn't define clone in its dynamic symbols"; return 1; }
  other=$(echo "$syms" | grep -v -e '^u ' -e '^V ' | grep -vx -e 'T clone' -e 'R _IO_stdin_used' -e 'D __data_start' \
    -e 'W data_start' -e 'B __bss_start' -e 'D _edata' -e 'B _end' -e 'D __dso_handle' || true)
  if [ -n "$other" ]; then
    echo "error: $1 exports more than clone:"; echo "$other"; return 1
  fi
  echo "ok: $1 exports clone, and nothing else of its own"
}
if [ "${1:-}" = --binary ]; then
  b=${2:?usage: userns-fork-test.sh --binary <ost-desktop>}
  nm -D --defined-only "$b" | awk '{print $2, $3}' | exports_check "$b"
  exit
fi

src=tools/ci/userns-fork-test.c
wrap=desktop/src/userns_check.c
[ -f "$src" ] && [ -f "$wrap" ] || { echo "error: run from the top of the tree"; exit 2; }
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
cc=${CC:-cc}
w="-O2 -Wall -Wextra -Werror"
# shellcheck disable=SC2086  # flags, one per word
{
  $cc $w -fPIC -shared -DUSERNS_CALLER "$src" -o "$t/libuserns-caller.so"
  $cc $w -pthread "$src" -L"$t" -luserns-caller -Wl,-rpath,"$t" -o "$t/plain"
  $cc $w -pthread "$src" "$wrap" -L"$t" -luserns-caller -Wl,-rpath,"$t" -Wl,--undefined=clone \
    -Wl,--export-dynamic-symbol=clone -o "$t/wrapped"
  $cc $w -DOST_USERNS_CHECK_SWITCH -pthread "$src" "$wrap" -L"$t" -luserns-caller -Wl,-rpath,"$t" \
    -Wl,--undefined=clone -Wl,--export-dynamic-symbol=clone -o "$t/switch"
}

# run <name> <want rc> <command...>: its output, its rc checked.
run() {
  name=$1 want=$2; shift 2
  rc=0; out=$(timeout 120 "$@" 2>"$t/err") || rc=$?
  echo "$name: $out (exit $rc)"
  if [ "$rc" = 77 ]; then echo "not tested: user namespaces are refused here"; exit 77; fi
  [ "$rc" = "$want" ] || { echo "error: $name: exit $rc, wanted $want"; tail -n 5 "$t/err"; exit 1; }
}

run "plain clone, 2000 rounds" 1 "$t/plain" 2000
run "OST's clone, 20000 rounds" 0 "$t/wrapped" 20000
run "OST's clone with the harness switch off, 3 rounds" 0 "$t/switch" 3
grep -q '^userns check: fork, [0-9]* us$' "$t/err" || { echo "error: the harness build didn't say its check"; cat "$t/err"; exit 1; }
# (Set and unset by hand: POSIX leaves `VAR=x function` to the shell.)
export OST_USERNS_CHECK=clone
run "the harness switch to clone, 2000 rounds" 1 "$t/switch" 2000
unset OST_USERNS_CHECK
run "plain clone, user namespaces refused" 0 "$t/plain" 1 --refused
plain_answer=$out
run "OST's clone, user namespaces refused" 0 "$t/wrapped" 1 --refused
[ "$out" = "$plain_answer" ] || { echo "error: a refusal answered differently: '$plain_answer' vs '$out'"; exit 1; }
# The export check itself: Qt's C++ objects pass, anything else of the program's own fails.
printf 'T clone\nu _ZGVZ1fvE1x\nV _ZTV1A\nR _IO_stdin_used\n' | exports_check "a list with Qt's objects" >/dev/null \
  || { echo "error: the export check refused Qt's C++ objects"; exit 1; }
for extra in 'T foo' 'D bar' 'W baz'; do
  if printf 'T clone\n%s\n' "$extra" | exports_check "a list with '$extra'" >/dev/null; then
    echo "error: the export check let '$extra' through"; exit 1
  fi
done
printf 'u _ZGVZ1fvE1x\n' | exports_check "a list without clone" >/dev/null && { echo "error: the export check passed a list without clone"; exit 1; }
# The wrapped build exports what the plain one does, and clone.
nm -D --defined-only "$t/plain" | awk '{print $2, $3}' | sort > "$t/plain.syms"
nm -D --defined-only "$t/wrapped" | awk '{print $2, $3}' | sort > "$t/wrapped.syms"
extra=$(comm -13 "$t/plain.syms" "$t/wrapped.syms")
[ "$extra" = "T clone" ] || { echo "error: the wrapped build's extra exports aren't just clone: $extra"; exit 1; }
echo "ok: the clone child hangs on malloc's lock; through OST's clone it doesn't, and a refusal reads the same"
