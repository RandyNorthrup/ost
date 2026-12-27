// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// TokenStoreCard.qml, Settings > Accounts' card for where the sign-in is
// kept (TASK-1027). When the keyring refuses a save (locked, or failing
// otherwise: OST can't tell which), the card says the latest sign-in
// isn't saved, in words for both, and has no switch: the file opt-in is
// for having no keyring, not for a locked one. With the sign-in in the
// keyring the card isn't shown; kept in memory it offers the switch.
Item {
    id: root
    width: 900
    height: 600

    Ost.Theme { id: theme }
    // (SettingsParts' Card reads Main.qml's backend for a picture.)
    QtObject { id: backend; property int emoticonsVersion: 0; function picture(p) { return "" } }
    QtObject {
        id: fakeStore
        property string json: "{}"
        function tokenStorageJson() { return json }
        function setAllowTokenFile(v) {}
    }

    Component {
        id: cardComp
        Ost.TokenStoreCard { width: 800; shown: true; store: fakeStore }
    }

    TestCase {
        name: "TokenStoreCard"
        when: windowShown

        function find(item, pred) {
            if (pred(item)) return item
            for (let i = 0; i < item.children.length; i++) {
                const f = find(item.children[i], pred)
                if (f) return f
            }
            return null
        }
        function texts(item) {
            const out = []
            const walk = i => { if (i.visible && typeof i.text === "string" && i.text.length) out.push(i.text); for (let k = 0; k < i.children.length; k++) walk(i.children[k]) }
            walk(item)
            return out
        }
        function toggle(item) { return find(item, i => i.accessibleName === "Stay signed in without a keyring") }
        function make(storage) {
            fakeStore.json = JSON.stringify({ storage: storage, optIn: false, forced: false })
            const c = createTemporaryObject(cardComp, root)
            verify(c, "made")
            return c
        }

        function test_a_keyring_that_refused_the_save_says_so_for_locked_or_failed_with_no_switch() {
            const c = make("keyringLocked")
            verify(c.visible, "shown")
            const t = texts(c)
            verify(t.indexOf("Your latest sign-in isn't saved") >= 0, "title: " + t)
            verify(t.indexOf("OST couldn't save your latest sign-in to your keyring. If it's locked, unlock it, and OST saves it the next time it renews.") >= 0, "text: " + t)
            verify(!t.some(x => /keyring is locked/.test(x)), "says only what OST knows: " + t)
            compare(toggle(c), null, "no switch")
        }

        function test_a_sign_in_in_the_keyring_has_no_card() {
            const c = make("keyring")
            verify(!c.visible, "hidden")
            compare(c.height, 0)
        }

        function test_a_sign_in_kept_in_memory_offers_the_switch() {
            const c = make("memory")
            verify(c.visible)
            verify(texts(c).indexOf("Your sign-in isn't saved") >= 0)
            verify(toggle(c) !== null, "the switch")
        }

        function test_switch_follows_stored_opt_in_after_refusal_and_reopen() {
            const c = make("memory")
            const sw = toggle(c)
            verify(sw, "the switch")
            compare(sw.on, false)

            // When saving refuses (fakeStore leaves optIn false), refresh keeps
            // the switch aligned with the stored value instead of stuck on.
            mouseClick(sw, sw.width - 10, sw.height / 2)
            compare(sw.on, false, "refused write does not break binding to st.optIn")

            // Leave and return after external storage turns optIn on: switch follows.
            c.shown = false
            fakeStore.json = JSON.stringify({ storage: "file", optIn: true, forced: false })
            c.shown = true
            compare(sw.on, true, "reopening shows updated stored optIn")
        }
    }
}
