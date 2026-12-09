// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A call's People picker ("Invite someone or dial a number"): its number
// row and its highlight, as Teams 26304's people picker (149526, 869978
// pstnLookupHelper) and Fluent's TagPicker show them (TASK-0347,
// TASK-0568). Node tests: desktop/tests/people_picker.test.mjs.

/// Whether a `4:` id holds an E.164 number ("+" and digits), the form
/// Teams asks the number's Teams user for (pstnAssignment).
export function e164Mri(mri) {
    return /^4:\+\d{1,20}$/.test(String(mri || ""));
}

/// The row for the number the typed text reads as. `number` is
/// pickerPhoneNumber's answer ({mri, display}) for `query`; `lookup` the
/// Teams user lookup's answer ({q, mri, person}) or null while none has
/// come back. Teams asks first whose number an E.164 one is and shows
/// that person in its place (their name and address's name, picking
/// rings them); a number that is no one's, or text that isn't an E.164
/// number, is the number row ("phone"). Null while an E.164 number's
/// lookup is pending (Teams' row comes up with its answer).
export function numberRow(number, lookup, query) {
    if (!number || !number.mri) return null;
    if (!e164Mri(number.mri))
        return { kind: "phone", mri: number.mri, name: number.display || "" };
    if (!lookup || lookup.q !== query || lookup.mri !== number.mri) return null;
    const p = lookup.person;
    if (p && p.mri && String(p.mri).indexOf("8:orgid:") === 0)
        return { kind: "person", mri: p.mri, name: p.name || "", detail: p.detail || "" };
    return { kind: "phone", mri: number.mri, name: number.display || "" };
}

/// Whether option `index` shows as highlighted. The first option is the
/// active one from the start (Enter picks it), but Fluent's TagPicker
/// draws the active option's fill and focus ring only once the arrow keys
/// have moved it (`keyed`; measured in Teams on the web as ost-test1,
/// 2026-12-07: the number row is aria-activedescendant with no fill until
/// ArrowDown, which outlines the next row in #F5F5F5).
export function highlighted(index, active, keyed) {
    return !!keyed && index === active;
}
