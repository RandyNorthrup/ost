#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Runs ci.yml's "Build and test" app steps on a box, as CI runs them (2026-12-23: #899 failed on
# GitHub at a step no box run had included). The steps come out of ci.yml itself, from "Build
# ost-desktop and teams-cli" to "Compiler cache statistics", so this can't drift from CI.
#
#   sh tools/ci/app-steps.sh [--only <steps>] [--from <step>] [--setup] [--list] [--lint] [--ci-yml <file>]
#
# Run it from the top of the tree, with the job's build dependencies installed (the box images
# have them). <step> is a number from --list or a part of a step's name; --only takes several,
# comma-separated. Each step prints "=== START [n] <name>" and "=== RC=<rc> [n] <name> (<s> s)";
# a failed step doesn't stop the run, and the end lists every failure (exit 1 if any).
#
# Like CI: the workflow's and the job's env (TEST_FEATURES and the rest; a value that is a GitHub
# expression is left out), a fresh RUNNER_TEMP with GITHUB_STEP_SUMMARY, GITHUB_OUTPUT, GITHUB_ENV
# and GITHUB_PATH in it (what a step writes to GITHUB_ENV or GITHUB_PATH reaches the later steps),
# each step's timeout-minutes, and its shell: bash -e when ci.yml names none, as GitHub does.
# GITHUB_ACTIONS stays unset: the tree's scripts take it to mean a GitHub runner (apt mirrors).
# Steps that use an action (the failed flows' log upload) aren't run.
#
# --setup starts earlier, at "Install build dependencies" (apt as root, and the compiler cache in
# /ccache and /etc/ccache.conf): only for a fresh CI container (agent-build.yml's app-steps kind),
# never on a box, where the build dependencies are installed already. The checkout and the cache
# actions in between aren't run. With --setup, those steps and the build run whatever --only and
# --from say.
#
# --lint checks only that every step in that range is one this can run (a run: step without GitHub
# expressions; an upload-artifact action; if: only !cancelled() or always()) and that both ends of
# the range are there. CI's Lint job runs it.
exec python3 -I - "$@" <<'PY'
import os, re, sys, signal, subprocess, tempfile, time

SETUP_FIRST = "Install build dependencies"
FIRST = "Build ost-desktop and teams-cli"
LAST = "Compiler cache statistics"
STEP_KEYS = {"name", "run", "id", "if", "timeout-minutes", "env", "shell", "working-directory", "continue-on-error"}
RUN_IFS = {"${{ !cancelled() }}", "!cancelled()", "${{ always() }}", "always()"}
SKIP_USES = ("actions/upload-artifact@",)
SETUP_SKIP_USES = ("actions/checkout@", "Swatinem/rust-cache@", "actions/cache/restore@")


def die(msg, code=2):
    print(f"app-steps: {msg}", file=sys.stderr)
    sys.exit(code)


def indent(line):
    return len(line) - len(line.lstrip(" "))


def scalar(v):
    v = v.strip()
    if len(v) >= 2 and v[0] == v[-1] and v[0] in "'\"":
        return v[1:-1]
    return re.sub(r"\s+#.*$", "", v)


def block(lines, i, ind):
    """Lines after i more indented than ind (blank lines included) -> (dedented text, next i)."""
    out = []
    i += 1
    while i < len(lines) and (not lines[i].strip() or indent(lines[i]) > ind):
        out.append(lines[i])
        i += 1
    while out and not out[-1].strip():
        out.pop()
    body = [l for l in out if l.strip()]
    cut = min((indent(l) for l in body), default=0)
    return "\n".join(l[cut:] for l in out) + "\n", i


def env_map(lines, i, ind):
    """A mapping of scalars under lines[i] ("env:"), its keys at the next indent."""
    env = {}
    j = i + 1
    while j < len(lines) and (not lines[j].strip() or lines[j].lstrip().startswith("#") or indent(lines[j]) > ind):
        m = re.match(r"^\s+([A-Za-z_][A-Za-z0-9_]*):\s*(.*)$", lines[j])
        if m and lines[j].strip() and not lines[j].lstrip().startswith("#"):
            env[m.group(1)] = scalar(m.group(2))
        j += 1
    return env


