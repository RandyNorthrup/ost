// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// TASK-1366: as another chat opens, the header's avatar gets the next
// person's id a moment before their name (or the other way round). It asks
// for their picture once, under their own name; never under the last
// person's, whose initials the service would draw on it. A picture OST has
// kept shows at once, and one an earlier OST kept under the last person's
// name goes as soon as the right name is there. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400
    height: 300

    // What Avatar reads from Main.qml's context and Backends.core.
    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    readonly property string ann: "8:orgid:4287e791-1b98-4963-8b94-281c50472683"
    readonly property string bo: "8:orgid:5d0c1f7e-6a52-4f0e-9c1d-7f3f1f0f9b11"
    // The open chat, as the header has it: two properties, two changes.
    property string chatId: ann
    property string chatName: "Ann Lee"
    Component { id: headerC; Ost.Avatar { size: 32; photoId: root.chatId; name: root.chatName } }

    TestCase {
        name: "AvatarPersonChange"
        when: windowShown

        // The pictures asked of the service: [id, name] each.
        function asked() { return backend.mockCalls.filter(c => c[0] === "photoFor").map(c => [c[1], c[2]]) }
        function open(id, name) { root.chatId = id; root.chatName = name }
        // The header in Ann's chat, its picture there, nothing asked yet.
        // `kept`: what OST has kept, by id then name ("" for by id alone).
        function header(kept) {
            open(root.ann, "Ann Lee")
            const at = (id, name) => (kept[id] || {})[name] || ""
            backend.mockReturns = ({ photoKept: at, photoFor: at, photoAbsent: false })
            const a = createTemporaryObject(headerC, root)
            verify(a)
            wait(0)
            backend.mockCalls = []
            return a
        }
        function pictures(more) {
            const k = {}
            k[root.ann] = { "Ann Lee": "file:///kept/ann.png#1" }
            for (const id in more || {}) k[id] = Object.assign(k[id] || {}, more[id])
            return k
        }
        function boHas(names) { const k = {}; k[root.bo] = names; return pictures(k) }

        function test_an_avatar_asks_once_as_it_is_made() {
            open(root.ann, "Ann Lee")
            backend.mockReturns = ({})
            backend.mockCalls = []
            const a = createTemporaryObject(headerC, root)
            // (at once: a kept picture is on the first frame)
            compare(asked(), [[root.ann, "Ann Lee"]])
            wait(0)
            compare(asked(), [[root.ann, "Ann Lee"]])
            compare(a.shows, "initials")
        }

        function test_the_next_person_is_asked_for_once_by_their_own_name_data() {
            return [{ tag: "id first", idFirst: true }, { tag: "name first", idFirst: false }]
        }
        function test_the_next_person_is_asked_for_once_by_their_own_name(data) {
            const a = header(pictures())
            compare(a.photo, "file:///kept/ann.png#1")
            if (data.idFirst) { root.chatId = root.bo; root.chatName = "Bo Ek" }
            else { root.chatName = "Bo Ek"; root.chatId = root.bo }
            // (Ann's picture isn't Bo's, whatever is still to come)
            compare(a.photo, "")
            compare(a.shows, "initials")
            tryVerify(() => asked().length > 0, 1000, "asked for")
            wait(20)
            compare(asked(), [[root.bo, "Bo Ek"]])
            // it lands
            backend.mockReturns = ({ photoFor: (id, name) => id === root.bo && name === "Bo Ek" ? "file:///kept/bo.png#1" : "" })
            backend.photoReady(root.bo)
            compare(a.photo, "file:///kept/bo.png#1")
        }

        function test_a_kept_picture_shows_with_the_change() {
            const a = header(boHas({ "Bo Ek": "file:///kept/bo.png#1" }))
            const seen = []
            open(root.bo, "Bo Ek")
            // (before any event is handled, so before a frame is drawn)
            compare(a.photo, "file:///kept/bo.png#1")
            a.photoChanged.connect(() => seen.push(a.photo))
            tryVerify(() => asked().length > 0, 1000, "asked for")
            compare(asked(), [[root.bo, "Bo Ek"]])
            compare(seen, [])
        }

        // An earlier OST kept Bo's circle with Ann's initials under her name.
        // Bo's own isn't kept and can't be fetched: his initials, by OST.
        function test_a_picture_kept_under_the_last_name_goes() {
            const a = header(boHas({ "Ann Lee": "file:///kept/bo-as-al.png#1" }))
            open(root.bo, "Bo Ek")
            compare(a.photo, "")
            compare(a.shows, "initials")
            tryVerify(() => asked().length > 0, 1000, "asked for")
            wait(20)
            compare(asked(), [[root.bo, "Bo Ek"]])
            compare(a.photo, "")
            compare(a.shows, "initials")
        }

        // TASK-0853, as it was: a profile card opens with the person's id and
        // has the name a moment later; their picture found by id alone stays
        // until the one by name is there.
        function test_a_picture_found_by_id_alone_stays_as_the_name_comes() {
            const a = header(boHas({ "": "file:///kept/bo-any.png#1" }))
            open(root.bo, "")
            compare(a.photo, "file:///kept/bo-any.png#1")
            root.chatName = "Bo Ek"
            compare(a.photo, "file:///kept/bo-any.png#1")
            tryVerify(() => asked().length > 0, 1000, "asked for")
            wait(20)
            compare(asked(), [[root.bo, "Bo Ek"]])
            compare(a.photo, "file:///kept/bo-any.png#1")
        }

        // And the same person by a fuller name keeps their picture.
        function test_a_fuller_name_keeps_the_picture_until_the_new_one() {
            const a = header(pictures())
            root.chatName = "Ann Lee (Guest)"
            compare(a.photo, "file:///kept/ann.png#1")
            tryVerify(() => asked().length > 0, 1000, "asked for")
            wait(20)
            compare(asked(), [[root.ann, "Ann Lee (Guest)"]])
            compare(a.photo, "file:///kept/ann.png#1")
            // (known to have none: OST's initials)
            backend.mockReturns = ({ photoAbsent: true })
            backend.photoReady(root.ann)
            compare(a.photo, "")
        }

        function test_a_chat_without_a_person_shows_no_picture() {
            const a = header(pictures())
            open("", "Notes")
            compare(a.photo, "")
            wait(20)
            compare(asked(), [])
            compare(a.shows, "initials")
        }
    }
}
