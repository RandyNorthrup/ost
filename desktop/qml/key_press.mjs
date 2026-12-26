// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A control's Enter, Return or Space (TASK-1095): it acts once a press, as
// a push button does, and only while the control is on. A held key's
// repeats do nothing (Send, Save or Remove don't happen twice), and a
// button turned off while it has the focus (after its first press) takes
// no more. desktop/tests/key_press.test.mjs runs it under Node.

/// Whether the key event `e` makes a control that is `enabled` act.
export function acts(e, enabled = true) {
    return !!e && !e.isAutoRepeat && enabled !== false;
}
