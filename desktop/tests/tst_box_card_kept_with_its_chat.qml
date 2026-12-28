// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/box_card.mjs" as BoxCard

// An app's card in the compose box is its chat's (TASK-0956), as its files
// are (TASK-0978): a poll picked in one chat leaves with the box when
// another chat opens (Conversation's leaveBox: BoxCard.leave into
// KeptBoxes), so the next chat's Send has no card to send, and is back
// when you return (arriveBox); it goes with what's kept on sign-out and
// with a chat you leave or delete. A link's preview and card go too. An
// app added from "+" opens only in the chat it was added from. A link's
// card comes only into the box of the chat it was asked in (TASK-1068). A
// real ComposeBox; fake chat, session and app backends, RichText's stand-in
// exporting `doc`. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800; height: 600

    Ost.Theme { id: theme }
    Component.onCompleted: { Backends.chat = chatBackend; Backends.appHost = appHostBackend }
    QtObject {
        id: chatBackend
        property string currentChatId: ""
        signal urlPreviewFetched(string url, string json)
        signal appLinkCardFetched(string url, string chatId, string json)
        property var asked: []
        function fetchLinkPreview(url, chat) { asked = asked.concat([["preview", url, chat]]) }
        function appLinkAction(op, url, chat, arg) { asked = asked.concat([[op, url, chat, arg]]) }
        function editorClose() {}
        function editorSetText() {}
    }
    QtObject {
        id: appHostBackend
        signal composeAppReply(string id, string json)
        property var asked: []
        function composeAppRequest(kind, id, json) { asked = asked.concat([kind]) }
    }
    QtObject {
        id: fakeChats
        signal chatLeft(string chat)
        signal chatRemoved(string chat)
    }
    QtObject {
        id: fakeSession
        property string userMri: "8:orgid:00000000-0000-0000-0000-0000000000a1"
        property string userName: "OST Test 1"
    }
    Ost.ComposeBox {
        id: box
        width: 600
    }
    Ost.KeptBoxes {
        id: kept
        chats: fakeChats
        session: fakeSession
    }

    readonly property string a: "19:ost-card-a@thread.v2"
    readonly property string b: "19:ost-card-b@thread.v2"
    readonly property var poll: ({ url: "", app_id: "polls", app_name: "Polls", app_icon: "", content_type: "application/vnd.microsoft.card.adaptive",
                                   content: { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Lunch?" }] }, anonymous: false, fromApp: true })

    // The app's sign-in window, without its web page.
    Component {
        id: fakeWindow
        QtObject {
            property string url
            property var validDomains
            signal finished(bool ok, string result)
            function show() {}
        }
    }
    readonly property string link: "https://links.example.com/item/1"
    function cardOf(name, permission) {
        return JSON.stringify({ url: root.link, app_id: "links", app_name: name, permission: permission || "",
                                auth_url: permission === "auth" ? "https://links.example.com/signin" : "", valid_domains: ["links.example.com"] })
    }

    // Conversation's leaveBox and arriveBox, as far as the card goes.
    function leaveBox(chat) {
        const k = { files: [], card: BoxCard.leave(box) }
        if (k.card) kept.keep(chat, k); else kept.take(chat)
    }
    function arriveBox(chat) {
        const k = kept.take(chat)
        if (k) BoxCard.arrive(box, k.card)
    }

    TestCase {
        name: "BoxCardKeptWithItsChat"
        when: windowShown
        function init() {
            box.clear(); box.appCard = null; box.urlPreview = null; box.previewUrl = ""
            box.chatId = root.a
            fakeSession.userName = "OST Test 1"
            kept.boxes = ({})
            appHostBackend.asked = []
            box.addingApp = ""; box.pendingOpen = ""; box.composeAppsLoading = false
            box.richForTest().mockReturns = { exportHtml: () => doc }
            chatBackend.asked = []
            box.authWindow = fakeWindow
            box.lastAuthWindow = null
            box.autoPopupNext = false
        }
        // The box's text, as RichText exports it.
        property string doc: ""
        // The link typed or loaded into the box of `chat`, read by its
        // timer, its preview asked for from there.
        function linkIn(chat) {
            chatBackend.asked = []
            doc = "<p><a href=\"" + root.link + "\">the link</a></p>"
            box.setHtml(doc)
            tryCompare(chatBackend, "asked", [["preview", root.link, chat]])
            compare(box.previewUrl, root.link)
        }
        function switchTo(chat) {
            const from = box.chatId
            root.leaveBox(from); box.chatId = chat; root.arriveBox(chat)
        }
        // Signed in, Show Preview (showPreview needs the card it's on).
        function pressShowPreview() {
            chatBackend.appLinkCardFetched(root.link, box.chatId, root.cardOf("Links", "install"))
            compare(box.appCard.permission, "install")
            chatBackend.asked = []
            box.showPreview()
            compare(chatBackend.asked, [["install", root.link, box.chatId, "links"]])
        }

        function test_a_links_card_comes_only_into_its_own_chats_box() {
            linkIn(root.a)
            switchTo(root.b)
            // B's box has the same link, asked for on its own.
            linkIn(root.b)
            chatBackend.appLinkCardFetched(root.link, root.a, root.cardOf("asked in A"))
            compare(box.appCard, null, "A's answer isn't B's")
            compare(box.appCardForSend(), "", "nor does it go with B's Send")
            chatBackend.appLinkCardFetched(root.link, root.b, root.cardOf("asked in B"))
            compare(box.appCard.app_name, "asked in B")
            compare(JSON.parse(box.appCardForSend()).app_name, "asked in B")
            chatBackend.appLinkCardFetched(root.link, root.a, root.cardOf("asked in A"))
            compare(box.appCard.app_name, "asked in B", "nor over B's own")
            // Another link's answer from this chat is dropped as before.
            chatBackend.appLinkCardFetched(root.link + "2", root.b, root.cardOf("another link's"))
            compare(box.appCard.app_name, "asked in B")
        }

        function test_show_preview_opens_its_sign_in_only_for_the_link_it_was_pressed_on() {
            linkIn(root.a)
            pressShowPreview()
            chatBackend.appLinkCardFetched(root.link, root.a, root.cardOf("Links", "auth"))
            verify(box.lastAuthWindow, "pressed here: opened by itself")
            box.lastAuthWindow = null
            pressShowPreview()
            switchTo(root.b)
            linkIn(root.b)
            chatBackend.appLinkCardFetched(root.link, root.a, root.cardOf("Links", "auth"))
            chatBackend.appLinkCardFetched(root.link, root.b, root.cardOf("Links", "auth"))
            compare(box.appCard.permission, "auth", "B's own card, with its Sign in button")
            compare(box.lastAuthWindow, null, "nobody pressed Show Preview in B")
        }

        function test_a_sign_in_asks_the_link_again_from_the_chat_it_was_opened_in() {
            linkIn(root.a)
            chatBackend.appLinkCardFetched(root.link, root.a, root.cardOf("Links", "auth"))
            box.openAppAuth(box.appCard.auth_url, box.appCard.valid_domains)
            const w = box.lastAuthWindow
            compare(w.url, "https://links.example.com/signin")
            switchTo(root.b)
            doc = ""
            chatBackend.asked = []
            w.finished(true, "signed-in-result")
            compare(chatBackend.asked, [["requery", root.link, root.a, "signed-in-result"]])
        }

        function test_a_poll_stays_with_its_chat() {
            box.appCard = root.poll
            verify(box.appCardForSend() !== "", "the poll goes with a Send in its chat")
            root.leaveBox(root.a); box.chatId = root.b; root.arriveBox(root.b)
            compare(box.appCard, null)
            compare(box.appCardForSend(), "", "not with the next chat's Send")
            root.leaveBox(root.b); box.chatId = root.a; root.arriveBox(root.a)
            compare(box.appCard.app_id, "polls")
            verify(box.appCardForSend() !== "")
            compare(kept.boxes, ({}))
        }

        function test_a_kept_poll_goes_on_sign_out_and_with_its_chat() {
            box.appCard = root.poll
            root.leaveBox(root.a); box.chatId = root.b; root.arriveBox(root.b)
            fakeSession.userName = ""
            root.leaveBox(root.b); box.chatId = root.a; root.arriveBox(root.a)
            compare(box.appCard, null, "gone on sign-out")
            fakeSession.userName = "OST Test 1"
            box.appCard = root.poll
            root.leaveBox(root.a); box.chatId = root.b; root.arriveBox(root.b)
            fakeChats.chatRemoved(root.a)
            root.leaveBox(root.b); box.chatId = root.a; root.arriveBox(root.a)
            compare(box.appCard, null, "gone with its chat")
        }

        function test_a_links_preview_and_card_go_with_the_box() {
            box.previewUrl = "https://example.com/x"
            box.urlPreview = { url: "https://example.com/x", title: "X" }
            box.appCard = { url: "https://example.com/x", app_id: "links" }
            root.leaveBox(root.a); box.chatId = root.b; root.arriveBox(root.b)
            compare([box.urlPreview, box.appCard, box.previewUrl], [null, null, ""])
            compare(kept.boxes, ({}), "a link's card isn't kept")
        }

        function test_an_added_app_opens_only_in_the_chat_it_was_added_from() {
            box.addSuggestedApp({ id: "polls" }, null)
            box.chatId = root.b
            appHostBackend.composeAppReply("compose-apps-add", "{}")
            appHostBackend.composeAppReply("compose-apps", JSON.stringify({ apps: [{ id: "polls", commands: [] }] }))
            verify(appHostBackend.asked.indexOf("usage") < 0, JSON.stringify(appHostBackend.asked))
            // From the same chat: it opens.
            box.chatId = root.a
            appHostBackend.asked = []
            box.addSuggestedApp({ id: "polls" }, null)
            appHostBackend.composeAppReply("compose-apps-add", "{}")
            appHostBackend.composeAppReply("compose-apps", JSON.stringify({ apps: [{ id: "polls", commands: [] }] }))
            verify(appHostBackend.asked.indexOf("usage") >= 0, JSON.stringify(appHostBackend.asked))
        }
    }
}
