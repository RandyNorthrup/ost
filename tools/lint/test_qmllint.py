# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Tests for tools/lint/qmllint.py's check for files qmllint cuts short, and
for the com.ost.desktop type description it hands qmllint
(backend_qmltypes.py).

Runs the real qmllint (QMLLINT, as the wrapper finds it) on small QML files
in a scratch directory: tools/lint/lint.sh runs this before the lint itself,
in CI's container. Without qmllint the tests that need it are skipped,
except in CI, where they fail.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import backend_qmltypes  # noqa: E402
import qmllint  # noqa: E402

HAVE_QMLLINT = shutil.which(qmllint.QMLLINT) is not None
if not HAVE_QMLLINT and os.environ.get("CI") == "true":
    raise SystemExit(f"test_qmllint: no qmllint at {qmllint.QMLLINT}")

# A `const` in an arrow function nested in a QML function: what Qt 6.10
# and 6.11's qmllint stop at.
NESTED_CONST = "    function rows(list) { return list.map(p => { const name = p.name; return name }) }\n"
NESTED_VAR = NESTED_CONST.replace("const", "var")
UNQUALIFIED = "    function first() { return undefinedByAnyone }\n"


def qml(*members):
    return "import QtQuick\n\nItem {\n" + "".join(members) + "}\n"


class WithCanary(unittest.TestCase):
    def test_canary_goes_before_the_root_objects_closing_brace(self):
        text = qml(UNQUALIFIED) + "// trailing comment\n"
        out, line = qmllint.with_canary(text)
        lines = out.split("\n")
        self.assertEqual(lines[line - 1], qmllint.CANARY)
        self.assertEqual(lines[line], "}")
        # Every line before the closing brace keeps its number.
        before = text.split("\n")
        brace = before.index("}")
        self.assertEqual(lines[:brace], before[:brace])

    def test_braces_in_trailing_comments_dont_count(self):
        for tail in ("// example: { a: 1 }\n", "/* } */\n// }\n"):
            out, line = qmllint.with_canary(qml(UNQUALIFIED) + tail)
            lines = out.split("\n")
            self.assertEqual((lines[line - 1], lines[line]), (qmllint.CANARY, "}"), tail)
        out, line = qmllint.with_canary(qml(UNQUALIFIED)[:-1] + " // end {x}\n")
        self.assertEqual(out.split("\n")[line - 1], qmllint.CANARY)
        self.assertTrue(out.split("\n")[line].startswith("} // end"))

    def test_no_brace(self):
        self.assertEqual(qmllint.with_canary("import QtQuick\n"), (None, 0))


class DefaultJobs(unittest.TestCase):
    """How many qmllints at once without --jobs (TASK-1196): a full lint on
    a laptop with 7.7 GB ran it out of memory with one per CPU."""

    MEMINFO = "MemTotal:        7700000 kB\nMemFree:          900000 kB\nMemAvailable:    5600000 kB\n"

    def meminfo(self, text):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        path = os.path.join(d, "meminfo")
        with open(path, "w", encoding="ascii") as f:
            f.write(text)
        return path

    def test_mem_available_from_meminfo(self):
        self.assertEqual(qmllint.mem_available(self.meminfo(self.MEMINFO)), 5_600_000 * 1024)
        self.assertIsNone(qmllint.mem_available(self.meminfo("MemTotal: 7700000 kB\n")))
        self.assertIsNone(qmllint.mem_available(os.path.join(tempfile.gettempdir(), "no-such-meminfo")))

    def test_free_memory_holds_the_workers_down(self):
        available = qmllint.mem_available(self.meminfo(self.MEMINFO))
        jobs, why = qmllint.default_jobs(8, available, ci=False)
        self.assertEqual(jobs, 2)
        self.assertEqual(why, "8 CPUs, but 5.7 GB available, 2.5 GB each")

    def test_at_least_one_and_no_more_than_the_cpus(self):
        self.assertEqual(qmllint.default_jobs(8, 1_000_000_000, ci=False)[0], 1)
        self.assertEqual(
            qmllint.default_jobs(4, 64_000_000_000, ci=False), (4, "4 CPUs, 64.0 GB available, 2.5 GB each")
        )

    def test_ci_and_unknown_memory_keep_one_per_cpu(self):
        self.assertEqual(qmllint.default_jobs(4, 1_000_000_000, ci=True), (4, "4 CPUs, CI"))
        self.assertEqual(qmllint.default_jobs(4, None, ci=False), (4, "4 CPUs, free memory unknown"))


