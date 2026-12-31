// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// --net-guard-test (src/net_guard_test.rs fills in %PORT%, %IN%, %OUT%,
// %LINK%, %ROUNDS%, %TEXTS%): rich text that names a local server, another
// host and files inside and outside OST's cache. Exits 0 when
// only the cache's picture showed at its size and every stress round ran.
//
// The stress (TASK-0651): %TEXTS% rich Texts, each given %ROUNDS% times a
// new text with three refused pictures. Qt's Text crashed when the first of
// a document's several downloads failed before the others finished
// (QQuickText::resourceRequestFinished reads the freed download); the guard
// now answers a refused picture itself, so there is no download to fail.
Window {
    width: 480; height: 360; visible: true
    Column {
        Text { id: inside; textFormat: Text.RichText; text: '<img src="%IN%">' }
        Text { id: outside; textFormat: Text.RichText; text: '<img src="%OUT%">' }
        Text { id: link; textFormat: Text.RichText; text: '<img src="%LINK%">' }
        Text {
            textFormat: Text.RichText
            text: '<img src="http://127.0.0.1:%PORT%/a.png"><img src="https://127.0.0.1:%PORT%/b.png"><img src="https://pictures.invalid/c.png">'
        }
        Text {
            textFormat: Text.RichText
            text: '<p style="background-image:url(http://127.0.0.1:%PORT%/bg.png)">x</p>'
                + '<table background="https://127.0.0.1:%PORT%/table.png"><tr><td>y</td></tr></table>'
                + '<p style="background-image:url(%OUT%)">z</p>'
        }
        Repeater {
            id: stressTexts
            model: %TEXTS%
            Text { textFormat: Text.RichText; height: 1; clip: true }
        }
        TextEdit { textFormat: TextEdit.RichText; text: '<img src="%OUT%"><img src="http://127.0.0.1:%PORT%/edit.png">' }
        Text { id: markdown; textFormat: Text.MarkdownText; text: '![a](%OUT%)' }
    }
    // Each is one request the network guard must refuse (REQUESTS in
    // src/net_guard_test.rs): Teams' own hosts too, and Qt's schemes that
    // connect without being called http or https.
    Image { source: "https://127.0.0.1:%PORT%/image.png" }
    Image { source: "preconnect-http://127.0.0.1:%PORT%" }
    Component.onCompleted: {
        for (const url of ["https://127.0.0.1:%PORT%/xhr", "http://127.0.0.1:%PORT%/xhr",
                           "preconnect-https://127.0.0.1:%PORT%", "preconnect-http://127.0.0.1:%PORT%",
                           "https://res-1.cdn.office.net/assets/fluentui-react-icons/2.0.226/Add/Add.json"]) {
            const x = new XMLHttpRequest()
            x.open("GET", url)
            x.send()
        }
    }
    Timer {
        id: stress
        property int round: 0
        interval: 10; repeat: true; running: true
        onTriggered: {
            for (let i = 0; i < stressTexts.count; ++i) {
                const t = stressTexts.itemAt(i), at = "r" + round + "-t" + i
                t.text = '<img src="https://pictures.invalid/' + at + '-a.png">'
                    + '<img src="http://127.0.0.1:%PORT%/' + at + '-b.png">'
                    + '<img src="https://pictures.invalid/' + at + '-c.png">'
                t.forceLayout()
            }
            if (++round >= %ROUNDS%) {
                stop()
                settle.start()
            }
        }
    }
    // The checks, once the stress is done and the refusals have settled
    // (from then, not from the start: a slow runner still runs every round).
    Timer {
        id: settle
        interval: 2500
        onTriggered: {
            const shown = { inside: inside.contentWidth, outside: outside.contentWidth, link: link.contentWidth, markdown: markdown.contentWidth }
            console.log("NETGUARD widths " + JSON.stringify(shown) + " stress-rounds=" + stress.round)
            Qt.exit(shown.inside >= 40 && shown.outside < 40 && shown.link < 40 && shown.markdown < 40
                    && stress.round >= %ROUNDS% ? 0 : 3)
        }
    }
}
