#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""The com.ost.desktop type description qmllint reads, made from the Rust.

OST's QML objects (Backend, ChatBackend, CallBackend…) are QObjects that
cxx-qt registers from desktop/src's bridges; their plugin.qmltypes only
exists after a build, which the Lint job doesn't run, so qmllint couldn't
check a single read or call on them (TASK-0664). This writes the
description from the bridges themselves: each `#[qml_element]` QObject
with its #[qproperty]s (and their xChanged signals and setters, unless the
property's flags leave them out), #[qinvokable]s and #[qsignal]s, named as
cxx-qt names them for QML. A `#[qml_singleton]` is described as one, and a
raw pointer to another bridge's object as that type (the Backends registry,
TASK-0846). tools/lint/qmllint.py
passes the folder it writes to qmllint (-I), so the description is made
from the code on every run and can't fall behind it.

Usage: tools/lint/backend_qmltypes.py <out dir>   (writes <out>/com/ost/desktop)
       tools/lint/backend_qmltypes.py --check <a build's plugin.qmltypes>
           (CI's Build and test: fails when the two disagree on any member)
       tools/lint/backend_qmltypes.py --mocks <out dir>
           (QML stand-ins for the QML unit tests: tools/ci/qml-tests.sh)
"""

import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
SRC = os.path.join(ROOT, "desktop", "src")
MODULE = "com.ost.desktop"

# Rust types as QML sees them (cxx-qt's Qt type mapping).
TYPES = {
    "QString": "QString",
    "bool": "bool",
    "i32": "int",
    "u32": "uint",
    "i64": "qlonglong",
    "u64": "qulonglong",
    "f32": "float",
    "f64": "double",
    "QUrl": "QUrl",
    "QVariant": "QVariant",
    "QStringList": "QStringList",
    "QByteArray": "QByteArray",
    "QColor": "QColor",
    "QPointF": "QPointF",
    "QSizeF": "QSizeF",
    "QRectF": "QRectF",
    "QDateTime": "QDateTime",
}


def camel(snake):
    """cxx-qt's #[auto_cxx_name]: snake_case to camelCase, a word break
    between letters and digits too (`call_e2ee` is `callE2Ee`)."""
    words = [p for w in snake.split("_") if w for p in re.findall(r"[A-Za-z]+|[0-9]+", w)]
    return "".join(w.lower() if i == 0 else w[0].upper() + w[1:].lower() for i, w in enumerate(words))


# The bridges' QObject names (all_objects fills it before it reads them), so a
# raw pointer to one (`*mut ChatBackend`, the Backends registry's members) is
# described as that type's pointer rather than a QVariant.
OBJECT_NAMES = set()


def qml_type(rust):
    """A Rust argument or return type as a qmltypes type name ("" for none)."""
    t = re.sub(r"\s+", " ", rust or "").strip()
    t = re.sub(r"^&\s*(mut\s+)?", "", t)
    pointer = re.match(r"^\*\s*(mut|const)\s+", t)
    t = re.sub(r"^\*\s*(mut|const)\s+", "", t)
    t = t.split("::")[-1]
    if pointer and t in OBJECT_NAMES:
        return t + "*"
    if not t or t == "()":
        return ""
    if t in TYPES:
        return TYPES[t]
    if t in ("QObject", "QQuickItem", "QQuickWindow", "QWindow"):
        return t + "*"
    return "QVariant"


def split_args(args):
    out, depth, cur = [], 0, ""
    for c in args:
        if c in "<(":
            depth += 1
        elif c in ">)":
            depth -= 1
        if c == "," and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += c
    if cur.strip():
        out.append(cur)
    return [a.strip() for a in out if a.strip()]


def bridge_text(rust):
    """The cxx-qt bridge module of a file ("" without one)."""
    start = rust.find("#[cxx_qt::bridge]")
    if start < 0:
        return ""
    m = re.search(r"^}\s*$", rust[start:], re.M)
    return rust[start : start + m.start()] if m else rust[start:]


def declarations(bridge):
    """[(attribute lines, declaration)] in a bridge: each `type …;` and
    `fn …;` with the attributes and doc comments right above it (an
    attribute or a declaration may span lines). Read line by line: no
    backtracking regular expression over the file."""
    out, attrs, lines, i = [], [], bridge.split("\n"), 0
    while i < len(lines):
        t = lines[i].strip()
        if t.startswith("#["):
            text = t
            while text.count("[") > text.count("]") and i + 1 < len(lines):
                i += 1
                text += " " + lines[i].strip()
            attrs.append(text)
        elif t.startswith("//"):
            attrs.append(t)
        elif re.match(r"(pub\s+)?(unsafe\s+)?(type|fn)\s", t):
            text = t
            while ";" not in text and i + 1 < len(lines):
                i += 1
                text += " " + lines[i].strip()
            out.append((attrs, text))
            attrs = []
        elif t:
            attrs = []
        i += 1
    return out


def objects(rust):
    """[{name, base, properties: [(name, type)], methods: [(name, ret, [(arg, type)])],
    signals: [(name, [(arg, type)])]}] for one bridge file."""
    bridge = bridge_text(rust)
    if not bridge:
        return []
    OBJECT_NAMES.update(re.findall(r"type\s+(\w+)\s*=\s*super::\w+\s*;", bridge))
    found, order, fns = {}, [], []
    for attrs, decl in declarations(bridge):
        joined = " ".join(attrs)
        qobject = re.match(r"(?:pub\s+)?type\s+(\w+)\s*=\s*super::\w+\s*;", decl)
        if qobject and "#[qml_element]" in joined:
            name = qobject.group(1)
            base = re.search(r"#\[base\s*=\s*(\w+)\s*\]", joined)
            props, readonly, silent, constant = [], set(), set(), set()
            for a in attrs:
                p = re.match(r"#\[qproperty\(([^,]+),\s*([a-z0-9_]+)(.*)\)\]$", a)
                if p:
                    named = re.search(r'cxx_name\s*=\s*"([^"]+)"', p.group(3))
                    pname = named.group(1) if named else camel(p.group(2))
                    props.append((pname, qml_type(p.group(1))))
                    # No flags: READ, WRITE and NOTIFY. Given flags are the
                    # only ones (`READ = f, CONSTANT`: no setter, no xChanged).
                    flags = set(re.findall(r"\b(READ|WRITE|NOTIFY|CONSTANT)\b", p.group(3)))
                    if flags and "WRITE" not in flags:
                        readonly.add(pname)
                    if flags and "NOTIFY" not in flags:
                        silent.add(pname)
                    if "CONSTANT" in flags:
                        constant.add(pname)
            found[name] = {
                "name": name,
                "base": base.group(1) if base else "QObject",
                "properties": props,
                "readonly": readonly,
                "silent": silent,
                "constant": constant,
                "singleton": "#[qml_singleton]" in joined,
                "methods": [],
                "signals": [],
            }
            order.append(name)
        elif re.match(r"(pub\s+)?(unsafe\s+)?fn\s", decl):
            fns.append((joined, decl))
    # Functions: #[qinvokable] or #[qsignal] (not #[inherit]: the base
    # type's own), on one of this file's QObjects.
    for joined, decl in fns:
        kind = "signal" if "#[qsignal]" in joined else "method" if "#[qinvokable]" in joined else None
        if not kind or "#[inherit]" in joined:
            continue
        head = re.match(r"(?:pub\s+)?(?:unsafe\s+)?fn\s+(\w+)\s*\(", decl)
        if not head:
            continue
        rest = decl[head.end() :]
        depth, close = 1, -1
        for k, c in enumerate(rest):
            depth += c == "("
            depth -= c == ")"
            if depth == 0:
                close = k
                break
        if close < 0:
            continue
        args, tail = rest[:close], rest[close + 1 :]
        ret = tail.split("->", 1)[1].split(";")[0] if "->" in tail else ""
        parts = split_args(args)
        if not parts or not parts[0].startswith("self"):
            continue
        owner = re.findall(r"\w+", parts[0].split(":", 1)[1])
        owner = owner[-1] if owner else ""
        if owner not in found:
            continue
        named = re.search(r'#\[cxx_name\s*=\s*"([^"]+)"\]', joined)
        qname = named.group(1) if named else camel(head.group(1))
        params = []
        for a in parts[1:]:
            n, _, t = a.partition(":")
            params.append((camel(n.strip()), qml_type(t)))
        if kind == "signal":
            found[owner]["signals"].append((qname, params))
        else:
            found[owner]["methods"].append((qname, qml_type(ret), params))
    return [found[n] for n in order]


def all_objects(src=SRC):
    out = []
    for name in sorted(os.listdir(src)):
        if name.endswith(".rs"):
            with open(os.path.join(src, name), encoding="utf-8") as f:
                OBJECT_NAMES.update(re.findall(r"type\s+(\w+)\s*=\s*super::\w+\s*;", bridge_text(f.read())))
    for name in sorted(os.listdir(src)):
        if name.endswith(".rs"):
            with open(os.path.join(src, name), encoding="utf-8") as f:
                out.extend(objects(f.read()))
    return out


def qmltypes(objs):
    """The plugin.qmltypes text for these objects."""

    def q(s):
        return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'

    def typed(t):
        """`type: …` (and isPointer for a bridge QObject's pointer)."""
        if t.endswith("*") and t[:-1] in OBJECT_NAMES:
            return f"type: {q(t[:-1])}; isPointer: true"
        return f"type: {q(t or 'QVariant')}"

    lines = [
        "import QtQuick.tooling 1.2",
        "",
        "// Made from desktop/src's cxx-qt bridges by tools/lint/backend_qmltypes.py.",
        "Module {",
    ]
    for o in objs:
        lines += [
            "    Component {",
            f"        file: {q(o['name'] + '.rs')}",
            f"        name: {q(o['name'])}",
            '        accessSemantics: "reference"',
            f"        prototype: {q(o['base'])}",
            f"        exports: [{q(MODULE + '/' + o['name'] + ' 1.0')}]",
        ]
        if o.get("singleton"):
            lines += ["        isCreatable: false", "        isSingleton: true"]
        lines.append("        exportMetaObjectRevisions: [256]")
        ro, silent, constant = o.get("readonly", set()), o.get("silent", set()), o.get("constant", set())
        for name, typ in o["properties"]:
            setter = "set" + name[0].upper() + name[1:]
            lines.append(
                f"        Property {{ name: {q(name)}; {typed(typ)}; "
                + ("isReadonly: true; " if name in ro else "")
                + ("isPropertyConstant: true; " if name in constant else "")
                + f"read: {q(name)}; "
                + ("" if name in ro else f"write: {q(setter)}; ")
                + ("" if name in silent else f"notify: {q(name + 'Changed')}; ")
                + "index: 0 }"
            )
        for name, _ in o["properties"]:
            if name not in silent:
                lines.append(f"        Signal {{ name: {q(name + 'Changed')} }}")
        # (cxx-qt's property setters are the object's methods too.)
        for name, typ in o["properties"]:
            if name in ro:
                continue
            setter = "set" + name[0].upper() + name[1:]
            lines.append(f'        Method {{ name: {q(setter)}; Parameter {{ name: "value"; {typed(typ)} }} }}')
        for name, params in o["signals"]:
            lines.append("        Signal {")
            lines.append(f"            name: {q(name)}")
            for pn, pt in params:
                lines.append(f"            Parameter {{ name: {q(pn)}; {typed(pt)} }}")
            lines.append("        }")
        for name, ret, params in o["methods"]:
            lines.append("        Method {")
            lines.append(f"            name: {q(name)}")
            if ret:
                lines.append(f"            {typed(ret)}")
            for pn, pt in params:
                lines.append(f"            Parameter {{ name: {q(pn)}; {typed(pt)} }}")
            lines.append("        }")
        lines.append("    }")
    lines.append("}")
    return "\n".join(lines) + "\n"


def write(out_dir, src=SRC):
    """Write <out_dir>/com/ost/desktop/{qmldir,plugin.qmltypes}; returns out_dir."""
    folder = os.path.join(out_dir, *MODULE.split("."))
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, "qmldir"), "w", encoding="utf-8") as f:
        # (Its QQuickItem-based types need QtQuick's to resolve.)
        f.write(f"module {MODULE}\ntypeinfo plugin.qmltypes\ndepends QtQuick\n")
    with open(os.path.join(folder, "plugin.qmltypes"), "w", encoding="utf-8") as f:
        f.write(qmltypes(all_objects(src)))
    return out_dir


