# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Tests for tools/lint/curl_retries.py."""
import contextlib
import io
import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(__file__))
import curl_retries  # noqa: E402

GOOD = "curl -fsSL --retry 5 --retry-all-errors --connect-timeout 30"


def lines(path, text):
    return [f.split(": ", 1)[0] for f in curl_retries.findings(path, text)]


class Findings(unittest.TestCase):
    def test_a_curl_that_retries_any_error_into_a_file_passes(self):
        self.assertEqual(lines("a.sh", f'{GOOD} -o "$f" "$url"\n'), [])
        self.assertEqual(lines("a.sh", f"{GOOD} -O \"$url\"\n{GOOD} --output=x u\n{GOOD} -fsSLo x u\n"), [])

    def test_retry_alone_is_a_finding(self):
        found = curl_retries.findings("a.sh", 'curl -fsSL --retry 3 -o "$f" "$url"\n')
        self.assertEqual(len(found), 1)
        self.assertIn("a.sh:1: no --retry-all-errors", found[0])

    def test_no_retry_at_all_is_a_finding(self):
        self.assertEqual(lines("a.sh", 'curl -fsSL -o x "$url"\n'), ["a.sh:1"])

    def test_writing_to_stdout_is_a_finding_even_with_every_retry(self):
        found = curl_retries.findings("a.sh", f'x=$({GOOD} "$q" | jq .)\n{GOOD} "$u" > log\n')
        self.assertEqual([f.split(": ")[0] for f in found], ["a.sh:1", "a.sh:2"])
        self.assertTrue(all("writes to stdout" in f for f in found))

    def test_every_command_start_counts(self):
        src = "\n".join([
            "get() { curl -fsSL --retry 3 \"$@\"; }",
            "if curl -fsSL --retry 3 -o a u; then :; fi",
            "if ! curl -fsSL --retry 3 -o a u; then :; fi",
            "true && curl -fsSL --retry 3 -o a u",
            "x=`curl -fsSL --retry 3 -o a u`",
            "      - run: curl -fsSL --retry 3 -o a u",
            "  elif curl -fsSL --retry 3 -o a u; then",
        ]) + "\n"
        self.assertEqual(lines("a.sh", src), [f"a.sh:{n}" for n in range(1, 8)])

    def test_a_continued_line_is_one_command_reported_at_its_first_line(self):
        src = f"true\n{GOOD} -H \"A: b\" \\\n  -o out \\\n  \"$url\"\ncurl --retry 3 \\\n  -o out u\n"
        self.assertEqual(lines("a.sh", src), ["a.sh:5"])

    def test_the_command_ends_at_its_own_pipe_or_list(self):
        # -o after the pipe belongs to another command; a quoted | or & is the URL's.
        self.assertEqual(lines("a.sh", f'{GOOD} "$u" | tee -o x\n'), ["a.sh:1"])
        self.assertEqual(lines("a.sh", f'{GOOD} -o x "https://h/?a=1&b=|" && echo ok\n'), [])
        self.assertEqual(lines("a.sh", f'{GOOD} -H "$(cat h)" -o x u\n'), [])

    def test_comments_and_other_words_are_not_commands(self):
        src = "\n".join([
            "# curl -fsSL --retry 3 u",
            "sh tools/ci/apt-install.sh curl ca-certificates",
            "echo use curl here",
            "libcurl -fsSL u",
            f"{GOOD} -o x u  # curl u",
        ]) + "\n"
        self.assertEqual(lines("a.sh", src), [])


class RetryCount(unittest.TestCase):
    """--retry-all-errors retries nothing without a count of 1 or more."""

    def problems(self, args):
        return curl_retries.findings("a.sh", f"curl -fsSL {args} -o out u\n")

    def test_a_literal_count_passes_in_either_form(self):
        self.assertEqual(self.problems("--retry 5 --retry-all-errors"), [])
        self.assertEqual(self.problems("--retry=5 --retry-all-errors"), [])
        self.assertEqual(self.problems("--retry '3' --retry-all-errors"), [])

    def test_no_count_zero_or_a_variable_is_a_finding(self):
        for args in ("--retry-all-errors", "--retry 0 --retry-all-errors",
                     "--retry=0 --retry-all-errors", '--retry "$N" --retry-all-errors',
                     "--retry-all-errors --retry"):
            with self.subTest(args=args):
                found = self.problems(args)
                self.assertEqual(len(found), 1, found)
                self.assertIn("--retry", found[0].split(": ")[1])

    def test_the_last_count_is_the_one_curl_uses(self):
        self.assertEqual(len(self.problems("--retry 5 --retry 0 --retry-all-errors")), 1)
        self.assertEqual(self.problems("--retry 0 --retry 5 --retry-all-errors"), [])


class OutputFile(unittest.TestCase):
    """The output option's value decides, not the option's name."""

    def problems(self, args):
        return curl_retries.findings("a.sh", f"{GOOD} {args}\n")

    def test_a_named_file_or_a_remote_name_passes(self):
        for args in ('-o "$f" u', "-oout u", "-fsSLo out u", "--output out u", "--output=out u",
                     "-O u", "--remote-name u", "--remote-name-all u", "--output-dir d -O u",
                     '-H "X: y" -o out u'):
            with self.subTest(args=args):
                self.assertEqual(self.problems(args), [])

    def test_stdout_by_any_name_is_a_finding(self):
        for args in ("-o - u", "--output - u", "--output=- u", "-o- u", "-o /dev/stdout u",
                     "--output /dev/fd/1 u", "-o '-' u", "--output-dir d u", "u -o",
                     "--output= u", '-H "-o x" u', "-o out -o - u"):
            with self.subTest(args=args):
                found = self.problems(args)
                self.assertEqual(len(found), 1, found)
                self.assertIn("writes to stdout", found[0])


class Files(unittest.TestCase):
    def tree(self, files):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        for p, text in files.items():
            os.makedirs(os.path.join(d, os.path.dirname(p)), exist_ok=True)
            with open(os.path.join(d, p), "w") as f:
                f.write(text)
        return d

    def run_main(self, d):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = curl_retries.main(["curl_retries.py", d])
        return rc, out.getvalue()

    def test_it_reads_workflows_and_scripts_but_not_tools_perf(self):
        bad = "curl -fsSL --retry 3 -o x u\n"
        d = self.tree({
            ".github/workflows/ci.yml": "      - run: " + bad,
            "desktop/packaging/flatpak/a.sh": bad,
            "Justfile": bad,
            "tools/perf/m.sh": bad,
            "docs/a.md": bad,
            ".github/README.md": bad,
            "target/x.sh": bad,
        })
        rc, out = self.run_main(d)
        self.assertEqual(rc, 1)
        named = sorted(line.split(":")[0] for line in out.splitlines() if not line.startswith("::"))
        self.assertEqual(named, [".github/workflows/ci.yml", "Justfile", "desktop/packaging/flatpak/a.sh"])
        self.assertIn("::error::3 curl command(s)", out)

    def test_a_clean_tree_passes_and_an_empty_one_is_an_error(self):
        self.assertEqual(self.run_main(self.tree({"a.sh": GOOD + " -o x u\n"}))[0], 0)
        self.assertEqual(self.run_main(self.tree({"a.md": "x\n"}))[0], 2)


if __name__ == "__main__":
    unittest.main()
