// Teams 26304's rule for an @ query, shared by the compose box and the
// status-note editor: both are Teams' compose editor with the same
// AtMentionsExtension (TASK-0430, TASK-0437). Tested by
// desktop/tests/mention_query.test.mjs.
//
// - An "@" at a word start (after the line start or a space, maybe behind
//   punctuation such as "(": the extension's atMentionRegex) starts a query
//   while it is within the last 4 words before the caret (prevWordLookup).
// - While the picker is open, the query follows what is typed, any length.
// - The compose box's add-people mode goes off once "@" and the query are
//   over 12 characters or hold more than 2 space-separated parts
//   (maxAddPeopleSearchQueryLength, maxAddPeopleSearchQuerySpacesNumber)
//   while only the fixed rows match. The status-note editor has no
//   add-people mode (isAddPeopleModeAtMentionsEnabled false, and its
//   editor sets neither limit).

export const LOOKUP_WORDS = 4;
export const ADD_PEOPLE_MAX_LENGTH = 12;
export const ADD_PEOPLE_MAX_PARTS = 2;

/// The query before the caret: `{ at, query, following }`, or null when
/// there is none. `before` is the text before the caret; `openAt` is where
/// the open picker's "@" is (-1 while it is closed). `at` is the "@"'s
/// index in `before`, `query` what follows it, `following` whether it is
/// the open picker's query (then the 4-word limit doesn't apply).
export function find(before, openAt) {
    const text = String(before);
    const line0 = Math.max(text.lastIndexOf("\n"), text.lastIndexOf("\u2029")) + 1;
    const line = text.slice(line0);
    // The last "@" at a word start on this line.
    let at = -1;
    const start = /(?:^|\s)[-([{<>}\])"'\/\\*+=|~_:.,^]*@/g;
    for (let m = start.exec(line); m; m = start.exec(line)) at = line0 + m.index + m[0].length - 1;
    if (at < 0) return null;
    const query = text.slice(at + 1);
    const following = openAt >= 0 && at === openAt;
    if (!following && ("@" + query).trim().split(/\s+/).length > LOOKUP_WORDS) return null;
    return { at, query, following };
}

/// Whether "@" plus the query is past the add-people limits (over 12
/// characters, or more than 2 parts at spaces).
export function pastAddPeopleLimit(value) {
    const v = String(value);
    return v.length > ADD_PEOPLE_MAX_LENGTH || v.split(" ").length > ADD_PEOPLE_MAX_PARTS;
}