class CutShortProblems(unittest.TestCase):
    @staticmethod
    def result(rel, cut):
        return (rel, [], None, cut)

    def test_cut_short_file_fails_unless_allowed(self):
        results = [self.result("a.qml", True), self.result("b.qml", True), self.result("c.qml", False)]
        self.assertEqual(qmllint.cut_short_problems(results, {"b.qml": "why"}), (["a.qml"], []))

    def test_allowed_file_that_errored_is_not_called_analysed(self):
        results = [("a.qml", [], "qmllint crashed (signal 11)", False)]
        self.assertEqual(qmllint.cut_short_problems(results, {"a.qml": "why"}), ([], []))

    def test_allowed_file_analysed_to_the_end_must_come_off_the_list(self):
        results = [self.result("a.qml", False)]
        self.assertEqual(qmllint.cut_short_problems(results, {"a.qml": "why", "z.qml": "not linted"}), ([], ["a.qml"]))

    def test_allow_list_is_empty_or_explained(self):
        for rel, why in qmllint.CUT_SHORT_ALLOWED.items():
            self.assertTrue(rel.startswith("desktop/qml/") and why.strip(), rel)


BRIDGE = """
#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// Signed in.
        #[qproperty(bool, signed_in)]
        #[qproperty(QString, call_e2ee)]
        type Probe = super::ProbeRust;
        #[base = QQuickItem]
        #[qobject]
        #[qml_element]
        type Painted = super::PaintedRust;
    }
    extern "RustQt" {
        /// Open a link.
        #[qinvokable]
        fn open_external(self: &Probe, url: &QString, raise: bool) -> bool;
        #[qinvokable]
        #[cxx_name = "loadOlderActivity"]
        fn load_older(
            self: Pin<&mut Probe>,
        );
        #[qsignal]
        fn banner_requested(self: Pin<&mut Probe>, json: QString);
        #[inherit]
        #[qsignal]
        #[cxx_name = "widthChanged"]
        fn width_changed(self: Pin<&mut Painted>);
        /// Not for QML.
        fn helper(self: &Probe);
    }
}
"""


