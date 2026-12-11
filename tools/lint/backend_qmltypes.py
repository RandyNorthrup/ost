#!/usr/bin/env python3
"""The com.ost.desktop type description qmllint reads, made from the Rust.

OST's QML objects (Backend, ChatBackend, CallBackend…) are QObjects that
cxx-qt registers from desktop/src's bridges; their plugin.qmltypes only
exists after a build, which the Lint job doesn't run, so qmllint couldn't
check a single read or call on them (TASK-0664). This writes the
description from the bridges themselves: each `#[qml_element]` QObject
with its #[qproperty]s (and their xChanged signals), #[qinvokable]s and
#[qsignal]s, named as cxx-qt names them for QML. tools/lint/qmllint.py
passes the folder it writes to qmllint (-I), so the description is made
from the code on every run and can't fall behind it.

Usage: tools/lint/backend_qmltypes.py <out dir>   (writes <out>/com/ost/desktop)
       tools/lint/backend_qmltypes.py --check <a build's plugin.qmltypes>
           (CI's Build and test: fails when the two disagree on any member)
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


def qml_type(rust):
    """A Rust argument or return type as a qmltypes type name ("" for none)."""
    t = re.sub(r"\s+", " ", rust or "").strip()
    t = re.sub(r"^&\s*(mut\s+)?", "", t)
    t = re.sub(r"^\*\s*(mut|const)\s+", "", t)
    t = t.split("::")[-1]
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


def objects(rust):
    """[{name, base, properties: [(name, type)], methods: [(name, ret, [(arg, type)])],
    signals: [(name, [(arg, type)])]}] for one bridge file."""
    bridge = bridge_text(rust)
    if not bridge:
        return []
    found = {}
    order = []
    # A QObject: its attribute run, then `type Name = super::X;`.
    for m in re.finditer(r"((?:\s*(?:#\[[^\]]*\]|///[^\n]*))+)\s*type\s+(\w+)\s*=\s*super::\w+\s*;", bridge):
        attrs, name = m.group(1), m.group(2)
        if "#[qml_element]" not in attrs:
            continue
        base = re.search(r"#\[base\s*=\s*(\w+)\s*\]", attrs)
        props = []
        for p in re.finditer(r"#\[qproperty\(\s*([^,]+?)\s*,\s*([a-z0-9_]+)([^\]]*)\)\]", attrs):
            named = re.search(r'cxx_name\s*=\s*"([^"]+)"', p.group(3))
            props.append((named.group(1) if named else camel(p.group(2)), qml_type(p.group(1))))
        found[name] = {
            "name": name,
            "base": base.group(1) if base else "QObject",
            "properties": props,
            "methods": [],
            "signals": [],
        }
        order.append(name)
    # Functions: an attribute run with #[qinvokable] or #[qsignal], then the
    # declaration up to its `;` (it may span lines).
    for m in re.finditer(
        r"((?:\s*(?:#\[[^\]]*\]|///[^\n]*))+)\s*(?:pub\s+)?(?:unsafe\s+)?fn\s+(\w+)\s*\(([^;]*?)\)\s*(?:->\s*([^;]+?))?\s*;",
        bridge,
        re.S,
    ):
        attrs, fname, args, ret = m.group(1), m.group(2), m.group(3), m.group(4)
        kind = "signal" if "#[qsignal]" in attrs else "method" if "#[qinvokable]" in attrs else None
        # (An inherited signal, QQuickItem's own: the base type has it.)
        if not kind or "#[inherit]" in attrs:
            continue
        parts = split_args(args)
        if not parts or not parts[0].startswith("self"):
            continue
        owner = re.search(r"(\w+)\s*>?\s*$", parts[0].split(":", 1)[1].strip().rstrip(">"))
        owner = owner.group(1) if owner else ""
        if owner not in found:
            continue
        named = re.search(r'#\[cxx_name\s*=\s*"([^"]+)"\]', attrs)
        qname = named.group(1) if named else camel(fname)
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
                out.extend(objects(f.read()))
    return out


def qmltypes(objs):
    """The plugin.qmltypes text for these objects."""

    def q(s):
        return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'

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
            "        exportMetaObjectRevisions: [256]",
        ]
        for name, typ in o["properties"]:
            setter = "set" + name[0].upper() + name[1:]
            lines.append(
                f"        Property {{ name: {q(name)}; type: {q(typ or 'QVariant')}; read: {q(name)};"
                f" write: {q(setter)}; notify: {q(name + 'Changed')}; index: 0 }}"
            )
        for name, _ in o["properties"]:
            lines.append(f"        Signal {{ name: {q(name + 'Changed')} }}")
        # (cxx-qt's property setters are the object's methods too.)
        for name, typ in o["properties"]:
            setter = "set" + name[0].upper() + name[1:]
            lines.append(
                f'        Method {{ name: {q(setter)}; Parameter {{ name: "value"; type: {q(typ or "QVariant")} }} }}'
            )
        for name, params in o["signals"]:
            lines.append("        Signal {")
            lines.append(f"            name: {q(name)}")
            for pn, pt in params:
                lines.append(f"            Parameter {{ name: {q(pn)}; type: {q(pt or 'QVariant')} }}")
            lines.append("        }")
        for name, ret, params in o["methods"]:
            lines.append("        Method {")
            lines.append(f"            name: {q(name)}")
            if ret:
                lines.append(f"            type: {q(ret)}")
            for pn, pt in params:
                lines.append(f"            Parameter {{ name: {q(pn)}; type: {q(pt or 'QVariant')} }}")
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
    elif len(sys.argv) == 2:
        write(sys.argv[1])
    else:
        sys.exit(__doc__)
