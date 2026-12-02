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

/// Teams' chat member search for a query (its worker's
/// searchUsersByConversation, filter `l2`; Teams 26304, TASK-0441): with
/// nothing typed every member; otherwise the members whose name, then
/// whose address, holds the query where a word starts (at the start or
/// after a non-letter, Teams' `(?:^|\P{L})(query)`: "c" finds
/// "…@scnetsolutions.com"), case and accents ignored, without repeats; at
/// most 5. `members` are {mri, name, mail}; `query` is what follows the
/// "@" (its first no-break space a space).
export const CHAT_MEMBERS_MAX = 5;
export function chatMembers(members, query) {
    const q = String(query || "").replace(" ", " ");
    let out = members || [];
    if (q) {
        const byName = out.filter(m => m && m.name && atWordStart(deburr(m.name), deburr(q)));
        const byMail = out.filter(m => m && m.mail && atWordStart(String(m.mail), q));
        out = [];
        for (const m of byName.concat(byMail)) if (!out.some(o => o.mri === m.mri)) out.push(m);
    }
    return out.slice(0, CHAT_MEMBERS_MAX);
}

/// Whether `q` is in `text` at its start or right after a non-letter.
export function atWordStart(text, q) {
    const t = String(text).toLowerCase(), n = String(q).toLowerCase();
    if (!n) return true;
    for (let i = t.indexOf(n); i >= 0; i = t.indexOf(n, i + 1))
        if (i === 0 || !isLetter(t.charAt(i - 1))) return true;
    return false;
}

function isLetter(c) {
    return c.toLowerCase() !== c.toUpperCase()
        || /[ªºƻǀ-ǃʔא-תؠ-يก-ะぁ-ゖァ-ヺ㐀-䶿一-鿿가-힣]/.test(c);
}

/// Letters without their accents (lodash's deburr, as Teams uses it).
function deburr(s) {
    const v = String(s);
    return (typeof v.normalize === "function" ? v.normalize("NFD") : v).replace(/[̀-ͯ]/g, "")
        .replace(/Æ/g, "Ae").replace(/æ/g, "ae").replace(/Ø/g, "O").replace(/ø/g, "o")
        .replace(/ß/g, "ss").replace(/Đ/g, "D").replace(/đ/g, "d").replace(/Ł/g, "L").replace(/ł/g, "l");
}