class BackendTypes(unittest.TestCase):
    def test_bridge_objects_and_members(self):
        objs = {o["name"]: o for o in backend_qmltypes.objects(BRIDGE)}
        self.assertEqual(sorted(objs), ["Painted", "Probe"])
        probe = objs["Probe"]
        self.assertEqual(probe["properties"], [("signedIn", "bool"), ("callE2Ee", "QString")])
        self.assertEqual(
            probe["methods"],
            [("openExternal", "bool", [("url", "QString"), ("raise", "bool")]), ("loadOlderActivity", "", [])],
        )
        self.assertEqual(probe["signals"], [("bannerRequested", [("json", "QString")])])
        # An inherited signal is the base type's own.
        self.assertEqual(objs["Painted"]["base"], "QQuickItem")
        self.assertEqual(objs["Painted"]["signals"], [])

    def test_description_lists_every_member_once(self):
        text = backend_qmltypes.qmltypes(backend_qmltypes.objects(BRIDGE))
        members = backend_qmltypes.members_of_qmltypes(text)
        self.assertEqual(
            members["Probe"],
            {
                "signedIn",
                "signedInChanged",
                "setSignedIn",
                "callE2Ee",
                "callE2EeChanged",
                "setCallE2Ee",
                "openExternal",
                "loadOlderActivity",
                "bannerRequested",
            },
        )
        self.assertIn('exports: ["com.ost.desktop/Probe 1.0"]', text)

    def test_check_names_what_the_build_has_and_we_dont(self):
        with tempfile.TemporaryDirectory() as d:
            src = os.path.join(d, "src")
            os.makedirs(src)
            with open(os.path.join(src, "probe.rs"), "w", encoding="utf-8") as f:
                f.write(BRIDGE)
            built = os.path.join(d, "plugin.qmltypes")
            text = backend_qmltypes.qmltypes(backend_qmltypes.objects(BRIDGE))
            with open(built, "w", encoding="utf-8") as f:
                f.write(text)
            self.assertEqual(backend_qmltypes.check(built, src), "")
            with open(built, "w", encoding="utf-8") as f:
                f.write(text.replace('name: "openExternal"', 'name: "openExternally"'))
            diff = backend_qmltypes.check(built, src)
            self.assertIn("Probe: the build has openExternally", diff)
            self.assertIn("generated description has openExternal,", diff + ",")

    def test_the_tree_bridges_all_have_their_objects(self):
        names = {o["name"] for o in backend_qmltypes.all_objects()}
        self.assertTrue(
            {
                "Backend",
                "ChatBackend",
                "CallBackend",
                "SettingsBackend",
                "CalendarBackend",
                "FilesBackend",
                "AppHostBackend",
            }
            <= names,
            names,
        )

    def test_mocks_have_exactly_the_description_members(self):
        # The QML unit tests' stand-ins (TASK-0818) against the description the
        # lint reads (and CI's Build and test checks against the build's).
        import re

        objs = backend_qmltypes.all_objects()
        described = backend_qmltypes.members_of_qmltypes(backend_qmltypes.qmltypes(objs))
        own = {"mockCalls", "mockReturns", "mockCall"}
        for o in objs:
            text = backend_qmltypes.mock_qml(o)
            props = re.findall(r"^    property \S+ (\w+)$", text, re.M)
            found = set(props) | set(re.findall(r"^    (?:signal|function) (\w+)\(", text, re.M))
            # (QML makes each property's xChanged signal itself.)
            expected = described[o["name"]] - {p + "Changed" for p in props}
            self.assertEqual(found - own, expected, o["name"])
            for name, ret, params in o["methods"]:
                sig = re.search(r"^    function " + name + r"\(([^)]*)\)(?:: (\w+))? \{", text, re.M)
                self.assertIsNotNone(sig, name)
                types = [a.split(": ")[1] for a in sig.group(1).split(", ") if a]
                self.assertEqual(types, [backend_qmltypes.MOCK_TYPES.get(t, ("var",))[0] for _, t in params], name)
                self.assertEqual(sig.group(2), backend_qmltypes.MOCK_TYPES.get(ret, ("var",))[0] if ret else None, name)

    def test_mocks_module_lists_every_object(self):
        with tempfile.TemporaryDirectory() as d:
            backend_qmltypes.write_mocks(d)
            folder = os.path.join(d, "com", "ost", "desktop")
            with open(os.path.join(folder, "qmldir"), encoding="utf-8") as f:
                lines = f.read().splitlines()
            listed = [line.split()[-3] for line in lines[1:]]
            names = [o["name"] for o in backend_qmltypes.all_objects()]
            self.assertEqual(listed, names)
            self.assertEqual(sorted(n[:-4] for n in os.listdir(folder) if n.endswith(".qml")), sorted(names))

    @unittest.skipUnless(HAVE_QMLLINT, "no qmllint")
    def test_qmllint_checks_backend_members(self):
        with tempfile.TemporaryDirectory() as d:
            backend_qmltypes.write(os.path.join(d, "types"))
            path = os.path.join(d, "Probe.qml")
            with open(path, "w", encoding="utf-8") as f:
                f.write(
                    "import QtQuick\nimport com.ost.desktop\n\nItem {\n    Backend { id: be }\n"
                    "    property bool a: be.signedIn\n    property var b: be.noSuchMember\n}\n"
                )
            out = os.path.join(d, "out.json")
            subprocess.run(
                [qmllint.QMLLINT, "-I", os.path.join(d, "types"), "--json", out, path], capture_output=True, check=False
            )
            with open(out, encoding="utf-8") as f:
                warnings = [w for fo in json.load(f)["files"] for w in fo["warnings"]]
            self.assertEqual([(w["id"], w["line"]) for w in warnings], [("missing-property", 7)], warnings)

    @unittest.skipUnless(HAVE_QMLLINT, "no qmllint")
    def test_qmllint_checks_reads_through_the_backends_registry(self):
        # TASK-0846: Backends.chat is a ChatBackend, so qmllint checks its members.
        with tempfile.TemporaryDirectory() as d:
            backend_qmltypes.write(os.path.join(d, "types"))
            path = os.path.join(d, "Probe.qml")
            with open(path, "w", encoding="utf-8") as f:
                f.write(
                    "import QtQuick\nimport com.ost.desktop\n\nItem {\n"
                    "    property bool a: Backends.core.signedIn\n    property var b: Backends.chat.noSuchMember\n}\n"
                )
            out = os.path.join(d, "out.json")
            subprocess.run(
                [qmllint.QMLLINT, "-I", os.path.join(d, "types"), "--json", out, path], capture_output=True, check=False
            )
            with open(out, encoding="utf-8") as f:
                warnings = [w for fo in json.load(f)["files"] for w in fo["warnings"]]
            self.assertEqual([(w["id"], w["line"]) for w in warnings], [("missing-property", 6)], warnings)


