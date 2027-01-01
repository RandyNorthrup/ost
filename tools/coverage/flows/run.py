#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Run OST's integration flows (docs/testing/coverage.md, "Integration coverage").

Each flow is a directory with:
  routes.json  the mock services' answers for it (ost-mock-services' format),
               added after common-routes.json's (a flow's route wins);
  seed/        files the profile starts with, if any (state/ost/…, cache/ost/…);
  steps.txt    what to do and check, one step a line ('#' comments):
                 timeout <secs>         the flow's own time limit, from the app's start
                                        through its last step (default 120); a flow over it
                                        fails. Once, before the other steps.
                 log <targets>          more of the app's log for this flow (RUST_LOG
                                        directives added to the run's, such as
                                        teams_cli::api::chat_sync=info). Before the others.
                 like <flow>…           these flows' routes and seed/ too, before its own
                                        (its own win). Before the others.
                 noseed                 nobody is signed in: the app starts at the sign-in
                                        page. Before the others.
                 wait <secs> <regex>    until the app's log has a line matching it, since the
                                        app was last started
                 rc <command>           a harness command (desktop/qml/HarnessTimers.qml:
                                        "js <expression>" logs "RC js <its JSON>")
                 expect <secs> <js expression> == <JSON>
                                        the expression, asked again each second
                                        (rc js), until it is that JSON
                 sleep <secs>
                 push <secs> <file>     a push on Teams' push channel (the mock Trouter,
                                        tools/mock-services/trouter.rs): <file> (in the
                                        flow) is {"path": "messaging", "body": …}; the app
                                        must confirm its delivery (200) within <secs>; or
                                        {"lost": [<tag>…]}: Trouter's report that such
                                        pushes were lost, which the app must acknowledge
                 request <METHOD> <url prefix> [<text the body has>[ ... <text>]…]
                                        checked once the app has quit: the mock
                                        services were sent such a request (one body with
                                        all the texts, in any order).
                 norequest <METHOD> <url prefix>
                                        checked once the app has quit: no such request was
                                        sent
                 requests <METHOD> <url prefix> <==|<=|>=> <N>
                                        checked once the app has quit: how many such
                                        requests were sent (TASK-0849: request counts)
                 after <min> <max> <METHOD> <url prefix> <METHOD> <url prefix>
                                        checked once the app has quit: the last request
                                        like the first pair came <min> to <max> seconds
                                        after the first request like the second pair (a
                                        read that waits for a throttle's end, say)
                 nolog <regex>          checked once the app has quit: no line of the app's
                                        log matches it
                 logs <==|<=|>=> <N> <regex>
                                        checked once the app has quit: how many lines of the
                                        app's log match it (one banner, not two: TASK-1465)
                 phase <name>           the mock services' routes for that phase answer from now
                                        on (routes.json "phase"; something that changed while
                                        the app was closed, say)
                 restart                quit the app through the harness (its profile written)
                                        and start it again on the same profile and mock
                                        services, as a user reopening it
                 once <METHOD> <url prefix> [<url prefix left out>…]
                                        checked once the app has quit: no such request was
                                        sent twice (the same address, query and all)
                 samequery <METHOD> <url prefix> <query name>
                                        checked once the app has quit: such requests were sent
                                        more than once, all with the same value for that name
                 files <secs> <pattern> == <JSON>
                                        the rights of the files matching the shell pattern, in
                                        their names' order (["0600"]; [] for none), asked again
                                        until they are that JSON
               In a step, {work} is the flow's own folder (the app's downloads go to its
               downloads/, XDG_DOWNLOAD_DIR).

