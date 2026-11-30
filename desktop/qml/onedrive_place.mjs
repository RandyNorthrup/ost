// Which OneDrive view the backend is serving (TASK-0402). The backend loads
// one OneDrive place at a time, and its reloads (after an upload, a delete
// or a column filter) go to the place asked for last, so the views (the
// main window's and OneDrive's own window) keep track of who asked last.
// QML loads an ECMAScript module once per engine, so every OneDriveView
// shares this state. Tested by desktop/tests/onedrive_layout.test.mjs.

let next = 0;
let last = 0;

/// A token for a new view.
export function newToken() {
    next += 1;
    return next;
}

/// `token`'s view has just asked the backend for its place.
export function asked(token) {
    last = token;
}

/// The token of the view that asked last (0: none yet).
export function owner() {
    return last;
}

/// Whether two lists of column filters ([{field, values, labels}]) filter
/// the same way (order and labels aside): an answer for a view's place is
/// its own only with the filters it asked for.
export function sameFilters(a, b) {
    const key = list => (list || []).map(f => f.field + "=" + (f.values || []).join("|")).sort().join(";");
    return key(a) === key(b);
}
