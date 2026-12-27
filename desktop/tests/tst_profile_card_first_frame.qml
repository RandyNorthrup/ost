// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// TASK-0853: a profile card names the person on its first frame, with
// their picture and presence, from what its opener knew (Randy: "when you
// click into a user's profile it takes a bit to load and shows a question
// mark"); the loaded card then refines it with no "?" or blank between.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 900

    // What ProfileCard and Avatar read from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
    }

    Ost.ProfileCard { id: card }

    readonly property string who: "8:orgid:4287e791-1b98-4963-8b94-281c50472683"

    TestCase {
        name: "ProfileCardFirstFrame"
        when: windowShown

        // The header's 100 px avatar, and the texts shown.
        function avatar(item) {
            if (item.photoId !== undefined && item.size === 100) return item
            for (let i = 0; i < item.children.length; i++) { const a = avatar(item.children[i]); if (a) return a }
            return null
        }
        function texts(item, out) {
            if (item.text !== undefined && item.visible && String(item.text).length) out.push(String(item.text))
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }

        function init() {
            backend.mockCalls = []
            backend.mockReturns = ({})
            backend.profileCardJson = ""
            card.close()
        }

        function test_the_opener_s_name_and_presence_are_on_the_first_frame() {
            // clicked on Ann Lee's picture (backend.requestProfile, as Main
            // hands it on): the card opens before its data loads
            card.request(root.who, "Ann Lee", "Busy")
            const a = avatar(card.contentItem)
            verify(a)
            const seen = [a.shows]
            a.showsChanged.connect(() => seen.push(a.shows))
            compare(card.displayName, "Ann Lee")
            verify(texts(card.contentItem, []).indexOf("Ann Lee") >= 0, JSON.stringify(texts(card.contentItem, [])))
            compare(a.shows, "initials")
            compare(a.presence, "Busy")
            verify(texts(a, []).indexOf("?") < 0)
            verify(backend.mockCalls.some(c => c[0] === "loadProfileCard" && c[1] === root.who))
            // the card loads: the same name, now its presence; nothing between
            backend.profileCardJson = JSON.stringify({ for: root.who, id: "4287e791-1b98-4963-8b94-281c50472683", displayName: "Ann Lee", jobTitle: "Engineer", presence: { availability: "Available" } })
            compare(card.displayName, "Ann Lee")
            compare(a.presence, "Available")
            verify(seen.indexOf("unknown") < 0 && seen.indexOf("question") < 0, JSON.stringify(seen))
            card.close()
        }

        // A sender's name clicked in a chat or a channel post: the message's
        // display name, no presence (Conversation, ChannelPosts).
        function test_a_message_sender_s_name_is_on_the_first_frame() {
            card.request(root.who, "Ann Lee", "")
            compare(card.displayName, "Ann Lee")
            const a = avatar(card.contentItem)
            compare(a.shows, "initials")
            compare(texts(a, []).filter(t => t.length <= 2), ["AL"])
            // (the session wasn't asked: the opener knew)
            wait(50)
            verify(!backend.mockCalls.some(c => c[0] === "personName"), JSON.stringify(backend.mockCalls))
            card.close()
        }

        function test_without_an_opener_the_session_s_name_is_used() {
            backend.mockReturns = ({ knownPersonName: "Bo Diaz" })
            card.request(root.who, "", "")
            compare(card.displayName, "Bo Diaz")
            const a = avatar(card.contentItem)
            compare(a.shows, "initials")
            compare(texts(a, []).filter(t => t.length <= 2), ["BD"])
            card.close()
        }

        // The name an opener hands the card is someone else's text: where
        // the card puts it in rich text (a personal account's "<name> is
        // using Teams with an account managed by an organization." line,
        // StyledText for its Learn more link) it's escaped, so markup in a
        // name shows as the characters it is, and no image is asked for
        // (qml_rich_text_allow.mjs lists that binding as reviewed).
        function test_markup_in_an_opener_s_name_shows_as_text() {
            const hostile = "<b>x</b><img src=x>"
            backend.personalAccount = true
            card.request(root.who, hostile, "")
            compare(card.displayName, hostile)
            const found = []
            const walk = it => { if (it.textFormat === Text.StyledText && String(it.text).indexOf("is using Teams") >= 0) found.push(it); for (let i = 0; i < it.children.length; i++) walk(it.children[i]) }
            walk(card.contentItem)
            compare(found.length, 1)
            const line = found[0]
            // (It shows for a work user seen from a personal account. Its
            // text is bound whatever it shows: here the Mri singleton the
            // card's tfl reads isn't registered, so the line stays hidden,
            // but its markup is what the app would render.)
            verify(line.text.indexOf("&lt;b&gt;x&lt;/b&gt;&lt;img src=x&gt;") >= 0, line.text)
            verify(line.text.indexOf("<img") < 0 && line.text.indexOf("<b>") < 0, line.text)
            // (the line's only markup is OST's own Learn more link: no
            // image element, so nothing to fetch)
            compare(line.text.split("<").length - 1, 2)
            verify(line.text.indexOf("<a href=\"https://support.microsoft.com/") >= 0)
            // rendered, the name is the characters it is: as wide as the same
            // sentence drawn as plain text
            line.visible = true
            const plain = createTemporaryQmlObject('import QtQuick; Text { textFormat: Text.PlainText; font.family: "' + line.font.family + '"; font.pixelSize: 12 }', root)
            plain.text = hostile + " is using Teams with an account managed by an organization. Learn more"
            waitForRendering(line)
            fuzzyCompare(line.contentWidth, plain.contentWidth, 2)
            // the header shows the name as plain text, exactly as given
            const header = []
            const walkH = it => { if (it.textFormat === Text.PlainText && it.text === hostile) header.push(it); for (let i = 0; i < it.children.length; i++) walkH(it.children[i]) }
            walkH(card.contentItem)
            verify(header.length >= 1, "the header names them literally")
            verify(!backend.mockCalls.some(c => c[0] === "openExternal"), JSON.stringify(backend.mockCalls))
            backend.personalAccount = false
            card.close()
        }

        // Your own card from your notes chat's header (its name "<you>
        // (You)"): your name as the loaded card has it, from the first frame.
        function test_your_own_card_is_named_without_the_you_suffix() {
            backend.userMri = root.who
            backend.userName = "OST Test 2"
            card.request(root.who, "OST Test 2 (You)", "")
            compare(card.displayName, "OST Test 2")
            verify(texts(card.contentItem, []).indexOf("OST Test 2 (You)") < 0, JSON.stringify(texts(card.contentItem, [])))
            backend.userMri = ""
            backend.userName = ""
        }

        function test_a_seed_for_someone_else_is_not_used() {
            card.show(root.who, { who: "8:orgid:00000000-0000-0000-0000-000000000001", name: "Cy Ode" })
            verify(card.displayName !== "Cy Ode")
            const a = avatar(card.contentItem)
            verify(a.shows === "unknown" || a.shows === "initials", a.shows)
            verify(texts(a, []).indexOf("?") < 0)
            card.close()
        }
    }
}
