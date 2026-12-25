// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

.pragma library
// A Repeater's rows kept by message id (TASK-0918), as Conversation keeps its
// rows (rowStore, TASK-0457): plain functions, so
// desktop/tests/keyed_rows.test.mjs can run them under Node.
//
// A thread window's replies (PostThread.qml) and the channel window's posts
// (ChannelPosts.qml) were a plain array as the Repeater's model: every change
// to it (a new reply, a reaction, the scheduled list read again) made every
// delegate again, and a message being edited came back as it was sent, what
// was typed in its edit lost. Here the model is a ListModel of
// { rowKey, rowRev } changed in place: a row that stays keeps its delegate
// (and an edit open in it), a changed row's rowRev goes up so its delegate
// reads its message again from `store` (a Map of key to message), and only
// rows that came or went are added or removed.

/// Each row's key: its message's id; a repeated id numbered ("id#2"), so
/// keys stay unique.
function keysOf(rows) {
    const seen = {};
    return rows.map(m => {
        const k = String(m && m.id !== undefined && m.id !== null ? m.id : "");
        seen[k] = (seen[k] || 0) + 1;
        return seen[k] > 1 ? k + "#" + seen[k] : k;
    });
}

/// Bring `model` (a ListModel of { rowKey, rowRev }) and `store` in step
/// with `rows`. `state` keeps the last call's keys and rows (as JSON) and
/// `scope`: rows of another scope (another thread or channel) start afresh.
/// Returns { fresh, added, changed, removed }.
function sync(model, store, state, rows, scope) {
    const next = rows || [];
    const keys = keysOf(next);
    const json = next.map(m => JSON.stringify(m));
    const oldKeys = (state.keys || []).slice(), oldJson = (state.json || []).slice();
    let fresh = state.scope !== scope || oldKeys.length === 0 || next.length === 0;
    let added = 0, changed = 0, removed = 0;
    if (!fresh) {
        // Rows that went; then the ones left must still be in order.
        const want = {};
        keys.forEach((k, i) => { want[k] = i; });
        for (let i = oldKeys.length - 1; i >= 0; i--) {
            if (want[oldKeys[i]] === undefined) {
                model.remove(i);
                store.delete(oldKeys[i]);
                oldKeys.splice(i, 1);
                oldJson.splice(i, 1);
                removed++;
            }
        }
        for (let i = 1; i < oldKeys.length && !fresh; i++) fresh = want[oldKeys[i]] < want[oldKeys[i - 1]];
    }
    if (fresh) {
        removed += model.count;
        model.clear();
        store.clear();
        keys.forEach((k, i) => store.set(k, next[i]));
        model.append(keys.map(k => ({ rowKey: k, rowRev: 0 })));
        added = keys.length;
    } else {
        for (let i = 0; i < next.length; i++) {
            if (i < oldKeys.length && oldKeys[i] === keys[i]) {
                if (oldJson[i] === json[i]) continue;
                store.set(keys[i], next[i]);
                model.setProperty(i, "rowRev", model.get(i).rowRev + 1);
                changed++;
            } else {
                store.set(keys[i], next[i]);
                model.insert(i, { rowKey: keys[i], rowRev: 0 });
                oldKeys.splice(i, 0, keys[i]);
                oldJson.splice(i, 0, json[i]);
                added++;
            }
        }
    }
    state.keys = keys;
    state.json = json;
    state.scope = scope;
    return { fresh: fresh, added: added, changed: changed, removed: removed };
}