The app (an ost-desktop built with test-harness and teams-cli/test-support) runs
offscreen in a throwaway profile, signed in as the unit tests' synthetic account,
against ost-mock-services; every other HTTP proxy is a dead port. At the end it
quits through the harness (so a coverage build writes its profile). A flow fails
on the first wait that times out, on a request that wasn't sent, if the app
doesn't quit, or past its timeout; the run exits 1 if any flow failed. --budget
caps all the flows together (the Coverage workflow's 10 minutes): once it's spent,
the flows still to run fail without starting.

  run.py --app target/debug/ost-desktop --mock target/debug/ost-mock-services \\
         [--work DIR] [--budget SECS] FLOW_DIR...

--app is a command (split as a shell would): the Coverage workflow passes
"cargo llvm-cov run --no-report … --", so the app runs instrumented and its
profile joins the unit tests' (the harness's --rc-commands is added last).
"""

import argparse
import glob
import json
import os
import re
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import urllib.parse

# A flow's time limit when its steps.txt names none.
DEFAULT_TIMEOUT = 120
HERE = os.path.dirname(os.path.abspath(__file__))
STARTED = r"qml: RC state"
# Checked in every flow, as a `nolog` of its own would be: QML's warning for
# a binding that re-ran while it was evaluated. The harness ran a js command
# as a binding until #796, and a side effect in it could run again
# (TASK-0926: the flows guard in run.py itself).
ALWAYS_UNLOGGED = [r"Binding loop detected"]
ANSI = re.compile(r"\x1b\[[0-9;]*m")


class FlowFailed(Exception):
    pass


class Flow:
    def __init__(self, path, app, mock, work):
        self.path = path
        self.name = os.path.basename(os.path.normpath(path))
        self.app, self.mock = app, mock
        self.dir = os.path.join(work, self.name)
        shutil.rmtree(self.dir, ignore_errors=True)
        os.makedirs(self.dir)
        self.state = os.path.join(self.dir, "mock")
        self.log = os.path.join(self.dir, "app.log")
        self.rc = os.path.join(self.dir, "rc.txt")
        self.rc_count = 0
        self.mock_proc = self.app_proc = None
        self.started_at = 0
        self.wanted = []
        self.unwanted = []
        self.counted = []
        self.spaced = []
        self.unlogged = list(ALWAYS_UNLOGGED)
        self.logged = []
        self.same = []
        self.once = []
        self.pushes = 0
        self.steps = self.read_steps()
        first = self.steps[0][1].split() if self.steps else []
        if first[:1] == ["timeout"]:
            self.timeout = float(first[1])
            self.steps = self.steps[1:]
        else:
            self.timeout = DEFAULT_TIMEOUT
        self.log_targets = ""
        self.signed_in = True
        self.folders = [path]  # whose routes and seed/ it takes, its own last
        while self.steps and self.steps[0][1].split()[0] in ("log", "like", "noseed"):
            word, _, rest = self.steps[0][1].partition(" ")
            if word == "log":
                self.log_targets += "," + rest.strip()
            elif word == "like":
                self.folders[-1:-1] = [os.path.join(HERE, name) for name in rest.split()]
            else:
                self.signed_in = False
            self.steps = self.steps[1:]
        if any(line.split()[0] in ("timeout", "log", "like", "noseed") for _, line in self.steps):
            raise FlowFailed("timeout, log, like and noseed go first in steps.txt")
        self.deadline = None

    def read_steps(self):
        steps = []
        for n, raw in enumerate(open(os.path.join(self.path, "steps.txt")), 1):
            line = raw.strip()
            if line and not line.startswith("#"):
                steps.append((n, line.replace("{work}", self.dir)))
        return steps

    def left(self, secs):
        """`secs`, or what's left of the flow's time when that's less; a
        flow past its time fails."""
        left = self.deadline - time.time()
        if left <= 0:
            raise FlowFailed(f"over the flow's timeout ({self.timeout:.0f}s)")
        return min(secs, left)

    def env(self):
        e = dict(os.environ)
        e.update(
            OST_PROFILE="flow",
            OST_NO_KEYRING="1",
            XDG_CONFIG_HOME=os.path.join(self.dir, "config"),
            XDG_DATA_HOME=os.path.join(self.dir, "data"),
            XDG_CACHE_HOME=os.path.join(self.dir, "cache"),
            XDG_STATE_HOME=os.path.join(self.dir, "state"),
            XDG_DOWNLOAD_DIR=os.path.join(self.dir, "downloads"),
        )
        return e

    def start(self):
        routes = json.load(open(os.path.join(HERE, "common-routes.json")))
        for folder in self.folders:
            routes += json.load(open(os.path.join(folder, "routes.json")))
            # (files a flow's routes name stay relative to the flow)
            for f in os.listdir(folder):
                if f.endswith(".json") and f != "routes.json":
                    shutil.copy(os.path.join(folder, f), self.dir)
        merged = os.path.join(self.dir, "routes.json")
        json.dump(routes, open(merged, "w"))
        self.mock_proc = subprocess.Popen(
            [self.mock, "serve", merged, self.state],
            stdout=open(os.path.join(self.dir, "mock.log"), "w"),
            stderr=subprocess.STDOUT,
        )
        for _ in range(100):
            if os.path.exists(os.path.join(self.state, "addr")):
                break
            time.sleep(0.1)
        else:
            raise FlowFailed("the mock services didn't start")
        env = self.env()
        if self.signed_in:
            subprocess.run([self.mock, "seed"], env=env, check=True)
        for folder in self.folders:
            if os.path.isdir(os.path.join(folder, "seed")):
                shutil.copytree(os.path.join(folder, "seed"), self.dir, dirs_exist_ok=True)
        env.update(
            OST_MOCK_SERVICES=open(os.path.join(self.state, "addr")).read().strip(),
            OST_MOCK_SERVICES_CA=os.path.join(self.state, "ca.pem"),
            # Any client the mock route doesn't cover fails rather than
            # reaching the network.
            HTTPS_PROXY="http://127.0.0.1:9",
            HTTP_PROXY="http://127.0.0.1:9",
            https_proxy="http://127.0.0.1:9",
            http_proxy="http://127.0.0.1:9",
            QT_QPA_PLATFORM="offscreen",
            # (QML's disk cache stays on, as the app runs: OST keeps it in
            # its own folder under this flow's new XDG_CACHE_HOME, so nothing
            # compiled elsewhere is read; TASK-1136)
            QML_XHR_ALLOW_FILE_READ="1",
            BROWSER="/bin/true",
            OST_CAMERA_DEVICE="/dev/video99",
            # (a container's root can't use Chromium's sandbox; no page
            # from the network is ever loaded here)
            QTWEBENGINE_DISABLE_SANDBOX="1",
            XDG_RUNTIME_DIR=self.runtime_dir(),
            RUST_LOG=os.environ.get("RUST_LOG", "warn,ost_desktop=info") + self.log_targets,
            NO_COLOR="1",
        )
        os.makedirs(env["XDG_DOWNLOAD_DIR"], exist_ok=True)
        self.app_env = env
        open(self.log, "w").close()
        self.deadline = time.time() + self.timeout
        self.launch()

    def launch(self):
        """Start the app, its harness reading a new, empty rc file (a second
        run must not replay the first's commands); its log goes on."""
        open(self.rc, "w").close()
        self.rc_count = 0
        self.app_proc = subprocess.Popen(
            self.app + [f"--rc-commands={self.rc}"],
            env=self.app_env,
            stdout=open(self.log, "a"),
            stderr=subprocess.STDOUT,
        )

    def quit_app(self):
        """Quit the app through the harness (a coverage build writes its
        profile at a normal exit); None when it quit cleanly, else what went
        wrong."""
        if not self.app_proc or self.app_proc.poll() is not None:
            return (
                None
                if not self.app_proc or self.app_proc.returncode == 0
                else (f"the app exited with status {self.app_proc.returncode}")
            )
        self.send("js Qt.callLater(Qt.quit)")
        try:
            self.app_proc.wait(45)
        except subprocess.TimeoutExpired:
            self.app_proc.send_signal(signal.SIGTERM)
            try:
                self.app_proc.wait(10)
            except subprocess.TimeoutExpired:
                self.app_proc.kill()
            return "the app didn't quit through the harness within 45 s"
        if self.app_proc.returncode != 0:
            return f"the app exited with status {self.app_proc.returncode}"
        return None

    def restart(self):
        problem = self.quit_app()
        if problem:
            raise FlowFailed(problem)
        self.started_at = len(self.lines())
        self.launch()
        self.wait(120, STARTED, self.started_at)

    def runtime_dir(self):
        d = os.path.join(self.dir, "run")
        os.makedirs(d, mode=0o700, exist_ok=True)
        return d

    def lines(self):
        """The app's log so far, its terminal colours taken out."""
        try:
            return ANSI.sub("", open(self.log, errors="replace").read()).splitlines()
        except FileNotFoundError:
            return []

    def wait(self, secs, regex, since=0):
        pat = re.compile(regex)
        end = time.time() + self.left(secs)
        while time.time() < end:
            if any(pat.search(line) for line in self.lines()[since:]):
                return
            if self.app_proc.poll() is not None:
                raise FlowFailed(f"the app exited ({self.app_proc.returncode}) while waiting for /{regex}/")
            time.sleep(0.25)
        self.left(secs)
        raise FlowFailed(f"no line matched /{regex}/ in {secs}s")

    def expect(self, secs, want, expression):
        """`js expression` until its RC js line is `want` (JSON)."""
        end = time.time() + self.left(secs)
        got = None
        while time.time() < end:
            since = len(self.lines())
            self.send(f"js {expression}")
            try:
                self.wait(3, r"qml: RC js", since)
            except FlowFailed:
                continue
            answers = [x.split("RC js ", 1)[1].strip() for x in self.lines()[since:] if "qml: RC js" in x]
            got = answers[-1] if answers else None
            if got == want:
                return
            time.sleep(1)
        self.left(secs)
        raise FlowFailed(f"{expression} was {got}, not {want}, after {secs}s")

    def files(self, secs, want, pattern):
        """The rights of the files matching `pattern`, until they are `want`."""
        end = time.time() + self.left(secs)
        while True:
            got = [f"{os.lstat(p).st_mode & 0o7777:04o}" for p in sorted(glob.glob(pattern)) if os.path.lexists(p)]
            if got == want:
                return
            if time.time() >= end:
                raise FlowFailed(f"files {pattern}: {got}, not {want}, after {secs}s")
            time.sleep(0.25)

    def trouter_log(self):
        """The mock Trouter's records so far: only whole lines (a record the
        mock is still writing is read at the next poll)."""
        try:
            text = open(os.path.join(self.state, "trouter.jsonl")).read()
        except FileNotFoundError:
            return []
        return [json.loads(x) for x in text.split("\n")[:-1] if x.strip()]

    def push(self, secs, file):
        """Hand the mock Trouter `file` to push, and wait until the app
        confirms its delivery."""
        self.pushes += 1
        name = f"{self.pushes:03d}-{os.path.splitext(os.path.basename(file))[0]}"
        body = open(os.path.join(self.path, file)).read()
        tmp = os.path.join(self.state, "push", name + ".tmp")
        with open(tmp, "w") as f:
            f.write(body)
        os.rename(tmp, os.path.join(self.state, "push", name + ".json"))
        end = time.time() + self.left(secs)
        while time.time() < end:
            log = self.trouter_log()
            ids = [x["id"] for x in log if x.get("pushed") == name]
            done = [x for x in log if ids and x.get("confirmed") == ids[0]]
            if done:
                if done[0].get("status") != 200:
                    raise FlowFailed(f"the app answered the push with {done[0].get('status')}")
                return
            if self.app_proc.poll() is not None:
                raise FlowFailed(f"the app exited ({self.app_proc.returncode}) before confirming the push")
            time.sleep(0.25)
        self.left(secs)
        sent = "sent" if any(x.get("pushed") == name for x in self.trouter_log()) else "not sent (no socket)"
        raise FlowFailed(f"{file}: {sent}, no delivery confirmation in {secs}s")

    def send(self, command):
        self.rc_count += 1
        with open(self.rc, "a") as f:
            f.write(f"{self.rc_count} {command}\n")

    def run_steps(self):
        self.wait(120, STARTED)
        for n, line in self.steps:
            word, _, rest = line.partition(" ")
            try:
                if word == "wait":
                    secs, _, regex = rest.partition(" ")
                    self.wait(float(secs), regex, self.started_at)
                elif word == "expect":
                    secs, _, check = rest.partition(" ")
                    expression, sep, want = check.rpartition(" == ")
                    if not sep:
                        raise FlowFailed("expect needs '<expression> == <JSON>'")
                    self.expect(float(secs), want.strip(), expression.strip())
                elif word == "files":
                    secs, _, check = rest.partition(" ")
                    pattern, sep, want = check.rpartition(" == ")
                    if not sep:
                        raise FlowFailed("files needs '<pattern> == <JSON>'")
                    self.files(float(secs), json.loads(want), pattern.strip())
                elif word == "rc":
                    self.send(rest)
                elif word == "sleep":
                    time.sleep(self.left(float(rest)))
                elif word == "push":
                    secs, _, file = rest.partition(" ")
                    self.push(float(secs), file.strip())
                elif word == "request":
                    self.wanted.append(rest.split(" ", 2))
                elif word == "norequest":
                    self.unwanted.append(rest.split(" ", 1))
                elif word == "requests":
                    method, prefix, op, n = rest.split(" ")
                    if op not in ("==", "<=", ">="):
                        raise FlowFailed(f"requests: unknown comparison {op!r}")
                    self.counted.append((method, prefix, op, int(n)))
                elif word == "after":
                    low, high, method, prefix, other, first = rest.split(" ")
                    self.spaced.append((float(low), float(high), (method, prefix), (other, first)))
                elif word == "nolog":
                    self.unlogged.append(rest)
                elif word == "logs":
                    op, n, regex = rest.split(" ", 2)
                    if op not in ("==", "<=", ">="):
                        raise FlowFailed(f"logs: unknown comparison {op!r}")
                    self.logged.append((op, int(n), regex))
                elif word == "phase":
                    open(os.path.join(self.state, f"phase-{rest.strip()}"), "w").close()
                elif word == "restart":
                    self.restart()
                elif word == "once":
                    self.once.append(rest.split(" "))
                elif word == "samequery":
                    self.same.append(rest.split(" ", 2))
                else:
                    raise FlowFailed(f"unknown step {word!r}")
            except FlowFailed as e:
                raise FlowFailed(f"steps.txt:{n}: {line}: {e}") from None

    def finish(self):
        """Quit the app through the harness (a coverage build writes its
        profile at a normal exit) and stop the mock services. None when the
        app quit cleanly (exit status 0), else what went wrong: a crash
        before or during the quit fails the flow too."""
        problem = self.quit_app()
        if self.mock_proc:
            open(os.path.join(self.state, "stop"), "w").close()
            try:
                self.mock_proc.wait(15)
            except subprocess.TimeoutExpired:
                self.mock_proc.kill()
        return problem

    def check_requests(self):
        path = os.path.join(self.state, "requests.json")
        sent = json.load(open(path)) if os.path.exists(path) else []
        for want in self.wanted:
            method, prefix = want[0], want[1]
            body = want[2] if len(want) > 2 else None
            texts = body.split(" ... ") if body else []
            if not any(
                r["method"] == method and r["url"].startswith(prefix) and all(t in r["body"] for t in texts)
                for r in sent
            ):
                raise FlowFailed(
                    f"request: no {method} {prefix}"
                    + (f" with {body!r}" if body else "")
                    + f" among the {len(sent)} sent"
                )
        for method, prefix in self.unwanted:
            hit = next((r for r in sent if r["method"] == method and r["url"].startswith(prefix)), None)
            if hit:
                raise FlowFailed(f"norequest: {method} {hit['url'][:200]} was sent")
        for method, prefix, *but in self.once:
            urls = [
                r["url"]
                for r in sent
                if r["method"] == method and r["url"].startswith(prefix) and not r["url"].startswith(tuple(but))
            ]
            again = sorted({f"{urls.count(u)} {u[:200]}" for u in urls if urls.count(u) > 1})
            if again:
                raise FlowFailed(f"once: {method} sent more than once: {'; '.join(again)}")
        for method, prefix, name in self.same:
            values = [
                urllib.parse.parse_qs(urllib.parse.urlsplit(r["url"]).query).get(name, [""])[0]
                for r in sent
                if r["method"] == method and r["url"].startswith(prefix)
            ]
            if len(values) < 2 or len(set(values)) != 1:
                raise FlowFailed(
                    f"samequery: {method} {prefix} sent {len(values)} times with {name}={sorted(set(values))}"
                )
        for method, prefix, op, n in self.counted:
            got = sum(1 for r in sent if r["method"] == method and r["url"].startswith(prefix))
            if not {"==": got == n, "<=": got <= n, ">=": got >= n}[op]:
                raise FlowFailed(f"requests: {got} {method} {prefix} sent, wanted {op} {n}")
        for low, high, later, first in self.spaced:
            a, b = (
                [r["ms"] for r in sent if r["method"] == method and r["url"].startswith(prefix)]
                for method, prefix in (later, first)
            )
            if not a or not b:
                raise FlowFailed(f"after: {len(a)} {' '.join(later)} and {len(b)} {' '.join(first)} sent")
            secs = (a[-1] - b[0]) / 1000
            if not low <= secs <= high:
                raise FlowFailed(
                    f"after: {' '.join(later)} came {secs:.1f}s after {' '.join(first)}, wanted {low:g} to {high:g}"
                )
        for regex in self.unlogged:
            pat = re.compile(regex)
            hit = next((line for line in self.lines() if pat.search(line)), None)
            if hit:
                raise FlowFailed(f"nolog /{regex}/: {hit[:200]}")
        for op, n, regex in self.logged:
            pat = re.compile(regex)
            got = sum(1 for line in self.lines() if pat.search(line))
            if not {"==": got == n, "<=": got <= n, ">=": got >= n}[op]:
                raise FlowFailed(f"logs /{regex}/: {got} lines, wanted {op} {n}")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--app", required=True)
    ap.add_argument("--mock", required=True)
    ap.add_argument("--work", default=None)
    ap.add_argument("--budget", type=float, default=None, help="all the flows' time, in seconds")
    ap.add_argument("flows", nargs="+")
    a = ap.parse_args(argv)
    began = time.time()
    # (absolute: the harness reads --rc-commands as a file:// path)
    work = os.path.abspath(a.work or tempfile.mkdtemp(prefix="ost-flows-"))
    failed = []
    first = None  # (flow, its first failed check), for the last line
    for path in a.flows:
        app = shlex.split(a.app)
        if len(app) == 1:
            app = [os.path.abspath(app[0])]
        started = time.time()
        error = None
        if a.budget is not None and started - began >= a.budget:
            failed.append(os.path.basename(os.path.normpath(path)))
            print(f"FAIL {failed[-1]}: not run, the flows' budget ({a.budget:.0f}s) is spent")
            first = first or (failed[-1], "not run, the flows' budget is spent")
            continue
        try:
            flow = Flow(path, app, os.path.abspath(a.mock), work)
        except FlowFailed as e:
            failed.append(os.path.basename(os.path.normpath(path)))
            print(f"FAIL {failed[-1]}: {e}")
            first = first or (failed[-1], str(e))
            continue
        if a.budget is not None:
            flow.timeout = min(flow.timeout, a.budget - (started - began))
        try:
            flow.start()
            flow.run_steps()
        except FlowFailed as e:
            error = str(e)
        finally:
            ended = flow.finish()
        if error is None and ended:
            error = ended
        if error is None:
            try:
                flow.check_requests()
            except FlowFailed as e:
                error = str(e)
        took = time.time() - started
        if error:
            failed.append(flow.name)
            first = first or (flow.name, error)
            print(f"FAIL {flow.name} ({took:.0f}s): {error}")
            print(f"  its log: {flow.log}; the app's last lines:")
            for line in flow.lines()[-25:]:
                print("   ", line[:200])
        else:
            print(f"ok   {flow.name} ({took:.0f}s)")
    summary = f"{len(a.flows) - len(failed)} of {len(a.flows)} flows passed in {time.time() - began:.0f}s"
    print(summary + (f"; failed: {', '.join(failed)}" if failed else ""))
    # (The last line names the first flow that failed and its first failed
    # check, so a CI step's summary shows what broke: TASK-0926.)
    if first:
        print(f"first failure: {first[0]}: {first[1][:300]}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
