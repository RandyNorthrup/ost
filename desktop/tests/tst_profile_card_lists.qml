// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The profile card's lists (ProfileCard.qml, TASK-0782), which read their
// backend through the registry: a work card's contact rows (one opens its
// address, one is copied), the people under its Organization, and the org
// chart's managers, reports and "also works with".
Item {
    id: top
    width: 900
    height: 1000

    readonly property string who: "8:orgid:11111111-1111-4111-8111-111111111111"
    readonly property var ann: ({ for: who, id: "11111111-1111-4111-8111-111111111111", displayName: "Ann Lee", mail: "ann@one.example", userPrincipalName: "ann@one.example",
        businessPhones: ["+18055550100"], mobilePhone: "+18055550101", jobTitle: "Engineer", officeLocation: "B2", presence: { availability: "Available" },
        manager: { name: "Max Orr", mri: "8:orgid:max" }, reports: [{ name: "Ray Fox", mri: "8:orgid:ray" }, { name: "Sue Kim", mri: "8:orgid:sue" }] })

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d" }) }) }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }
    Loader { id: made; active: false; sourceComponent: Ost.ProfileCard {} }
    readonly property Ost.ProfileCard card: made.item as Ost.ProfileCard

    TestCase {
        name: "ProfileCardLists"
        when: windowShown

        // (Not the two QML singletons, Mri and Presence: a test's folder
        // import has none.)
        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|ProfileCard\.qml(?![\s\S]*of object (Mri|Presence) )[\s\S]*TypeError/

        function init() {
            failOnWarning(bad)
            backend.profileCardJson = ""
            backend.mockCalls = []
        }
        function cleanup() { top.card.close() }
        function show(data) {
            top.card.request(top.who, "Ann Lee", "")
            backend.profileCardJson = JSON.stringify(data)
            tryVerify(() => top.card.opened, 2000)
            waitForRendering(top.card.contentItem)
        }
        function all(item, test, out) {
            if (!item.visible) return out
            if (test(item)) out.push(item)
            for (let i = 0; i < item.children.length; i++) all(item.children[i], test, out)
            return out
        }
        function rows() { return all(top.card.contentItem, i => i.modelData !== undefined && !!i.modelData && i.modelData.value !== undefined, []) }
        function people() { return all(top.card.contentItem, i => i.modelData !== undefined && !!i.modelData && i.modelData.name !== undefined, []).map(i => i.modelData.name) }
        function calls(fn) { return backend.mockCalls.filter(c => c[0] === fn).map(c => c[1]) }

        function test_a_work_cards_contact_rows() {
            show(top.ann)
            compare(rows().map(r => r.modelData.value), ["ann@one.example", "ann@one.example", "+18055550100"])
            const mail = rows()[0]
            compare(mail.Accessible.name, "Email: ann@one.example")
            mouseClick(mail, 60, 27)
            compare(calls("openExternal"), ["mailto:ann@one.example"])
            mouseMove(mail, mail.width - 16, 27)
            const copy = () => all(mail, i => i.Accessible.name === "Copy Email", [])[0]
            tryVerify(() => !!copy(), 2000, "Copy under the pointer")
            mouseClick(copy())
            compare(calls("copyText"), ["ann@one.example"])
            top.card.tab = "profile"
            compare(rows().map(r => r.modelData.value), ["ann@one.example", "ann@one.example", "+18055550100", "+18055550101", "Engineer", "B2"])
        }

        function test_the_people_under_organization() {
            show(top.ann)
            compare(people(), ["Ray Fox", "Sue Kim"])
            top.card.tab = "organization"
            compare(people(), ["Ray Fox", "Sue Kim"])
        }

        function test_the_org_chart() {
            show(Object.assign({}, top.ann, { org: { focus: { name: "Ann Lee", mri: top.who }, managers: [{ name: "Max Orr", mri: "8:orgid:max" }],
                directs: [{ name: "Ray Fox", mri: "8:orgid:ray" }], worksWith: [{ name: "Sue Kim", mri: "8:orgid:sue" }] } }))
            top.card.tab = "organization"
            compare(people(), ["Max Orr", "Ray Fox", "Sue Kim"])
        }
    }
}
