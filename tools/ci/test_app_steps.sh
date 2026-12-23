#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Tests for tools/ci/app-steps.sh: ci.yml's own Build and test steps all
# pass its lint; steps it can't run fail it; and on a stand-in tree it
# runs each step with CI's env, carries GITHUB_ENV and GITHUB_PATH to the
# next steps, goes on after a failure or a timeout and lists them at the
# end, and picks steps with --only and --from. Where PyYAML is installed,
# its reading of ci.yml's steps is checked against PyYAML's.
set -u
here=$(cd "$(dirname "$0")" && pwd)
top=$(cd "$here/../.." && pwd)
app=$here/app-steps.sh
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
fails=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fails=$((fails + 1)); }

# ci.yml itself.
if (cd "$top" && sh "$app" --lint > "$t/lint.out"); then ok "ci.yml's Build and test steps can all run on a box"; else bad "ci.yml: $(cat "$t/lint.out")"; fi

# Steps it can't run.
ci=$top/.github/workflows/ci.yml
python3 - "$ci" "$t" <<'PY'
import sys
src, out = open(sys.argv[1]).read(), sys.argv[2]
at = "      - name: Engine, desktop and video effects tests\n"
assert at in src
for name, step in {
    "uses": "      - name: An action\n        uses: some/action@v1\n",
    "expr": "      - name: An expression\n        run: echo ${{ github.sha }}\n",
    "if": "      - name: A condition\n        if: github.event_name == 'push'\n        run: echo hi\n",
    "folded": "      - name: Folded\n        run: >\n          echo a\n          echo b\n",
    "shell": "      - name: Python\n        shell: python\n        run: print(1)\n",
}.items():
    open(f"{out}/ci-{name}.yml", "w").write(src.replace(at, step + at, 1))
open(f"{out}/ci-noend.yml", "w").write(src.replace("- name: Compiler cache statistics\n", "- name: Cache numbers\n"))
PY
for k in uses expr if folded shell noend; do
  if sh "$app" --ci-yml "$t/ci-$k.yml" --lint > "$t/out" 2>&1; then bad "lint passed a step with $k"; else ok "lint refuses $k: $(head -n 1 "$t/out" | cut -c1-100)"; fi
done

# A stand-in tree.
mkdir -p "$t/tree/.github/workflows"
: > "$t/tree/Cargo.toml"
cat > "$t/tree/.github/workflows/ci.yml" <<'YML'
env:
  WF: "wf-1"
jobs:
  build-test:
    name: Build and test
    env:
      TEST_FEATURES: a,b
      SAVE: ${{ github.ref == 'refs/heads/main' }}
    steps:
      - uses: actions/checkout@v1
      - name: Build ost-desktop and teams-cli
        run: |
          echo "features=$TEST_FEATURES wf=$WF save=$(env | grep -c '^SAVE=') gha=${GITHUB_ACTIONS:-unset} temp=${RUNNER_TEMP:+set}"
          echo FROM1=yes >> "$GITHUB_ENV"
          mkdir -p "$RUNNER_TEMP/bin" && echo "$RUNNER_TEMP/bin" >> "$GITHUB_PATH"
      # a comment between steps
      - name: Fails
        run: |
          echo "from1=$FROM1 path=${PATH%%:*}"
          false
          echo not reached
      - name: Sleeps
        timeout-minutes: 0.03
        run: sleep 30
      - if: ${{ failure() }}
        uses: actions/upload-artifact@v1
      - name: Compiler cache statistics
        if: ${{ !cancelled() }}
        env:
          STEPV: s1
        run: echo "last $STEPV"
  other:
    runs-on: x
