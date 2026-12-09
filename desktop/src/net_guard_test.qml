// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// --net-guard-test (src/net_guard_test.rs fills in %PORT%, %IN%, %OUT%,
// %LINK%): rich text that names a local server, a host off the allowlist
// and files inside and outside OST's cache. Exits 0 when only the cache's
// picture showed at its size.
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
        TextEdit { textFormat: TextEdit.RichText; text: '<img src="%OUT%"><img src="http://127.0.0.1:%PORT%/edit.png">' }
        Text { id: markdown; textFormat: Text.MarkdownText; text: '![a](%OUT%)' }
    }
    Component.onCompleted: {
        const x = new XMLHttpRequest()
        x.open("GET", "https://127.0.0.1:%PORT%/xhr")
        x.send()
    }
    Timer {
        interval: 2500; running: true
        onTriggered: {
            const shown = { inside: inside.contentWidth, outside: outside.contentWidth, link: link.contentWidth, markdown: markdown.contentWidth }
            console.log("NETGUARD widths " + JSON.stringify(shown))
            Qt.exit(shown.inside >= 40 && shown.outside < 40 && shown.link < 40 && shown.markdown < 40 ? 0 : 3)
        }
    }
}
