// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A view that goes with the keyboard in it (TASK-0857): a banner closed, a
// request answered, a pane shut by its own button. Qt leaves the focus on the
// hidden button, where nothing shows it and Enter would press it again; a web
// page goes on from where the button was. The view says
//     onVisibleChanged: if (!visible) Qt.callLater(() => FocusOnward.leave(view, view.Window.activeFocusItem))
// (called later, so that whoever closes the view may put the focus first).
// `node --test desktop/tests/focus_onward.test.mjs`.

import { within } from "./focus_within.mjs";

/// The focus from inside `view` to the first Tab stop after it (nothing, if
/// it isn't in there or there is no other).
export function leave(view, focused) {
    if (!focused || !within(focused, view)) return;
    // (A Tab chain always comes round; a view has far fewer stops than this.)
    let it = focused;
    for (let i = 0; i < 1000; i++) {
        it = it.nextItemInFocusChain(true);
        if (!it || it === focused) return;
        // (From a hidden item Qt answers with what holds the view, no stop at all.)
        if (it.activeFocusOnTab && !within(it, view)) {
            it.forceActiveFocus(Qt.TabFocusReason);
            return;
        }
    }
}
