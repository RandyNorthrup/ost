// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Every notification can be read in High contrast (TASK-1309): its card
// turned white there while its texts, its icons and the keyboard's outline
// stayed white. Each is measured as it is drawn (InkTestCase.qml), in every
// kind of notification, normal and compact; light and dark, which share one
// card, too. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 300

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }

    Component { id: bannersComponent; Ost.NotificationBanners { } }

    InkTestCase {
        name: "BannersInHighContrast"
        when: windowShown

        function cleanup() { theme.highContrast = false; theme.dark = false }

        function banner(toast, compact) {
            const b = createTemporaryObject(bannersComponent, top)
            verify(b)
            b.add(Object.assign({ id: "hc-1", title: "Lee Gu", text: "See you at the review", chatId: "19:banner@unq.gbl.spaces", messageId: "1",
                                  senderMri: "", senderName: "Lee Gu", seconds: 120, silent: true }, toast))
            b.compact = compact
            tryVerify(() => b.visible && parts(b.contentItem).length > 0, 2000, "the banner shows")
            wait(50)
            return b
        }
        function readable(b, expected, state) {
            compare(faint(b.contentItem, expected), "", state + ": every text and icon can be read")
        }

        readonly property var kinds: [
            { tag: "a message", toast: { kind: "standard", subtitle: "Design team", quickReply: true, urgent: true },
              shows: ["Lee Gu", "See you at the review", "Send a quick reply", "icon important-20-filled", "icon more-horizontal-20", "icon emoji-20", "icon dismiss-20"] },
            { tag: "an activity", toast: { kind: "standard", subtitle: "General", badge: "mention" },
              shows: ["Lee Gu", "General", "icon mention-16", "icon dismiss-20"] },
            { tag: "a team's mention", toast: { kind: "standard", badge: "team" }, shows: ["Lee Gu", "icon people-team-16-filled"] },
            { tag: "the test notification", toast: { kind: "test" }, shows: ["Lee Gu", "icon alert-20"] },
            { tag: "a meeting that started", toast: { kind: "msn", actions: [{ id: "join", label: "Join" }, { id: "message", label: "Message" }] },
              shows: ["Lee Gu", "See you at the review", "Join", "Message", "icon video-20", "icon chat-20", "icon dismiss-20"] },
            { tag: "a call", toast: { kind: "call", header: { title: "Forwarded by", name: "Megan Bowen", mri: "" } },
              shows: ["Lee Gu", "Forwarded by", "Megan Bowen", "icon video-filled", "icon call-filled-24", "icon call-end-filled", "icon dismiss-20"] }
        ]
        function kind(tag) { return kinds.find(k => k.tag === tag).toast }
        function test_every_text_and_icon_can_be_read_data() {
            const rows = []
            for (const t of themes) for (const k of kinds) for (const small of [false, true])
                rows.push({ tag: t[0] + ", " + k.tag + (small ? ", compact" : ""), dark: t[1], hc: t[2], kind: k, compact: small })
            return rows
        }
        function test_every_text_and_icon_can_be_read(row) {
            theme.dark = row.dark; theme.highContrast = row.hc
            const b = banner(row.kind.toast, row.compact)
            // (The compact card has neither the reply's box nor, with a
            // place to show, the text.)
            const shows = row.kind.shows.filter(s => !row.compact || s !== "Send a quick reply" && (s !== "See you at the review" || !row.kind.toast.subtitle))
            if (!row.compact) shows.push(b.accountLine || b.appName)
            readable(b, shows, "at rest")
        }

        // Under the mouse and while it's pressed, a button's fill changes.
        function test_a_button_under_the_mouse_can_be_read_data() {
            return themes.map(t => ({ tag: t[0], dark: t[1], hc: t[2] }))
        }
        function test_a_button_under_the_mouse_can_be_read(row) {
            theme.dark = row.dark; theme.highContrast = row.hc
            const calls = ["Accept with video", "Accept with audio", "Decline call"]
            for (const c of [[kind("a meeting that started"), ["Join", "Message"]], [kind("a call"), calls], [kind("a message"), ["More options", "Dismiss notification"]]]) {
                const b = banner(c[0], false)
                for (const name of c[1]) {
                    const it = button(b.contentItem, name)
                    mouseMove(it, it.width / 2, it.height / 2)
                    wait(20)
                    readable(b, [], name + " under the mouse")
                    // (Let go beside it: that clicks nothing.)
                    mousePress(it, it.width / 2, it.height / 2)
                    readable(b, [], name + " pressed")
                    mouseMove(b.contentItem, 1, 1)
                    mouseRelease(b.contentItem, 1, 1)
                }
                verify(b.visible, "still there")
                b.destroy()
            }
        }

        // The compact card's Reply, which shows while the card is held, and
        // what it opens; words written into the reply's box, also selected.
        function test_a_reply_can_be_read_data() { return test_a_button_under_the_mouse_can_be_read_data() }
        function test_a_reply_can_be_read(row) {
            theme.dark = row.dark; theme.highContrast = row.hc
            const b = banner(kind("a message"), true)
            mouseMove(b.contentItem, 200, 60)
            const reply = button(b.contentItem, "Reply")
            mouseMove(b.contentItem, 100, 60)
            readable(b, ["Reply", "icon arrow-reply-20"], "held")
            const img = grabImage(b.contentItem), p = reply.mapToItem(b.contentItem, 0, 0)
            if (row.hc) verify(contrast(img.pixel(Math.round(p.x), Math.round(p.y + reply.height / 2)), img.pixel(Math.round(p.x) + 4, Math.round(p.y + reply.height / 2))) >= 3, "Reply's edge is seen")
            mouseClick(reply)
            readable(b, ["See you at the review", "Send a quick reply", "icon send-20"], "replying")
            const field = find(b.contentItem, i => i.selectedText !== undefined)
            field.text = "On my way"
            readable(b, ["On my way"], "written")
            if (!row.hc) return // (light's and dark's selection is as it was, 3.7 to 1)
            field.selectAll()
            readable(b, ["On my way"], "selected")
        }

        // The card's edge, and the keyboard's outline inside it.
        function test_the_edge_and_the_outline_are_seen_data() {
            const rows = []
            for (const t of themes) for (const k of kinds) rows.push({ tag: t[0] + ", " + k.tag, dark: t[1], hc: t[2], kind: k })
            return rows
        }
        function test_the_edge_and_the_outline_are_seen(row) {
            theme.dark = row.dark; theme.highContrast = row.hc
            const b = banner(row.kind.toast, false)
            const card = find(b.contentItem, i => i.activeFocusOnTab && i.toast !== undefined), p = card.mapToItem(b.contentItem, 0, 0)
            const at = (img, x) => img.pixel(Math.round(p.x) + x, Math.round(p.y + card.height / 2))
            let img = grabImage(b.contentItem)
            // Black on a desktop that may be black too: High contrast's card
            // has an edge, the others none.
            compare(contrast(at(img, 0), at(img, 5)) >= 3, row.hc, "an edge")
            // (How it gets the keyboard is tst_banner_keys.qml's.)
            b.requestActivate()
            card.forceActiveFocus()
            tryVerify(() => card.activeFocus, 3000, "the card has the keyboard")
            img = grabImage(b.contentItem)
            verify(contrast(at(img, 1), at(img, 5)) >= 3, "the outline: " + contrast(at(img, 1), at(img, 5)).toFixed(1) + " to 1")
        }
    }
}
