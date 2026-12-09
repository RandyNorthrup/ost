// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Request ids for backend calls answered by a shared signal
// (composeAppReply): one seed per QML instance (each conversation window,
// each compose app panel) and a number per request, so an instance takes
// only the answer to its own newest request, never another window's or an
// older one's (review H7d).

/// A new instance's seed: `prefix`, a random part, and ":".
export function seed(prefix) {
    return prefix + ":" + Math.floor(Math.random() * 1e9).toString(36) + Date.now().toString(36) + ":";
}

/// Whether `id` answers the request this instance waits on (`waiting`, ""
/// for none).
export function isAnswerTo(id, waiting) {
    return !!waiting && id === waiting;
}
