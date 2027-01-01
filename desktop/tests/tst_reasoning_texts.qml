// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An agent's reasoning (ReasoningBlock.qml) says how long it took and which
// step it is, in OST's words or in the agent's own, whose placeholders have
// names. (OST's were written "{{duration}}" too: in another language the
// catalogue has them as %1, and "%1" stayed on screen. Every text's
// placeholders: ids_texts_write_their_arguments_as_the_translations_do.)
Item {
    id: top
    width: 700
    height: 500

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Component { id: block; Ost.ReasoningBlock { width: 600; arrival: "2026-01-01T00:00:00Z" } }

    TestCase {
        name: "ReasoningTexts"
        when: windowShown

        function make(strings) {
            const v = createTemporaryObject(block, top, { reasoning: { active: false, duration: 69400, strings: strings,
                iterations: [{ number: 0, seconds: 4, intents: "Read the notes", active: false }] } })
            verify(v)
            verify(!v.natural)
            return v
        }

        function test_osts_words() {
            const v = make({})
            compare(v.header, "Reasoned for 69 seconds")
            compare(v.steps[0].title, "<b>Step 1 (4s):</b>&nbsp;Read the notes")
        }

        function test_the_agents_own_words() {
            const v = make({ REASONING_HEADER: "Took {{duration}} s", REASONING_ITERATION_TITLE: "No. {iterationString}." })
            compare(v.header, "Took 69 s")
            compare(v.steps[0].title, "<b>No. 1 (4s).</b>&nbsp;Read the notes")
        }

        function test_no_duration() {
            const v = createTemporaryObject(block, top, { reasoning: { active: false, strings: {} } })
            compare(v.header, "Reasoning Results")
        }
    }
}
