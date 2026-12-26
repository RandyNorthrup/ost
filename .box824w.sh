set -o pipefail
# #824: Codex's thread on keep_timeline (a dropped chat's extras): clippy desktop, the desktop's tests, one drill.
T=k824w-$$
F="ost-desktop/test-harness,teams-cli/audio,teams-cli/video,teams-cli/screencast,teams-cli/test-support"
show() { grep -E "^(error|warning)(\[|:)" -A14 "$1" | grep -v "^warning: ost-desktop@" | head -300; }
cargo clippy --locked -p ost-desktop --all-targets --features test-harness -j 10 -- -D warnings > /tmp/c2-$T.log 2>&1; r=$?; show /tmp/c2-$T.log; echo "== clippy desktop rc=$r"; [ $r = 0 ] || exit $r
cargo test --locked -p ost-desktop --features "$F" --bins -j 10 --no-fail-fast > /tmp/t2-$T.log 2>&1; r2=$?; grep -E "^test .* FAILED|panicked|^test result|^failures:|^error" -A3 /tmp/t2-$T.log | head -80; echo "== desktop tests rc=$r2"
grep -E "^test .*a_chat_dropped_from_the_kept_timelines_opens_in_full" /tmp/t2-$T.log
[ "$r2" = 0 ] || { echo "base red: no drill"; exit 1; }
N=a_chat_dropped_from_the_kept_timelines_opens_in_full
run_desk() { timeout 3000 cargo test --locked -j 10 -p ost-desktop --features "$F" --bins --no-fail-fast -- "$@"; }
drill() { n=$1 f=$2; shift 2; cp "$f" /tmp/keep-$T; python3 - "$f" "$A" "$B" <<'PY'
import sys; p,a,b=sys.argv[1:4]; s=open(p).read()
assert s.count(a)==1, a; open(p,'w').write(s.replace(a,b,1))
PY
  "$@" > /tmp/d-$T-$n.log 2>&1; echo "drill-$n-exit $?"; echo "<<<LOG $n"; cat /tmp/d-$T-$n.log; echo ">>>LOG $n"; cp /tmp/keep-$T "$f"; touch "$f"; }
A='    let mut x = open_extras().lock().unwrap();
    for k in &dropped {
        x.remove(k);
    }'; B='    let _ = open_extras;'
drill extras-kept desktop/src/backend.rs run_desk $N
echo "rc=0"
