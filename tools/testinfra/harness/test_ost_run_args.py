# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""ost-run-args.sh passes each line of its file as one argument, verbatim (TASK-0835)."""

import os
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
RUN = os.path.join(HERE, "ost-run-args.sh")


class RunArgs(unittest.TestCase):
    def run_with(self, lines, extra=()):
        with tempfile.TemporaryDirectory() as d:
            args = os.path.join(d, "args.txt")
            with open(args, "w", newline="") as f:
                f.write(lines)
            # A stand-in for OST: prints each argument it got on a line of its own, NUL-separated.
            fake = os.path.join(d, "fake-ost")
            with open(fake, "w") as f:
                f.write('#!/bin/sh\nfor a in "$@"; do printf \'%s\\0\' "$a"; done\n')
            os.chmod(fake, 0o755)
            env = {"HOME": "/home/someone", "PATH": "/usr/bin:/bin"}
            out = subprocess.run([RUN, args, fake, *extra], capture_output=True, check=True, env=env)
            return out.stdout.decode().split("\0")[:-1]

    def test_each_line_is_one_argument_as_written(self):
        subject = "OST guard check 101745 test accounts only"
        got = self.run_with(
            "--cal-test\n"
            f"--cal-schedule={subject}\n"
            "--cal-card-cancel=OST~a:~b|single|\n"
            "--cal-body=$(touch /tmp/never) `x` \"q\" 'q' ~ $HOME *\n"
        )
        self.assertEqual(
            got,
            [
                "--cal-test",
                f"--cal-schedule={subject}",
                "--cal-card-cancel=OST~a:~b|single|",
                "--cal-body=$(touch /tmp/never) `x` \"q\" 'q' ~ $HOME *",
            ],
        )
        self.assertFalse(os.path.exists("/tmp/never"))

    def test_blank_lines_and_crlf_and_no_final_newline(self):
        self.assertEqual(self.run_with("\n--a\r\n\n--b=c d"), ["--a", "--b=c d"])

    def test_arguments_after_the_binary_come_last(self):
        got = self.run_with("--a\n", extra=["-qwindowgeometry", "1000x720+0+0"])
        self.assertEqual(got, ["--a", "-qwindowgeometry", "1000x720+0+0"])


if __name__ == "__main__":
    unittest.main()