# QML's own types for the description's (a mock's property, parameter and
# return types), with the value a mock gives back when a test sets none.
MOCK_TYPES = {
    "QString": ("string", '""'),
    "bool": ("bool", "false"),
    "int": ("int", "0"),
    "uint": ("real", "0"),
    "qlonglong": ("real", "0"),
    "qulonglong": ("real", "0"),
    "float": ("real", "0"),
    "double": ("real", "0"),
    "QUrl": ("url", '""'),
    "QObject*": ("QtObject", "null"),
}


# Theme.qml formats every date and time with these; a test may name some of
# them, and the others are English (United States)'s.
REGIONAL = (
    '({ shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", '
    'longDateNoYear: "dddd, MMMM d", shortTime: "h:mm AP", longTime: "h:mm:ss AP" })'
)


def mock_qml(o):
    """A QML stand-in for one bridge object, for the QML unit tests
    (TASK-0818): the same properties, signals and methods with the same names
    and types, made from the same Rust as the lint's description, so it can't
    name a member the real type doesn't have. Each method records its call in
    mockCalls ([name, args...], in place: a binding that calls one doesn't
    depend on mockCalls) and gives
    back mockReturns[name] (a value, or a function of the arguments), else its
    type's empty value."""

    def t(rust):
        return MOCK_TYPES.get(rust, ("var", "undefined"))

    base = "QtObject" if o["base"] == "QObject" else "Item"
    lines = ["pragma Singleton"] if o.get("singleton") else []
    lines += [
        "// SPDX-FileCopyrightText: Copyright the OST contributors",
        "// SPDX-License-Identifier: MIT",
        "",
        "// Made by tools/lint/backend_qmltypes.py --mocks from desktop/src's",
        f"// bridge for {o['name']}: a stand-in for the QML unit tests (TASK-0818).",
        "import QtQuick",
        "",
        f"{base} {{",
        "    // The calls go into mockRec.calls (a plain object's array, which",
        "    // mockCalls is) in place: a binding that calls a method doesn't depend",
        "    // on mockCalls, so neither a call (which used to notify every binding",
        "    // that had made one, and they re-ran each other without end) nor a",
        "    // test's mockCalls = [] re-runs it (TASK-0923).",
        "    readonly property var mockRec: ({ calls: [] })",
        "    property var mockCalls: mockRec.calls",
        "    onMockCallsChanged: mockRec.calls = mockCalls",
        "    property var mockReturns: ({})",
        "    function mockCall(name, args, empty) {",
        "        mockRec.calls.push([name].concat(args))",
        "        const r = mockReturns[name]",
        '        return typeof r === "function" ? r.apply(null, args) : r === undefined ? empty : r',
        "    }",
    ]
    for name, typ in o["properties"]:
        lines.append(f"    property {t(typ)[0]} {name}")
    for name, params in o["signals"]:
        lines.append(f"    signal {name}(" + ", ".join(f"{pn}: {t(pt)[0]}" for pn, pt in params) + ")")
    for name, typ in o["properties"]:
        if name in o.get("readonly", set()):
            continue
        setter = "set" + name[0].upper() + name[1:]
        lines.append(f"    function {setter}(value: {t(typ)[0]}) {{ {name} = value }}")
    for name, ret, params in o["methods"]:
        args = ", ".join(f"{pn}: {t(pt)[0]}" for pn, pt in params)
        names = ", ".join(pn for pn, _ in params)
        if ret:
            qt, empty = t(ret)
            if name == "regionalFormatsJson":
                all_of = f'Object.assign({REGIONAL}, JSON.parse(mockCall("{name}", [], "{{}}")))'
                lines.append(f"    function {name}(): {qt} {{ return JSON.stringify({all_of}) }}")
                continue
            lines.append(f'    function {name}({args}): {qt} {{ return mockCall("{name}", [{names}], {empty}) }}')
        else:
            lines.append(f'    function {name}({args}) {{ mockCall("{name}", [{names}]) }}')
    lines.append("}")
    return "\n".join(lines) + "\n"


