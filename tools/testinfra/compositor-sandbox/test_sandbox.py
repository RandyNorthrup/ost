#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""sandbox.sh's private bus: what it starts never sees the caller's session, and stop leaves
neither a process nor a mount behind.

A stand-in named weston takes the compositor's place, so this needs only bash, dbus-daemon,
dbus-send and dbus-update-activation-environment. Everything lies in a temporary folder: the
"caller's session" is made up, and the machine's own services are never called. The mount tests
need an unprivileged user namespace and are skipped where there is none."""

import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SANDBOX = os.environ.get("SANDBOX_SH", os.path.join(HERE, "sandbox.sh"))
PROBE = "io.github.ost.testinfra.Probe"

WESTON = """#!/usr/bin/env python3
import os, signal, socket, sys
name = next(a.split("=", 1)[1] for a in sys.argv if a.startswith("--socket="))
s = socket.socket(socket.AF_UNIX)
s.bind(os.path.join(os.environ["XDG_RUNTIME_DIR"], name))
s.listen()
signal.pause()
"""

# A service as a careless one behaves: it writes its environment down, leaves the bus's session and
# doesn't end when it is asked to.
SERVICE = """#!/usr/bin/env python3
import json, os, signal, sys, time
signal.signal(signal.SIGTERM, signal.SIG_IGN)
signal.signal(signal.SIGHUP, signal.SIG_IGN)
if os.fork():
    time.sleep(0.2)
    os._exit(0)
os.setsid()
out = sys.argv[1]
with open(out + ".part", "w") as f:
    json.dump({"pid": os.getpid(), "env": dict(os.environ)}, f)
os.rename(out + ".part", out)
while True:
    time.sleep(1)