REGISTRY = """
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        type Probe;
    }
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(*mut Probe, probe, READ = probe_ptr, CONSTANT)]
        #[qproperty(*mut Probe, app_probe, cxx_name = "appProbe", READ = app_probe_ptr, CONSTANT)]
        #[qproperty(i32, count, READ, NOTIFY)]
        type Registry = super::RegistryRust;
    }
    unsafe extern "RustQt" {
        #[qinvokable]
        unsafe fn take(self: Pin<&mut Registry>, probe: *mut Probe) -> *mut Probe;
    }
}
"""


class BackendRegistryTypes(unittest.TestCase):
    """A singleton whose members are other bridges' objects (TASK-0846)."""

    def objs(self):
        backend_qmltypes.objects(BRIDGE)  # (Probe is a bridge object, as in the tree)
        return {o["name"]: o for o in backend_qmltypes.objects(REGISTRY)}

    def test_pointer_members_flags_and_singleton(self):
        reg = self.objs()["Registry"]
        self.assertTrue(reg["singleton"])
        self.assertEqual(reg["properties"], [("probe", "Probe*"), ("appProbe", "Probe*"), ("count", "int")])
        self.assertEqual(reg["readonly"], {"probe", "appProbe", "count"})
        self.assertEqual(reg["silent"], {"probe", "appProbe"})
        self.assertEqual(reg["constant"], {"probe", "appProbe"})
        self.assertEqual(reg["methods"], [("take", "Probe*", [("probe", "Probe*")])])
        # Without flags a property still reads, writes and notifies.
        probe = {o["name"]: o for o in backend_qmltypes.objects(BRIDGE)}["Probe"]
        self.assertEqual(
            (probe["readonly"], probe["silent"], probe["constant"], probe["singleton"]), (set(), set(), set(), False)
        )

    def test_description_of_the_registry(self):
        text = backend_qmltypes.qmltypes(list(self.objs().values()))
        self.assertIn("isSingleton: true", text)
        self.assertIn(
            'Property { name: "probe"; type: "Probe"; isPointer: true; isReadonly: true; isPropertyConstant: true;'
            ' read: "probe"; index: 0 }',
            text,
        )
        self.assertIn(
            'Property { name: "count"; type: "int"; isReadonly: true; read: "count";'
            ' notify: "countChanged"; index: 0 }',
            text,
        )
        self.assertIn('Parameter { name: "probe"; type: "Probe"; isPointer: true }', text)
        # No setter, and no xChanged for a CONSTANT member.
        self.assertEqual(
            backend_qmltypes.members_of_qmltypes(text)["Registry"],
            {"probe", "appProbe", "count", "countChanged", "take"},
        )

    def test_registry_mock_is_a_singleton_without_setters(self):
        text = backend_qmltypes.mock_qml(self.objs()["Registry"])
        self.assertTrue(text.startswith("pragma Singleton\n"))
        self.assertIn("    property var probe\n", text)
        self.assertNotIn("function setProbe", text)
        self.assertNotIn("function setCount", text)

    def test_tree_registry_reads_the_seven_backends(self):
        reg = {o["name"]: o for o in backend_qmltypes.all_objects()}["Backends"]
        self.assertTrue(reg["singleton"])
        self.assertEqual(
            dict(reg["properties"]),
            {
                "core": "Backend*",
                "calendar": "CalendarBackend*",
                "settings": "SettingsBackend*",
                "files": "FilesBackend*",
                "appHost": "AppHostBackend*",
                "chat": "ChatBackend*",
                "call": "CallBackend*",
            },
        )
        self.assertEqual(reg["constant"], set(dict(reg["properties"])))


