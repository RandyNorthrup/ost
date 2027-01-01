// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// An event's people (EventsView's form, EventPeoplePicker). The classic
// webinar and town hall form picks presenters from your organization and
// external ones in two fields (TASK-0831).
// desktop/tests/event_people.test.mjs runs it under Node.

/// Whether `p` ({userType, tenantId}) is a guest of your organization
/// `tenant`, or in another one.
export function isExternal(p, tenant) {
    return p.userType === "Guest" || (!!p.tenantId && !!tenant && p.tenantId !== tenant);
}

/// The matches a picker offers: all of them, or only those `from` "org" or
/// "outside".
export function offered(people, from, tenant) {
    return from ? people.filter(p => isExternal(p, tenant) === (from === "outside")) : people;
}
