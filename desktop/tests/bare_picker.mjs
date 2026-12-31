// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A date picker without a field of its own (DatePickerField's `bare`,
// TASK-1162), for the tests that count a form's controls: it is no control,
// its owner's box is. `faults` turns that round: the picker must be ignored
// for screen readers, and the box it opens under must have a role and a name.

/// (`minDate`: the people picker of an event has a `bare` too.)
export function isBare(it) {
    return it.bare === true && it.minDate !== undefined;
}

/// (`accessible`: it => it.Accessible, which only a QML file knows.)
export function faults(it, accessible) {
    const at = (x, dx, dy) => x.x === dx && x.y === dy && x.width === it.width && x.height === it.height;
    const p = it.parent, box = it.x === 0 && it.y === 0 && p.width === it.width && p.height === it.height ? p
        : Array.from(p.children).find(x => x !== it && x.visible && at(x, it.x, it.y));
    if (!box) return ["a bare picker with no box in its place"];
    return [
        accessible(it).ignored ? "" : "a bare picker that isn't ignored",
        accessible(box).role ? "" : "a bare picker's box without a role",
        String(accessible(box).name) ? "" : "a bare picker's box without a name",
    ].filter(x => x);
}
