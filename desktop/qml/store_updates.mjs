// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Pure state helpers for the Store header's Manage your apps update badge
// (TASK-0722): normalizing update entries, parsing backend replies, pruning
// seen marks when apps are removed or updated, and counting only updates
// unseen since Manage your apps was last opened.

function keyOf(u) {
    return u.id + "\u0000" + u.version;
}

/// Normalize a list of `{id, version}` updates into canonical lowercase-id,
/// trimmed-version entries, deduplicated and sorted.
export function normalize(list) {
    if (!Array.isArray(list)) return [];
    const seen = new Set();
    const out = [];
    for (let i = 0; i < list.length; i++) {
        const u = list[i];
        if (!u || typeof u !== "object") continue;
        const id = String(u.id || "").trim().toLowerCase();
        const version = String(u.version || "").trim();
        if (!id || !version) continue;
        const k = id + "\u0000" + version;
        if (seen.has(k)) continue;
        seen.add(k);
        out.push({ id, version });
    }
    out.sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : a.version < b.version ? -1 : a.version > b.version ? 1 : 0));
    return out;
}

/// Extract available updates from a Manage your apps `apps` list.
export function fromManageApps(apps) {
    if (!Array.isArray(apps)) return [];
    const raw = [];
    for (let i = 0; i < apps.length; i++) {
        const a = apps[i];
        if (a && a.update && a.id && a.update_version) {
            raw.push({ id: a.id, version: a.update_version });
        }
    }
    return normalize(raw);
}

/// Parse an `appUpdates` storeReply JSON string.
/// Returns `{ ok: true, account, updates, seen }` (where `seen` is `null` if
/// omitted by the reply) or `{ ok: false }` on error or malformed JSON.
export function parseReply(json) {
    let r;
    try {
        r = JSON.parse(json);
    } catch (e) {
        return { ok: false };
    }
    if (!r || typeof r !== "object" || r.error || !Array.isArray(r.updates)) {
        return { ok: false };
    }
    return {
        ok: true,
        account: String(r.account || "").trim().toLowerCase(),
        updates: normalize(r.updates),
        seen: Array.isArray(r.seen) ? normalize(r.seen) : null,
    };
}

/// Keep only seen entries still present in `current`.
export function pruneSeen(seen, current) {
    const curSet = new Set(normalize(current).map(keyOf));
    return normalize(seen).filter(u => curSet.has(keyOf(u)));
}

/// Reconcile seen entries after a successful `appUpdates` reply: use the
/// backend's persisted `replySeen` when provided, otherwise fall back to
/// `inMemorySeen`, pruned against `current`.
export function reconcileSeen(inMemorySeen, replySeen, current) {
    const base = Array.isArray(replySeen) ? replySeen : inMemorySeen;
    return pruneSeen(base, current);
}

/// How many entries in `current` are not yet in `seen`.
export function unseenCount(current, seen) {
    const seenSet = new Set(normalize(seen).map(keyOf));
    const cur = normalize(current);
    let n = 0;
    for (let i = 0; i < cur.length; i++) {
        if (!seenSet.has(keyOf(cur[i]))) n += 1;
    }
    return n;
}