class Singletons(unittest.TestCase):
    """The QML singletons (TASK-0816): the lint's qmldir declares them as the
    build registers them."""

    def test_qmldir_lists_each_type_and_marks_singletons(self):
        with tempfile.TemporaryDirectory() as d:
            for name, text in (
                ("Single.qml", "pragma Singleton\nimport QtQml\nQtObject {}\n"),
                ("Plain.qml", qml()),
                ("lower.qml", qml()),
            ):
                with open(os.path.join(d, name), "w", encoding="utf-8") as f:
                    f.write(text)
            types = "Plain 1.0 Plain.qml\nsingleton Single 1.0 Single.qml\n"
            self.assertEqual(qmllint.qmldir_for(d), types)

            # For the QML tests the same one goes into the folder itself, and
            # is left alone while it is right (TASK-1275).
            path = os.path.join(d, "qmldir")

            def read(p):
                with open(p, encoding="utf-8") as f:
                    return f.read()

            qmllint.write_qmldir(d)
            self.assertEqual(read(path), qmllint.QMLDIR_MADE + types)
            before = os.stat(path)
            qmllint.write_qmldir(d)
            after = os.stat(path)
            self.assertEqual((after.st_ino, after.st_mtime_ns), (before.st_ino, before.st_mtime_ns))

            # The lint never reads that one: it may be an older checkout's.
            os.remove(os.path.join(d, "Plain.qml"))
            with tempfile.TemporaryDirectory() as scratch:
                mirror = qmllint.mirror_of(d, scratch)
                self.assertEqual(read(os.path.join(mirror, "qmldir")), "singleton Single 1.0 Single.qml\n")
            self.assertEqual(read(path), qmllint.QMLDIR_MADE + types, "and doesn't write to it")

            # A folder's own is taken as it is.
            with open(path, "w", encoding="utf-8") as f:
                f.write("Single 2.0 Single.qml\n")
            with tempfile.TemporaryDirectory() as scratch:
                mirror = qmllint.mirror_of(d, scratch)
                self.assertEqual(read(os.path.join(mirror, "qmldir")), "Single 2.0 Single.qml\n")

    # (qmllint_pr_check's tree has desktop/qml, desktop/src and tools/lint only.)
    @unittest.skipUnless(
        os.path.exists(os.path.join(qmllint.ROOT, "desktop", "build.rs")), "desktop/build.rs isn't in this tree"
    )
    def test_the_build_registers_exactly_the_files_that_say_pragma_singleton(self):
        with open(os.path.join(qmllint.ROOT, "desktop", "build.rs"), encoding="utf-8") as f:
            build = f.read()
        start = build.index("let singletons = [")
        listed = build[start + len("let singletons = [") : build.index("]", start)]
        registered = sorted(n.split("/")[-1] for n in json.loads("[" + listed.strip().rstrip(",") + "]"))

        def says_singleton(name):
            with open(os.path.join(qmllint.QML, name), encoding="utf-8") as f:
                return qmllint.SINGLETON.search(f.read())

        marked = sorted(n for n in os.listdir(qmllint.QML) if n.endswith(".qml") and says_singleton(n))
        self.assertEqual(registered, marked)
        self.assertTrue(marked, "the tree has singletons")


