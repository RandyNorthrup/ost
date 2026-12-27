// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Another chat opens: what is open over the last one (a dialog, a picker, a
// menu) closes, so its answer can't reach a chat it wasn't opened for.

/// Close the popups of `host`: those declared right in it, those its
/// LazyObjects made, and what it lists in `morePopups`: popups it makes on
/// first use or has in an item of its own, and items that have popups of
/// their own. What is inside a popup goes with it. Not one that keeps its
/// own chat (`keepsItsChat`): it holds something of yours (a recording, a
/// file's question) that goes where it was meant to.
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
            else if (o.visible && !o.keepsItsChat) o.close()
        }
    }
    each(host.resources, false)
    each(host.morePopups, true)
}
