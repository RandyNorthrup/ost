// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Another chat opens: what is open over the last one (a dialog, a picker, a
// menu) closes, so its answer can't reach a chat it wasn't opened for.

/// Close the popups of `host`: those declared right in it, those its
/// LazyObjects made, and what it lists in `morePopups`: popups it makes on
/// first use or has in an item of its own, and items that have popups of
/// their own. What is open inside a popup closes with it (`closeInside`).
/// Not one that keeps its own chat (`keepsItsChat`): it holds something of
/// yours (a file's question) that goes where it was meant to. One that acts
/// on being closed (it saves what was typed, or opens what was picked) has a
/// `drop()`, which closes it without that.
/// (Looking through all a conversation holds took 0.2 s: the lists are
/// short, and tst_dialogs_close_with_their_chat.qml does look through it
/// all and finds one that is missing.)
export function closePopups(host) {
    const isPopup = o => o.closePolicy !== undefined
    const each = (list, more) => {
        for (let i = 0; list && i < list.length; i++) {
            const at = list[i]
            const o = at && !isPopup(at) && at.component !== undefined ? at.item : at
            if (!o) continue
            if (!isPopup(o)) { if (more) closePopups(o) }
            else if (o.visible && !o.keepsItsChat) shut(o, new Set())
        }
    }
    each(host.resources, false)
    each(host.morePopups, true)
}

/// Close `o`, first what is open inside it.
function shut(o, seen) {
    closeInside(o, seen)
    if (o.drop) o.drop(); else o.close()
}

/// Close what is open inside `o`: a dropdown's list, a question of its own
/// ("Unsaved changes"), a file dialog. Qt leaves them open over a dialog that
/// closed. (Only an open dialog is looked through, which isn't much.)
function closeInside(o, seen) {
    if (!o || typeof o !== "object" || seen.has(o)) return
    seen.add(o)
    const each = at => {
        if (!at || typeof at !== "object" || seen.has(at)) return
        if (at.visible && typeof at.open === "function" && typeof at.close === "function") shut(at, seen)
        else closeInside(at, seen)
    }
    for (const list of [o.resources, o.children]) for (let i = 0; list && i < list.length; i++) each(list[i])
    each(o.contentItem)
    each(o.item)
}