def write_mocks(out_dir, src=SRC):
    """Write <out_dir>/com/ost/desktop/: a QML-only com.ost.desktop module with
    a mock_qml stand-in for each bridge object, for qmltestrunner's -import
    (tools/ci/qml-tests.sh). Returns out_dir."""
    folder = os.path.join(out_dir, *MODULE.split("."))
    os.makedirs(folder, exist_ok=True)
    objs = all_objects(src)
    for o in objs:
        with open(os.path.join(folder, o["name"] + ".qml"), "w", encoding="utf-8") as f:
            f.write(mock_qml(o))
    with open(os.path.join(folder, "qmldir"), "w", encoding="utf-8") as f:
        f.write(
            f"module {MODULE}\n"
            + "".join(f"{'singleton ' if o.get('singleton') else ''}{o['name']} 1.0 {o['name']}.qml\n" for o in objs)
        )
    return out_dir


def members_of_qmltypes(text):
    """{component name: set of its Property, Method and Signal names} from a
    plugin.qmltypes (the build's or ours)."""
    out, current, kind = {}, None, None
    for line in text.splitlines():
        t = line.strip()
        if t.startswith("Component {"):
            current = None
        m = re.match(r'name:\s*"([^"]+)"', t)
        block = re.match(r"(Property|Method|Signal)\s*\{", t)
        if block:
            kind = block.group(1)
            inline = re.search(r'name:\s*"([^"]+)"', t)
            if inline and current:
                out[current].add(inline.group(1))
                kind = None if t.endswith("}") else kind
            continue
        if m and kind and current:
            out[current].add(m.group(1))
            kind = None
        elif m and current is None:
            current = m.group(1)
            out.setdefault(current, set())
    return out


