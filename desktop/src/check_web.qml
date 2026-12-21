// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// ost-desktop --check-web (TASK-0794): a local page in Qt WebEngine and a
// script run in it, then exit 0; anything else exits 1. The packaging checks
// run it on every package (build-appimage.sh, test-installed-app.sh, the
// Flatpak's test): a package without Qt WebEngine's helper process, its
// resources or its locales aborts here, as OST would at its first web page.
// Its line also says whether the page can play H.264 and AAC (TASK-0795):
// the AppImage, whose Qt WebEngine is OST's build with proprietary codecs,
// fails its check unless both do; other packages' Qt WebEngine is their
// distribution's, so for them it's information.
import QtQuick
import QtQuick.Window
import QtWebEngine

Window {
    id: win
    width: 400
    height: 300
    visible: true
    property bool finished: false

    // --quit-signal-test (test-harness builds): the page stays after it
    // passes, until a signal quits OST (TASK-0864).
    readonly property bool stay: Qt.application.arguments.indexOf("--quit-signal-test") >= 0

    function done(code, text) {
        if (finished) return
        finished = true
        console.warn("check-web: " + text)
        if (stay && code === 0) console.warn("check-web: staying until a signal")
        else Qt.exit(code)
    }

    WebEngineView {
        anchors.fill: parent
        url: "data:text/html;charset=utf-8,<title>ost-check-web</title><p>OST</p>"
        onLoadingChanged: req => {
            if (req.status === WebEngineView.LoadSucceededStatus) {
                // (The title back from the renderer: Qt WebEngine's helper
                // process ran the page and its script.)
                runJavaScript("var v = document.createElement('video'), a = document.createElement('audio'); "
                              + "[document.title, navigator.userAgent, v.canPlayType('video/mp4; codecs=\"avc1.42E01E\"'), "
                              + "a.canPlayType('audio/mp4; codecs=\"mp4a.40.2\"')].join('|')", r => {
                    const parts = String(r).split("|")
                    if (parts[0] === "ost-check-web")
                        win.done(0, "ok, " + parts[1] + "; H.264: " + (parts[2] || "no") + ", AAC: " + (parts[3] || "no"))
                    else win.done(1, "the page's script returned " + r)
                })
            } else if (req.status === WebEngineView.LoadFailedStatus) {
                win.done(1, "the page didn't load: " + req.errorString)
            }
        }
        onRenderProcessTerminated: (status, code) => win.done(1, "the page's process ended (status " + status + ", code " + code + ")")
    }

    Timer {
        interval: 60000
        running: true
        onTriggered: win.done(1, "no page after 60 s")
    }
}
