// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The test harness's remote-control `js` command (HarnessTimers.qml) makes a
// throwaway object from source(expr) in its own QML context (its ids and
// context properties in scope), reads result(o.objectName) and destroys it,
// unless the expression makes something (makes(expr)).
// The expression runs once, in the object's Component.onCompleted: as a
// binding (its first form) it ran again whenever something it read changed,
// so a side effect could happen twice (TASK-0916: three chats opened twice).
// The expression sits in its own parentheses, so a comma expression is one
// value, never JSON.stringify's replacer. (The object has to be made from
// QML: made here, it would have this module's context, not the caller's.)
export function source(expr) {
    return "import QtQuick; QtObject { Component.onCompleted: { try { objectName = 'ok:' + JSON.stringify((" + expr + ")) } catch (e) { objectName = 'error:' + e } } }";
}

/// What the object's objectName says: { error, text } (text: the value as
/// JSON, or the error).
export function result(objectName) {
    const s = String(objectName || "");
    return s.startsWith("error:") ? { error: true, text: s.slice(6) } : { error: false, text: s.slice(3) };
}

/// Whether `expr` may make objects of its own. They live in the throwaway
/// object's context: destroyed with it, their functions are gone and their
/// bindings stand still (TASK-1370), so that object stays then.
export function makes(expr) {
    return /\bcreate(QmlObject|Component|Object)\b/.test(expr);
}
