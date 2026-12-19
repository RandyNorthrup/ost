// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The account line in a banner's header, where Teams' toast names the
// account it's for: "<UPN> - <organization>", each cut to a set length with
// "..." (Teams desktop 26334.1703.5459.7547 on testpc2, 2026-12-19, OST Test
// 2: "ost-test2@scnetso... - Secure Coa..."; 26304 on 2026-12-12 the same).
// The cut is Teams' own string helper's, `s.length > max ?
// s.substring(0, max - 3) + "..." : s` (its bundle has it); the lengths, 20
// for the UPN and 13 for the organization, fit that toast (TASK-0725).
// Shared by NotificationBanners.qml and desktop/tests/banner_header.test.mjs.

export const UPN_MAX = 20;
export const ORG_MAX = 13;

/// Teams' cut: past `max` characters, the first `max - 3` and "...".
export function cut(s, max) {
    return s.length > max ? s.substring(0, max - 3) + "..." : s;
}

/// The header's account line; "" without a UPN (the header shows the app's
/// name then).
export function accountLine(upn, org) {
    if (!upn) return "";
    return org ? cut(upn, UPN_MAX) + " - " + cut(org, ORG_MAX) : cut(upn, UPN_MAX);
}
