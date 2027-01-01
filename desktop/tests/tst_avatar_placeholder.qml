// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtCore
import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// TASK-0853: an avatar never shows "?" (Randy: "it shows a question mark in
// the avatar box ... that does not happen in Windows Teams"). A known name
// draws its initials at once; no name yet (a caller's "?" included) draws the
// no-name person glyph and looks the name up; a picture in OST's cache is on
// the avatar's first frame, with no initials before it. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400
    height: 300

    // What Avatar reads from Main.qml's context and Backends.core.
    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Component { id: avatarC; Ost.Avatar { size: 64 } }
    // A picture its caller gives (Group picture's preview): bound, no id.
    property string ownPicture: "file:///tmp/ost-avatar-own-1.png"
    Component { id: ownC; Ost.Avatar { size: 64; name: "Ann Lee"; photo: root.ownPicture } }
    // A cached picture: a solid red square written to a file, as the round PNG
    // OST's cache makes of a person's picture.
    Rectangle { id: red; width: 64; height: 64; color: "#FF0000"; x: -200 }
    property string picture: ""

    TestCase {
        name: "AvatarPlaceholder"
        when: windowShown

        function texts(item, out) {
            if (item.text !== undefined && item.visible) out.push(String(item.text))
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }
        function make(props) {
            const a = createTemporaryObject(avatarC, root, props)
            verify(a)
            return a
        }

        function initTestCase() {
            let done = false
            // (named as OST's cache names a person's round picture)
            const temp = String(StandardPaths.writableLocation(StandardPaths.TempLocation)).replace("file://", "")
            red.grabToImage(r => { root.picture = temp + "/ost-avatar-test-" + Date.now() + ".round.png"; done = r.saveToFile(root.picture) })
            tryVerify(() => done, 3000, "test picture written")
        }
        function init() {
            backend.mockCalls = []
            backend.mockReturns = ({})
        }

        function test_a_known_name_draws_its_initials_at_once() {
            const a = make({ name: "Ann Lee", photoId: "8:orgid:4287e791-1b98-4963-8b94-281c50472683" })
            compare(a.shows, "initials")
            compare(texts(a, []).filter(t => t.length), ["AL"])
            // (asked for its picture by name at once)
            verify(backend.mockCalls.some(c => c[0] === "photoFor" && c[2] === "Ann Lee"), JSON.stringify(backend.mockCalls))
        }

        function test_no_name_draws_the_person_glyph_never_a_question_mark() {
            for (const name of ["", "?"]) {
                const a = make({ name: name })
                compare(a.shows, "unknown", "name " + JSON.stringify(name))
                verify(texts(a, []).indexOf("?") < 0, "no ? for " + JSON.stringify(name))
            }
            // A name of brackets only has no initials either.
            const b = make({ name: "(You)" })
            compare(b.shows, "unknown")
        }

        // A meeting's and a phone number's picture is a glyph, made only then.
        function test_a_meeting_and_a_phone_number_draw_their_glyph() {
            const glyphs = (item, out) => {
                if (item.size !== undefined && typeof item.name === "string" && item.visible) out.push(item.name)
                for (let i = 0; i < item.children.length; i++) glyphs(item.children[i], out)
                return out
            }
            const inside = a => { let out = []; for (let i = 0; i < a.children.length; i++) glyphs(a.children[i], out); return out }
            compare(inside(make({ name: "Weekly", meeting: true })), ["meeting-chat-20"])
            compare(inside(make({ name: "+1 805-555-0100", phone: true })), ["person-20"])
            compare(inside(make({ name: "Ann Lee" })), [])
        }

        function test_an_unnamed_person_is_named_from_the_lookup() {
            const id = "8:orgid:4287e791-1b98-4963-8b94-281c50472683"
            // not known yet: the glyph, and a lookup by id
            const a = make({ name: "?", photoId: id })
            compare(a.shows, "unknown")
            // (looked up once the bindings have settled)
            tryVerify(() => backend.mockCalls.some(c => c[0] === "personName" && c[1] === id), 1000)
            backend.personNameReady(id, "OST Test 1")
            compare(a.shows, "initials")
            compare(texts(a, []).filter(t => t.length), ["O1"])
            // known to the session already: initials from the first frame
            backend.mockReturns = ({ knownPersonName: "Bo Diaz" })
            const b = make({ name: "", photoId: id })
            compare(b.shows, "initials")
            compare(texts(b, []).filter(t => t.length), ["BD"])
        }

        function test_a_cached_picture_is_on_the_first_frame() {
            backend.mockReturns = ({ photoFor: (id, name) => "file://" + root.picture + "#1" })
            const seen = []
            const a = createTemporaryObject(avatarC, root, { name: "Ann Lee", photoId: "8:orgid:4287e791-1b98-4963-8b94-281c50472683", x: 100, y: 100 })
            seen.push(a.shows)
            a.showsChanged.connect(() => seen.push(a.shows))
            waitForRendering(a)
            // the first frame: the picture, and never initials before it
            compare(a.shows, "photo", JSON.stringify(seen))
            verify(seen.indexOf("initials") < 0 && seen.indexOf("unknown") < 0, JSON.stringify(seen))
            const img = grabImage(a)
            verify(Qt.colorEqual(img.pixel(32, 32), "#FF0000"), "centre " + img.pixel(32, 32))
            // a refreshed picture (a new version) replaces it with nothing between
            seen.length = 0
            backend.mockReturns = ({ photoFor: (id, name) => "file://" + root.picture + "#2" })
            backend.photoReady("8:orgid:4287e791-1b98-4963-8b94-281c50472683")
            waitForRendering(a)
            compare(a.shows, "photo")
            verify(seen.indexOf("initials") < 0, JSON.stringify(seen))
        }

        // (Codex on #703) A picture its caller gives without an id stays
        // theirs: not cleared as the avatar completes, and it still follows
        // its binding (a newly picked picture shows).
        // TASK-0887: the cache's sweep removed the picture an avatar shows
        // (the backend forgets it and says photoReady; asked again, it has
        // nothing yet and fetches it). The avatar keeps the picture it shows,
        // never initials, "?" or a broken image, until the new one comes.
        function test_a_swept_picture_stays_shown_until_fetched_again() {
            const id = "8:orgid:4287e791-1b98-4963-8b94-281c50472683"
            backend.mockReturns = ({ photoFor: (i, n) => "file://" + root.picture + "#1" })
            const a = createTemporaryObject(avatarC, root, { name: "Ann Lee", photoId: id, x: 100, y: 100 })
            waitForRendering(a)
            compare(a.shows, "photo")
            const seen = []
            a.showsChanged.connect(() => seen.push(a.shows))
            // swept: forgotten, fetched again (nothing yet, not "has none")
            backend.mockReturns = ({ photoFor: (i, n) => "", photoAbsent: false })
            backend.photoReady(id)
            waitForRendering(a)
            compare(a.photo, "file://" + root.picture + "#1")
            compare(a.shows, "photo")
            verify(texts(a, []).indexOf("?") < 0)
            // fetched: the new one, with nothing between
            backend.mockReturns = ({ photoFor: (i, n) => "file://" + root.picture + "#2" })
            backend.photoReady(id)
            waitForRendering(a)
            compare(a.photo, "file://" + root.picture + "#2")
            compare(a.shows, "photo")
            verify(seen.every(s => s === "photo" || s === "settling"), JSON.stringify(seen))
        }

        function test_a_callers_own_picture_stays_bound() {
            const a = createTemporaryObject(ownC, root)
            verify(a)
            compare(a.photo, root.ownPicture)
            root.ownPicture = "file:///tmp/ost-avatar-own-2.png"
            compare(a.photo, "file:///tmp/ost-avatar-own-2.png")
            verify(!backend.mockCalls.some(c => c[0] === "photoFor"), JSON.stringify(backend.mockCalls))
        }

        // (Codex on #703) A square avatar of a person (a group call's faces,
        // a call banner's backplate) draws the cached picture as it is: the
        // original beside the round copy, same version, not the cut one.
        function test_a_square_avatar_draws_the_unrounded_picture() {
            const url = "file:///tmp/ost/photos/user-abc-1234.round.png#1797000000000"
            const sq = make({ name: "Ann Lee", photo: url, square: true })
            compare(sq.canvasPhoto, "file:///tmp/ost/photos/user-abc-1234.jpg#1797000000000")
            const round = make({ name: "Ann Lee", photo: url })
            compare(round.canvasPhoto, url)
            // (a team's picture, square and never rounded, is as it was)
            const team = make({ name: "Team", photo: "file:///tmp/ost/photos/team-x.jpg#5", square: true })
            compare(team.canvasPhoto, "file:///tmp/ost/photos/team-x.jpg#5")
        }
    }
}
