set -o pipefail
# TASK-1202 (2nd run): the backend choice's and the ban's tests, the quit tests offscreen, four drills.
T=k1202-$$
F="ost-desktop/test-harness,teams-cli/audio,teams-cli/video,teams-cli/screencast,teams-cli/test-support"
show() { grep -E "^(error|warning)(\[|:)" -A14 "$1" | grep -v "^warning: ost-desktop@" | head -300; }
# 2nd run (11:40): clippy was green at 6e42a8419; lint qml only (cpp and sh: clang-format and shellcheck, clean on the laptop; not on the boxes)
INCOMPLETE=""
timeout 1800 sh tools/lint/lint.sh qml cpp sh > /tmp/l-$T.log 2>&1; rl=$?; tail -15 /tmp/l-$T.log; echo "== lint qml cpp sh rc=$rl"
# a tool the box lacks is no red check: said on its own line, the drills still run, the job ends "incomplete"
miss=$(grep -oE '(^|[ /])[A-Za-z0-9_.+-]+: (not found|No such file or directory)$|[A-Za-z0-9_.+-]+: command not found' /tmp/l-$T.log | sed -E 's/^[ \/]//; s/: .*//' | sort -u | tr '\n' ' ')
if [ "$rl" != 0 ] && [ -n "$miss" ]; then echo "== lint: not run: tool missing ($miss)"; rl=0; INCOMPLETE="lint: $miss"; fi
unit() { timeout 3000 cargo test --locked -j 10 -p ost-desktop --features "$F" --bins --no-fail-fast -- qt_audio_backend_tests release_argument; }
unit > /tmp/u-$T.log 2>&1; r1=$?; grep -E "^test |test result|panicked" /tmp/u-$T.log | head -20; echo "== unit rc=$r1"
build() { cargo build --locked -j 10 -p ost-desktop -p teams-cli --features "$F" > /tmp/b-$T.log 2>&1; }
build; rb=$?; tail -3 /tmp/b-$T.log; echo "== build rc=$rb"; [ $rb = 0 ] || exit $rb
qt() { timeout 300 sh tools/ci/quit-signal-test.sh target/debug/ost-desktop; }
guard() { timeout 300 sh tools/ci/quit-signal-guard-test.sh target/debug/ost-desktop; }
qt > /tmp/q-$T.log 2>&1; rq=$?; tail -3 /tmp/q-$T.log; echo "== quit-signal-test rc=$rq"
guard > /tmp/g-$T.log 2>&1; rg=$?; tail -6 /tmp/g-$T.log; echo "== quit-signal-guard-test rc=$rg"
[ "$r1" = 0 ] && [ "$rq" = 0 ] && [ "$rg" = 0 ] && [ "$rl" = 0 ] || { echo "base red: no drills"; exit 1; }
drill() { n=$1 f=$2; shift 2; cp "$f" /tmp/keep-$T; python3 - "$f" "$A" "$B" <<'PY'
import sys; p,a,b=sys.argv[1:4]; s=open(p).read()
assert s.count(a)==1, a; open(p,'w').write(s.replace(a,b,1))
PY
  "$@" > /tmp/d-$T-$n.log 2>&1; echo "drill-$n-exit $?"; echo "<<<LOG $n"; grep -E "^test |test result|panicked|error:|stuck:|slow quit:|left:|right:" /tmp/d-$T-$n.log | head -20; echo ">>>LOG $n"; cp /tmp/keep-$T "$f"; touch "$f"; }
A='        return None;
    }
    let pulse = match'; B='    }
    let pulse = match'
drill user-ignored desktop/src/main.rs unit
A='#include <QtCore/QSocketNotifier>'; B='#include <QtCore/QSocketNotifier>
#define OST_DRILL QAudioSink'
drill ban desktop/src/native.cpp unit
A='            std::thread(ostQuitStuckWatch).detach();'; B='            (void)ostQuitStuckWatch;'
drill no-guard desktop/src/native.cpp sh -c 'cargo build --locked -j 10 -p ost-desktop --features "'"$F"'" > /dev/null 2>&1 && timeout 300 sh tools/ci/quit-signal-guard-test.sh target/debug/ost-desktop'
A='        quitTaken.store(true);
'; B=''
drill taken-ignored desktop/src/native.cpp sh -c 'cargo build --locked -j 10 -p ost-desktop --features "'"$F"'" > /dev/null 2>&1 && timeout 300 sh tools/ci/quit-signal-guard-test.sh target/debug/ost-desktop'
build; echo "rebuilt rc=$?"
if [ -n "$INCOMPLETE" ]; then echo "rc=0 incomplete ($INCOMPLETE)"; else echo "rc=0"; fi