@unittest.skipUnless(HAVE_QMLLINT, f"no qmllint at {qmllint.QMLLINT}")
class RealQmllint(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.scratch = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.addCleanup(self.scratch.cleanup)

    def lint(self, name, text):
        path = os.path.join(self.dir.name, name)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        return qmllint.lint(path, self.scratch.name)

    def test_nested_const_is_cut_short(self):
        _, found, error, cut = self.lint("Aborts.qml", qml(UNQUALIFIED, NESTED_CONST))
        self.assertIsNone(error)
        self.assertTrue(cut)
        # What qmllint itself says about it: nothing (Qt 6.10, 6.11).
        self.assertEqual(found, [])

    def test_nested_for_of_const_is_cut_short(self):
        loop = "    function f(list) { return () => { for (const p of list) console.log(p) } }\n"
        self.assertTrue(self.lint("Loops.qml", qml(loop))[3])

    def test_cut_short_in_a_later_object_keeps_earlier_findings(self):
        text = qml(UNQUALIFIED, "    Item {\n", NESTED_CONST, "    }\n")
        _, found, error, cut = self.lint("Partial.qml", text)
        self.assertIsNone(error)
        self.assertTrue(cut)
        self.assertEqual([(cat, line) for cat, line, _ in found], [("unqualified", 4)])

    def test_whole_file_reports_its_findings_without_the_canary(self):
        _, found, error, cut = self.lint("Whole.qml", qml(UNQUALIFIED, NESTED_VAR))
        self.assertIsNone(error)
        self.assertFalse(cut)
        self.assertEqual([(cat, line) for cat, line, _ in found], [("unqualified", 4)])

    def test_canary_counts_in_a_file_that_turns_unqualified_off(self):
        text = "// qmllint disable unqualified\n" + qml(UNQUALIFIED)
        _, found, error, cut = self.lint("Quiet.qml", text)
        self.assertIsNone(error)
        self.assertFalse(cut)
        self.assertEqual(found, [])

    def test_sibling_types_resolve_and_the_source_is_untouched(self):
        sibling = os.path.join(self.dir.name, "Badge.qml")
        with open(sibling, "w", encoding="utf-8") as f:
            f.write(qml())
        text = qml("    Badge {}\n")
        _, found, error, cut = self.lint("UsesBadge.qml", text)
        self.assertIsNone(error)
        self.assertFalse(cut)
        self.assertEqual(found, [])
        with open(os.path.join(self.dir.name, "UsesBadge.qml"), encoding="utf-8") as f:
            self.assertEqual(f.read(), text)
        self.assertEqual(sorted(os.listdir(self.dir.name)), ["Badge.qml", "UsesBadge.qml"])

    def test_a_singleton_reads_as_one(self):
        with open(os.path.join(self.dir.name, "Single.qml"), "w", encoding="utf-8") as f:
            f.write(
                "pragma Singleton\nimport QtQml\n\nQtObject {\n"
                "    readonly property int value: 1\n    function twice(n) { return 2 * n }\n}\n"
            )
        _, found, error, cut = self.lint("UsesSingle.qml", qml("    property int v: Single.value + Single.twice(2)\n"))
        self.assertIsNone(error)
        self.assertFalse(cut)
        self.assertEqual(found, [])


if __name__ == "__main__":
    unittest.main()