YML
(cd "$t/tree" && GITHUB_ACTIONS=true sh "$app" > "$t/run.out" 2>&1); rc=$?
check() { if grep -q -- "$2" "$t/run.out"; then ok "$1"; else bad "$1 (no '$2' in the output)"; fi; }
if [ $rc = 1 ]; then ok "exit 1 after failed steps"; else bad "exit $rc after failed steps, not 1"; fi
check "the workflow's and job's env, no expression, no GITHUB_ACTIONS" "features=a,b wf=wf-1 save=0 gha=unset temp=set"
check "GITHUB_ENV and GITHUB_PATH reach the next step" "from1=yes path=.*/bin$"
check "bash -e stops a step at its first failure" "RC=1 \[2\] Fails"
if grep -q "not reached" "$t/run.out"; then bad "the failed step went on"; else ok "the failed step went no further"; fi
check "timeout-minutes" "RC=timeout (0.03 min) \[3\] Sleeps"
check "a step after failures still runs, with its own env" "last s1"
check "failures listed at the end" "FAILED \[2\] Fails"
check "a timeout listed at the end" "FAILED \[3\] Sleeps"
(cd "$t/tree" && sh "$app" --only 'statistics,1' --list) | grep -v "not chosen" > "$t/list.out"
if [ "$(grep -c '^ *[0-9]' "$t/list.out")" = 2 ] && grep -q "Compiler cache statistics" "$t/list.out"; then ok "--only by name and number"; else bad "--only: $(cat "$t/list.out")"; fi
(cd "$t/tree" && sh "$app" --from fails --list) | grep -v "not chosen" > "$t/list.out"
if [ "$(grep -c '^ *[0-9]' "$t/list.out")" = 3 ]; then ok "--from"; else bad "--from: $(cat "$t/list.out")"; fi
if (cd "$t/tree" && sh "$app" --only nothing-like-this > /dev/null 2>&1); then bad "--only with no match ran"; else ok "--only with no match is refused"; fi
# --setup (agent-build.yml's app-steps kind): from "Install build dependencies", which with the
# build always runs; the actions in between aren't run.
(cd "$top" && sh "$app" --setup --only flows --list) | grep -v "not chosen" > "$t/list.out"
if grep -q "^ *1 Install build dependencies$" "$t/list.out" && grep -q "Build ost-desktop and teams-cli$" "$t/list.out" &&
  grep -q "Harness flows" "$t/list.out" && ! grep -q "Engine, desktop" "$t/list.out" && grep -q "not run here: Swatinem/rust-cache" "$t/list.out"; then
  ok "--setup with --only: the set-up, the build and the step"
else
  bad "--setup: $(cat "$t/list.out")"
fi

# The reading of ci.yml against PyYAML's, where it's installed.
if python3 -c 'import yaml' 2> /dev/null; then
  if python3 - "$app" "$ci" <<'PY'
import sys, yaml
src = open(sys.argv[1]).read().split("<<'PY'\n", 1)[1].rsplit("\nPY\n", 1)[0]
ns = {"__name__": "app_steps"}
exec(compile(src.replace("sys.exit(main(sys.argv[1:]))", ""), "app-steps", "exec"), ns)
wf, job_env, steps = ns["parse"](sys.argv[2])
y = yaml.safe_load(open(sys.argv[2]))
job = y["jobs"]["build-test"]
assert {k: str(v) for k, v in y["env"].items()} == wf, "workflow env"
assert {k: str(v) for k, v in job["env"].items()} == job_env, "job env"
assert len(steps) == len(job["steps"]), "step count"
for a, b in zip(steps, job["steps"]):
    for k in ("name", "run", "if", "id", "uses", "timeout-minutes"):
        want = None if b.get(k) is None else str(b[k])
        if k == "run" and want is not None and not want.endswith("\n"):
            want += "\n"
        assert a.get(k) == want, f"{b.get('name')}: {k}"
PY
  then ok "ci.yml read as PyYAML reads it"; else bad "ci.yml read differently from PyYAML"; fi
else
  echo "skip: no PyYAML here to compare with"
fi

if [ $fails = 0 ]; then echo "app-steps tests: all pass"; else echo "app-steps tests: $fails failed"; exit 1; fi