"""

NAMESPACE = ["unshare", "--user", "--map-root-user", "--mount"]


def can_mount():
    try:
        return subprocess.run([*NAMESPACE, "true"], capture_output=True, timeout=20).returncode == 0
    except OSError:
        return False


def alive(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            return f.read().rsplit(")", 1)[1].split()[0] != "Z"
    except OSError:
        return False


@unittest.skipUnless(shutil.which("dbus-daemon") and shutil.which("dbus-send"), "needs dbus-daemon and dbus-send")
class Sandbox(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="sbt.")
        self.addCleanup(shutil.rmtree, self.dir, ignore_errors=True)
        for name in ("bin", "caller", "state", "home", "none", "data/dbus-1/services"):
            os.makedirs(self.path(name), mode=0o700)
        self.script("bin/weston", WESTON)
        self.script("service.py", SERVICE)
        with open(self.path(f"data/dbus-1/services/{PROBE}.service"), "w") as f:
            f.write(f"[D-BUS Service]\nName={PROBE}\nExec={self.path('service.py')} {self.path('seen.json')}\n")
        # the caller's session, made up: nothing here is this machine's real one
        self.caller = {
            "XDG_RUNTIME_DIR": self.path("caller"),
            "WAYLAND_DISPLAY": "caller-wayland",
            "DISPLAY": ":4242",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.path('caller')}/bus",
            "WAYLAND_SOCKET": "77",
            "AT_SPI_BUS_ADDRESS": f"unix:path={self.path('caller')}/at-spi",
        }
        self.env = {
            **self.caller,
            "PATH": self.path("bin") + ":" + os.environ["PATH"],
            "HOME": self.path("home"),
            "XDG_STATE_HOME": self.path("state"),
            "XDG_DATA_HOME": self.path("data"),
            "XDG_DATA_DIRS": self.path("none"),
        }
        self.state = self.path("state/ost-sandbox/t")
        self.addCleanup(self.end_all)

    def path(self, name):
        return os.path.join(self.dir, name)

    def script(self, name, text):
        with open(self.path(name), "w") as f:
            f.write(text)
        os.chmod(self.path(name), 0o755)

    def pids(self):
        """Every process that names this test's folder in its command line or environment."""
        found = []
        for p in filter(str.isdigit, os.listdir("/proc")):
            if int(p) == os.getpid() or not alive(p):
                continue
            try:
                with open(f"/proc/{p}/cmdline", "rb") as c, open(f"/proc/{p}/environ", "rb") as e:
                    if self.dir.encode() in c.read() + e.read():
                        found.append(int(p))
            except OSError:
                pass
        return found

    def end_all(self):
        for p in self.pids():
            try:
                os.kill(p, signal.SIGKILL)
            except OSError:
                pass

    def sandbox(self, *args, ok=True):
        done = subprocess.run([SANDBOX, *args], env=self.env, capture_output=True, text=True, timeout=60)
        if ok:
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        return done

    def bus(self, *args, reply=True):
        with open(os.path.join(self.state, "dbus.addr")) as f:
            address = f.readline().strip()
        return subprocess.run(
            [
                "dbus-send",
                f"--bus={address}",
                "--print-reply=literal" if reply else "--type=method_call",
                "--dest=org.freedesktop.DBus",
                "/",
                *args,
            ],
            env={"PATH": os.environ["PATH"]},
            capture_output=True,
            text=True,
            timeout=20,
        )

    def start_probe(self):
        """The bus starts the probe service; what that one saw."""
        # (the probe never takes its name, so the call would wait for nothing)
        self.bus("org.freedesktop.DBus.StartServiceByName", f"string:{PROBE}", "uint32:0", reply=False)
        for _ in range(100):
            if os.path.exists(self.path("seen.json")):
                with open(self.path("seen.json")) as f:
                    return json.load(f)
            time.sleep(0.05)
        self.fail("the bus didn't start the probe service")

    def test_a_service_sees_nothing_of_the_callers_session(self):
        self.sandbox("start", "weston", "--id", "t", "--services")
        env = self.start_probe()["env"]
        for name, value in self.caller.items():
            self.assertNotEqual(env.get(name), value, f"{name} is the caller's")
        self.assertEqual(os.path.realpath(env["XDG_RUNTIME_DIR"]), os.path.join(os.path.realpath(self.state), "run"))
        self.assertEqual(env.get("WAYLAND_DISPLAY"), "wayland-1", "the sandbox's own display")
        self.sandbox("stop", "t")

    def test_without_the_option_the_bus_starts_nothing(self):
        self.sandbox("start", "weston", "--id", "t")
        names = self.bus("org.freedesktop.DBus.ListActivatableNames").stdout.split()
        self.assertEqual([n for n in names if "." in n], ["org.freedesktop.DBus"])
        said = self.bus("org.freedesktop.DBus.StartServiceByName", f"string:{PROBE}", "uint32:0")
        self.assertIn("ServiceUnknown", said.stderr)
        self.assertFalse(os.path.exists(self.path("seen.json")))
        self.sandbox("stop", "t")
        self.assertEqual(self.pids(), [])

    def test_stop_ends_what_the_bus_started(self):
        self.sandbox("start", "weston", "--id", "t", "--services")
        pid = self.start_probe()["pid"]
        self.assertTrue(alive(pid))
        self.sandbox("stop", "t")
        self.assertFalse(alive(pid), "the service outlived its sandbox")
        self.assertEqual(self.pids(), [])
        self.assertEqual(os.listdir(self.path("caller")), [], "the runtime link is gone")

    def in_namespace(self, steps, path=""):
        """Runs shell steps where mounting is allowed; $SB is sandbox.sh, $RUN the runtime folder."""
        os.makedirs(self.path("files"))
        with open(self.path("files/kept.txt"), "w") as f:
            f.write("the user's own\n")
        env = {**self.env, "SB": SANDBOX, "RUN": os.path.join(self.state, "run"), "FILES": self.path("files")}
        env["PATH"] = path + env["PATH"]
        return subprocess.run([*NAMESPACE, "bash", "-c", steps], env=env, capture_output=True, text=True, timeout=90)

    @unittest.skipUnless(can_mount(), "needs an unprivileged user namespace")
    def test_stop_takes_a_mount_down_and_the_next_start_deletes_nothing_through_it(self):
        done = self.in_namespace("""set -e
            "$SB" start weston --id t >/dev/null
            mkdir "$RUN/doc"; mount --bind "$FILES" "$RUN/doc"; test -f "$RUN/doc/kept.txt"
            "$SB" stop t
            ! grep -F "$RUN" /proc/self/mountinfo
            "$SB" start weston --id t >/dev/null; "$SB" stop t""")
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertTrue(os.path.exists(self.path("files/kept.txt")), "deleted through the mount")

    @unittest.skipUnless(can_mount(), "needs an unprivileged user namespace")
    def test_a_mount_that_stays_stops_the_next_start_before_it_deletes(self):
        for name in ("umount", "fusermount", "fusermount3"):
            os.makedirs(self.path("stuck"), exist_ok=True)
            self.script(f"stuck/{name}", "#!/bin/sh\nexit 1\n")
        done = self.in_namespace(
            """"$SB" start weston --id t >/dev/null || exit 9
            mkdir "$RUN/doc"; mount --bind "$FILES" "$RUN/doc" || exit 9
            "$SB" stop t; echo "stop $?"
            "$SB" start weston --id t; echo "start $?" """,
            path=self.path("stuck") + ":",
        )
        self.assertIn("stop 1\n", done.stdout, done.stderr)
        self.assertIn("start 1\n", done.stdout, done.stderr)
        self.assertIn("still mounted", done.stderr)
        self.assertTrue(os.path.exists(self.path("files/kept.txt")), "deleted through the mount")


if __name__ == "__main__":
    if not os.access(SANDBOX, os.X_OK):
        sys.exit(f"no sandbox.sh at {SANDBOX}")
    unittest.main()
