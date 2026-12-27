// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls
import QtTest
import com.ost.desktop
import "../qml" as Ost

// JoinTeamPage.qml's "Join a team with a code" card (TASK-0792): a code
// typed and Add team pressed asks to join; when Teams accepts it the field
// empties and the page goes to the joined team (joined); a private team's
// code (its owners must approve) opens Teams' join dialog
// (JoinTeamDialog.qml, TASK-0797), which shows the team and asks its owners
// only once Join is pressed; and when Teams refuses the code its dialog
// says so and the code stays to correct. Real key and mouse events,
// offscreen (tools/ci/qml-tests.sh).
Item {
    // The views read their backends through the Backends registry
    // (TASK-0846): its members are these stand-ins.
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    id: root
    width: 1200
    height: 800

    // What JoinTeamPage reads from Main.qml's context: the theme, and the
    // backends' stand-ins (TASK-0818), which record each call.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }

    Ost.JoinTeamPage { id: page; anchors.fill: parent }
    SignalSpy { id: joined; target: page; signalName: "joined" }

    TestCase {
        name: "JoinTeamByCode"
        when: windowShown

        function find(item, test) {
            if (test(item))
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], test)
                if (found)
                    return found
            }
            return null
        }
        function codeField() {
            return find(page, it => it.cursorPosition !== undefined && it.Accessible.name === qsTr("Enter join code."))
        }
        function addTeam() {
            return find(page, it => it.text === qsTr("Add team") && it.clicked !== undefined)
        }
        // Types the code and presses Add team, as a person would.
        function ask(code) {
            const field = codeField()
            verify(field, "the code field")
            mouseClick(field)
            for (const c of code)
                keyClick(c)
            compare(field.text, code)
            const button = addTeam()
            verify(button && button.enabled, "Add team, enabled once there's a code")
            mouseClick(button)
            const calls = chatBackend.mockCalls.filter(c => c[0] === "channelAction")
            compare(calls.length, 1)
            compare(calls[0][1], "team-join-code")
            compare(JSON.parse(calls[0][4]).code, code)
            verify(page.codeBusy, "busy while Teams answers")
            return field
        }
        function answer(reply) {
            chatBackend.channelActionResult = JSON.stringify(Object.assign({ op: "team-join-code" }, reply))
        }
        function shown(text) {
            return !!find(root.Overlay.overlay, it => it.visible && it.text === text)
        }
        function errorShown() {
            return shown(qsTr("Couldn't join this team with that code. Double-check the code or try another one."))
        }

        function init() {
            const close = inDialog("joinTeamClose")
            if (close)
                mouseClick(close)
            chatBackend.mockCalls = []
            chatBackend.channelActionResult = ""
            joined.clear()
            const field = codeField()
            if (field)
                field.text = ""
        }

        function test_accepted() {
            const field = ask("ab3cd7x")
            answer({ ok: true, data: { siteInfo: { groupId: "group-1" }, skypeThreadId: "19:general@thread.tacv2" } })
            compare(joined.count, 1, "the page goes to the joined team")
            compare(joined.signalArguments[0][0], "group-1")
            compare(joined.signalArguments[0][1], "19:general@thread.tacv2")
            compare(field.text, "", "the code field empties")
            verify(!page.codeBusy)
            verify(!errorShown())
        }

        // A private team's code opens Teams' join dialog, which looks the
        // team up: what it asked the service, in order.
        function sent(op) {
            return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === op).map(c => JSON.parse(c[4]))
        }
        function inDialog(name) {
            const it = find(root.Overlay.overlay, i => i.objectName === name)
            return it && it.visible ? it : null
        }
        // A click once the dialog has its place: an answer changes its
        // lines, and they are placed, and the dialog with them, as the
        // window polishes.
        function click(item) {
            verify(waitForPolish(root.Window.window, 2000))
            mouseClick(item)
        }
        function preview(groupId) {
            const field = ask("ab3cd7x")
            answer({ ok: true, data: { isTeamOwnerApprovalRequired: true, displayName: "OST TEST private", accessType: "Private",
                                       skypeThreadId: "19:priv@thread.tacv2", siteInfo: groupId ? { groupId: groupId } : null } })
            verify(!page.codeBusy)
            verify(!errorShown(), "not the generic failure")
            compare(field.text, "", "the field empties, as in Teams")
            compare(joined.count, 0, "nothing to open until an owner approves")
        }
        function team(extra) {
            return Object.assign({ group_id: "group-2", name: "OST TEST private", description: "Ask first", private: true, members: 4, status: "NotJoined", dynamic: false }, extra || {})
        }
        function info(reply) {
            chatBackend.channelActionResult = JSON.stringify(Object.assign({ op: "team-join-info", groupId: "group-2" }, reply))
        }
        function joinAnswer(ok, groupId) {
            chatBackend.channelActionResult = JSON.stringify({ op: "team-join", groupId: groupId || "group-2", ok: ok, data: { groupId: groupId || "group-2", reply: {} } })
        }

        function test_a_private_team_is_shown_before_anything_is_asked() {
            preview("group-2")
            compare(sent("team-join-info"), [{ groupId: "group-2" }], "the team is looked up")
            verify(inDialog("joinTeamLooking"), "Looking for the team")
            verify(!inDialog("joinTeamJoin"), "no Join before the team is there")
            // (An answer about another team is nothing here.)
            chatBackend.channelActionResult = JSON.stringify({ op: "team-join-info", groupId: "group-9", ok: true, data: team({ name: "Another" }) })
            verify(inDialog("joinTeamLooking"))
            info({ ok: true, data: team() })
            compare(inDialog("joinTeamName").text, "OST TEST private")
            compare(inDialog("joinTeamPicture").photoId, "team:group-2")
            compare(inDialog("joinTeamMembers").text, "4 members")
            compare(inDialog("joinTeamAccess").text, "Private")
            verify(inDialog("joinTeamLock"), "the lock")
            compare(inDialog("joinTeamDescription").text, "Ask first")
            const join = inDialog("joinTeamJoin")
            compare(join.label, "Join")
            compare(sent("team-join"), [], "nobody is asked before Join")
            click(join)
            compare(sent("team-join"), [{ groupId: "group-2" }])
            compare(join.label, "Loading")
            click(join)
            compare(sent("team-join").length, 1, "asked once")
            joinAnswer(true)
            compare(join.label, "Request sent")
            click(join)
            compare(sent("team-join").length, 1, "and not again")
            compare(joined.count, 0, "an owner decides")
        }
        function test_closed_without_join_asks_nobody() {
            preview("group-2")
            info({ ok: true, data: team() })
            click(inDialog("joinTeamClose"))
            tryVerify(() => !inDialog("joinTeamName"), 1000, "Close closes it")
            preview2()
            keyClick(Qt.Key_Escape)
            tryVerify(() => !inDialog("joinTeamName"), 1000, "Escape closes it")
            compare(sent("team-join"), [])
        }
        function preview2() {
            chatBackend.mockCalls = []
            chatBackend.channelActionResult = ""
            preview("group-2")
            info({ ok: true, data: team() })
            verify(inDialog("joinTeamName"))
        }
        function test_a_refused_request_can_be_made_again() {
            preview("group-2")
            info({ ok: true, data: team() })
            const join = inDialog("joinTeamJoin")
            click(join)
            joinAnswer(false, "group-9")
            compare(join.label, "Loading", "another team's refusal isn't this one's")
            joinAnswer(false)
            compare(join.label, "Join", "Join again, as in Teams")
            join.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(sent("team-join").length, 2, "asked again, by the keyboard")
            joinAnswer(true)
            compare(join.label, "Request sent")
        }
        function test_a_team_that_cant_be_found_data() {
            return [{ tag: "refused", group: "group-2" }, { tag: "no group id", group: "" }]
        }
        function test_a_team_that_cant_be_found(d) {
            preview(d.group)
            compare(sent("team-join-info").length, d.group ? 1 : 0, "no id, no question")
            if (d.group) info({ ok: false, error: "404" })
            verify(inDialog("joinTeamFailed"), "Hmmm... can't find that team")
            verify(!inDialog("joinTeamJoin") && !inDialog("joinTeamLooking"))
        }
        function test_what_the_team_says_decides_the_button() {
            preview("group-2")
            info({ ok: true, data: team({ status: "Pending" }) })
            compare(inDialog("joinTeamJoin").label, "Request sent", "asked before")
            click(inDialog("joinTeamClose"))
            chatBackend.mockCalls = []
            preview("group-2")
            info({ ok: true, data: team({ dynamic: true, description: "" }) })
            verify(!inDialog("joinTeamJoin"), "a rule decides its members: no Join")
            verify(inDialog("joinTeamDynamic"))
            verify(!inDialog("joinTeamDescription"))
            click(inDialog("joinTeamClose"))
            chatBackend.mockCalls = []
            preview("group-2")
            info({ ok: true, data: team({ status: "Joined" }) })
            compare(joined.count, 1, "in it already: go there")
            compare(joined.signalArguments[0][0], "group-2")
            compare(joined.signalArguments[0][1], "19:priv@thread.tacv2")
            verify(!inDialog("joinTeamName"))
        }
        // A team that is public after all lets you in: Join goes there.
        function test_join_goes_to_a_public_team() {
            preview("group-2")
            info({ ok: true, data: team({ private: false }) })
            compare(inDialog("joinTeamAccess").text, "Public")
            verify(!inDialog("joinTeamLock"))
            click(inDialog("joinTeamJoin"))
            compare(joined.count, 0, "not before the service's answer")
            joinAnswer(true)
            compare(joined.count, 1)
            compare(joined.signalArguments[0][1], "19:priv@thread.tacv2")
            verify(!inDialog("joinTeamName"), "the dialog closes")
        }
        // The gallery's own Join: an answer names its team, so a refusal
        // puts back that team's card only.
        function test_a_gallery_refusal_is_its_own_teams() {
            page.suggested = [team({ group_id: "g-a", private: false }), team({ group_id: "g-b" })]
            page.join(page.suggested[0]); page.join(page.suggested[1])
            joinAnswer(false, "g-b")
            compare(page.joinState["g-a"], "Joining")
            compare(page.joinState["g-b"], "NotJoined")
            joinAnswer(true, "g-a")
            compare(page.joinState["g-a"], "Joined")
            compare(joined.count, 1)
            compare(joined.signalArguments[0][0], "g-a")
            page.suggested = []; page.joinState = ({})
        }

        function test_refused() {
            const field = ask("zz00000")
            answer({ ok: false, error: "Not found" })
            compare(joined.count, 0)
            tryVerify(() => errorShown(), 1000, "Teams' unable-to-join dialog")
            compare(field.text, "zz00000", "the code stays to correct")
            verify(!page.codeBusy)
            const ok = find(root.Overlay.overlay, it => it.visible && it.text === qsTr("OK") && it.clicked !== undefined)
            verify(ok, "the dialog's OK")
            mouseClick(ok)
            tryVerify(() => !errorShown(), 1000, "OK closes the dialog")
        }
    }
}