def parse(path):
    try:
        lines = open(path, encoding="utf-8").read().split("\n")
    except OSError as e:
        die(f"can't read {path}: {e}")
    wf_env = {}
    for i, l in enumerate(lines):
        if l.rstrip() == "env:":
            wf_env = env_map(lines, i, 0)
            break
    start = next((i for i, l in enumerate(lines) if l.rstrip() == "  build-test:"), None)
    if start is None:
        die(f"{path} has no build-test job")
    end = next((i for i in range(start + 1, len(lines)) if re.match(r"^  [^ #]", lines[i])), len(lines))
    job = lines[start:end]
    job_env, steps, k = {}, [], None
    for i, l in enumerate(job):
        if l.rstrip() == "    env:":
            job_env = env_map(job, i, 4)
        if l.rstrip() == "    steps:":
            k = i + 1
    if k is None:
        die("the build-test job has no steps")
    i = k
    while i < len(job):
        l = job[i]
        if not l.strip() or l.lstrip().startswith("#"):
            i += 1
            continue
        if not l.startswith("      - "):
            i += 1
            continue
        step, keys = {"line": start + i + 1}, []
        job[i] = "        " + l[8:]  # the item's first key, at its keys' indent
        while i < len(job):
            l = job[i]
            if l.startswith("      - ") or (l.strip() and not l.lstrip().startswith("#") and indent(l) < 8):
                break
            m = re.match(r"^        ([A-Za-z-]+):\s*(.*)$", l)
            if not m:
                i += 1
                continue
            key, val = m.group(1), m.group(2).strip()
            keys.append(key)
            if key == "run" and val in ("|", "|-", "|+", ">", ">-"):
                step["folded"] = val.startswith(">")
                step["run"], i = block(job, i, 8)
                continue
            if key == "env" and not val:
                step["env"] = env_map(job, i, 8)
                _, i = block(job, i, 8)
                continue
            if not val:  # with: and other nested maps
                _, i = block(job, i, 8)
                continue
            step[key] = scalar(val) if key != "run" else val + "\n"
            i += 1
        step["keys"] = keys
        steps.append(step)
    return wf_env, job_env, steps


def select_range(steps, setup=False):
    names = [s.get("name") for s in steps]
    first = SETUP_FIRST if setup else FIRST
    if first not in names or FIRST not in names or LAST not in names:
        return None
    a, f, b = names.index(first), names.index(FIRST), names.index(LAST)
    if not a <= f <= b:
        return None
    for s in steps[a:f]:
        s["setup"] = True
    return steps[a:b + 1]


def label(s):
    if s.get("name"):
        return s["name"]
    first = next((l.strip() for l in s.get("run", "").split("\n") if l.strip()), "")
    return f"({s.get('id') or 'unnamed'}) {first}"


def problems(wf_env, job_env, rng, setup=False):
    out = []
    if rng is None:
        first = SETUP_FIRST + '" then "' + FIRST if setup else FIRST
        return [f'the build-test job has no step "{first}" followed by "{LAST}"']
    expr_env = {k for k, v in {**wf_env, **job_env}.items() if "${{" in v}
    for s in rng:
        what = f'line {s["line"]} ({s.get("name") or s.get("uses") or "a step"})'
        if "uses" in s:
            if not s["uses"].startswith(SKIP_USES + (SETUP_SKIP_USES if s.get("setup") else ())):
                out.append(f"{what}: uses an action ({s['uses']}), which this can't run")
            continue
        if "run" not in s:
            out.append(f"{what}: neither run: nor uses:")
            continue
        for key in s["keys"]:
            if key not in STEP_KEYS:
                out.append(f"{what}: a key this doesn't know: {key}")
        if s.get("folded"):
            out.append(f"{what}: a folded (>) run: block")
        if "${{" in s["run"]:
            out.append(f"{what}: a GitHub expression in run:")
        if "if" in s and s["if"] not in RUN_IFS:
            out.append(f"{what}: if: {s['if']} (only !cancelled() or always() run here)")
        if s.get("shell", "bash") not in ("bash", "sh"):
            out.append(f"{what}: shell: {s['shell']}")
        for k, v in s.get("env", {}).items():
            if "${{" in v:
                out.append(f"{what}: env {k} is a GitHub expression")
        for k in expr_env:
            if re.search(r"\$\{?" + re.escape(k) + r"\b", s["run"]):
                out.append(f"{what}: uses ${k}, which ci.yml sets from a GitHub expression")
    return out