def check(built_path, src=SRC):
    """Differences between the build's plugin.qmltypes and ours, as lines
    ("" when they agree on every exported object's members)."""
    with open(built_path, encoding="utf-8") as f:
        built = members_of_qmltypes(f.read())
    ours = members_of_qmltypes(qmltypes(all_objects(src)))
    lines = []
    for name, members in sorted(ours.items()):
        theirs = built.get(name)
        if theirs is None:
            lines.append(f"{name}: not in the build's description")
            continue
        missing, extra = sorted(theirs - members), sorted(members - theirs)
        if missing:
            lines.append(f"{name}: the build has {', '.join(missing)}, the generated description doesn't")
        if extra:
            lines.append(f"{name}: the generated description has {', '.join(extra)}, the build doesn't")
    for name in sorted(set(built) - set(ours)):
        lines.append(f"{name}: in the build's description, not generated")
    return "\n".join(lines)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--check":
        diff = check(sys.argv[2])
        if diff:
            print(diff)
            sys.exit("backend_qmltypes: the generated com.ost.desktop description and the build's disagree (TASK-0664)")
        print("backend_qmltypes: the generated description matches the build's")
    elif len(sys.argv) == 3 and sys.argv[1] == "--mocks":
        write_mocks(sys.argv[2])
    elif len(sys.argv) == 2:
        write(sys.argv[1])
    else:
        sys.exit(__doc__)