def main(argv):
    only = frm = None
    setup = False
    ci = ".github/workflows/ci.yml"
    mode = "run"
    it = iter(argv)
    for a in it:
        if a == "--only":
            only = next(it, None) or die("--only needs <steps>")
        elif a == "--from":
            frm = next(it, None) or die("--from needs <step>")
        elif a == "--ci-yml":
            ci = next(it, None) or die("--ci-yml needs a file")
        elif a in ("--list", "--lint"):
            mode = a[2:]
        elif a == "--setup":
            setup = True
        elif a in ("-h", "--help"):
            print("usage: app-steps.sh [--only <steps>] [--from <step>] [--list] [--lint] [--ci-yml <file>]")
            return 0
        else:
            die(f"unknown argument {a}")
    wf_env, job_env, steps = parse(ci)
    rng = select_range(steps, setup or mode == "lint")
    bad = problems(wf_env, job_env, rng, setup or mode == "lint")
    if mode == "lint":
        # The lint covers --setup's steps too: agent-build.yml's app-steps kind runs them.
        for p in bad:
            print(f"app-steps: {ci}: {p}")
        print(f"app-steps: {len(rng or [])} steps, {len(bad)} problem(s)")
        return 1 if bad else 0
    if bad:
        for p in bad:
            print(f"app-steps: {ci}: {p}", file=sys.stderr)
        die("ci.yml has steps this can't run (above)")
    runnable = [s for s in rng if "run" in s]
    for s in runnable:
        s["label"] = label(s)
    numbered = list(enumerate(runnable, 1))

    def pick(spec):
        hits = []
        for part in spec.split(","):
            part = part.strip()
            if not part:
                continue
            got = [n for n, s in numbered if (part.isdigit() and int(part) == n) or (not part.isdigit() and part.lower() in s["label"].lower())]
            if not got:
                die(f'no step matches "{part}" (see --list)')
            hits += got
        return hits

    chosen = [n for n, _ in numbered]
    if frm:
        f = pick(frm)
        chosen = [n for n in chosen if n >= min(f)]
    if only:
        o = set(pick(only))
        chosen = [n for n in chosen if n in o]
    if setup:
        chosen = sorted(set(chosen) | {n for n, s in numbered if s.get("setup") or s.get("name") == FIRST})
    if mode == "list":
        for n, s in numbered:
            t = f" (timeout {s['timeout-minutes']} min)" if "timeout-minutes" in s else ""
            print(f"{n:2} {s['label']}{t}{'' if n in chosen else '  [not chosen]'}")
        skipped = [s for s in rng if "run" not in s]
        for s in skipped:
            print(f" - not run here: {s.get('uses')}")
        return 0
    if not os.path.isfile("Cargo.toml"):
        die("run it from the top of the tree (no Cargo.toml here)")
    temp = tempfile.mkdtemp(prefix="app-steps-")
    files = {k: os.path.join(temp, f) for k, f in (("GITHUB_STEP_SUMMARY", "step_summary.md"), ("GITHUB_OUTPUT", "output"), ("GITHUB_ENV", "env"), ("GITHUB_PATH", "path"))}
    for f in files.values():
        open(f, "w").close()
    env = dict(os.environ)
    env.pop("GITHUB_ACTIONS", None)
    for k, v in {**wf_env, **job_env}.items():
        if "${{" not in v:
            env[k] = v
    env.update(RUNNER_TEMP=temp, GITHUB_WORKSPACE=os.getcwd(), **files)
    print(f"app-steps: {len(chosen)} of {len(numbered)} steps from {ci}; RUNNER_TEMP={temp}", flush=True)
    failed = []
    for n, s in numbered:
        if n not in chosen:
            continue
        step_env = dict(env)
        step_env.update(s.get("env", {}))
        script = os.path.join(temp, f"step-{n}.sh")
        with open(script, "w") as fh:
            fh.write(s["run"])
        cmd = ["sh", "-e", script] if s.get("shell") == "sh" else (
            ["bash", "--noprofile", "--norc", "-eo", "pipefail", script] if s.get("shell") == "bash" else ["bash", "-e", script])
        limit = float(s["timeout-minutes"]) * 60 if "timeout-minutes" in s else None
        print(f"=== START [{n}] {s['label']}", flush=True)
        t0 = time.time()
        p = subprocess.Popen(cmd, env=step_env, stdin=subprocess.DEVNULL, cwd=s.get("working-directory") or None, start_new_session=True)
        try:
            rc = p.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGTERM)
            try:
                p.wait(timeout=15)
            except subprocess.TimeoutExpired:
                os.killpg(p.pid, signal.SIGKILL)
                p.wait()
            rc = f"timeout ({s['timeout-minutes']} min)"
        except KeyboardInterrupt:
            os.killpg(p.pid, signal.SIGTERM)
            p.wait()
            print(f"=== INTERRUPTED [{n}] {s['label']}", flush=True)
            return 130
        print(f"=== RC={rc} [{n}] {s['label']} ({time.time() - t0:.0f} s)", flush=True)
        if rc != 0 and s.get("continue-on-error") != "true":
            failed.append((n, s["label"], rc))
        # What the step left in GITHUB_ENV and GITHUB_PATH reaches the steps after it, as on GitHub.
        lines = open(files["GITHUB_ENV"]).read().split("\n")
        j = 0
        while j < len(lines):
            m = re.match(r"^([A-Za-z_][A-Za-z0-9_]*)<<(.+)$", lines[j])
            if m:
                k, mark, val, j = m.group(1), m.group(2), [], j + 1
                while j < len(lines) and lines[j] != mark:
                    val.append(lines[j])
                    j += 1
                env[k] = "\n".join(val)
            elif "=" in lines[j]:
                k, v = lines[j].split("=", 1)
                env[k] = v
            j += 1
        for d in reversed([x for x in open(files["GITHUB_PATH"]).read().split("\n") if x.strip()]):
            env["PATH"] = d + os.pathsep + env["PATH"]
        open(files["GITHUB_PATH"], "w").close()
    print(f"app-steps: {len(chosen)} run, {len(failed)} failed; RUNNER_TEMP={temp}")
    for n, name, rc in failed:
        print(f"app-steps: FAILED [{n}] {name} (rc {rc})")
    return 1 if failed else 0


sys.exit(main(sys.argv[1:]))
PY
