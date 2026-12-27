// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A web app's page (WebApp.qml) closed while its view's files are still
// being compiled, as on a slow machine's first web page (TASK-1274): no view
// is made for it, so no Qt WebEngine is started, and nothing calls into a
// page that's gone. The hard case is a page closed in the moment in which the
// compile ends, with the answer under way to it. The test loads the same
// two files ahead of the pages, so Qt tells it first, and closes one there.
//
// The files compile once in a process, so one test function has it all. A
// view made after all ends the runner ("Qt WebEngine Process ... could not
// find it"): tools/ci/qml-tests.sh lets none start.
Item {
    id: top
    width: 400
    height: 300

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: true }
    CallBackend { id: callBackend }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    QtObject {
        id: webAppsProfile
        property int asked: 0
        function shared() { asked++; return null }
    }
    Component.onCompleted: {
        Backends.core = backend
        Backends.call = callBackend
        Backends.chat = chatBackend
        Backends.appHost = appHostBackend
    }

    Component {
        id: pageComponent
        Ost.WebApp { appName: "Loop"; home: "https://example.invalid/page" }
    }
    Component {
        id: teamsPageComponent
        Ost.WebApp { appName: "Forms"; teamsHost: true }
    }
    // A page in a view, a pane or a dialog: its context goes as the Loader
    // closes it, the page itself a little later.
    Loader { id: early; active: false; sourceComponent: teamsPageComponent }
    Loader { id: late; active: false; sourceComponent: pageComponent }

    TestCase {
        name: "WebAppClosedEarly"
        when: windowShown

        function test_no_view_for_a_page_closed_before_its_files_are_ready() {
            failOnWarning(/ReferenceError|TypeError|is not a function|invalid context|Cannot read/)
            const watched = ["WebProfile.qml", "WebAppWeb.qml"].map(f => Qt.createComponent(Qt.resolvedUrl("../qml/" + f), Component.Asynchronous))
            const compiled = () => watched.every(c => c.status !== Component.Loading)
            verify(!compiled(), "the files are still to be compiled")
            early.active = true
            late.active = true
            // As in a window of its own, closed with destroy().
            const own = pageComponent.createObject(top)
            const pages = [early.item, late.item, own]
            let views = 0
            for (const page of pages) {
                verify(page)
                verify(!page.ready)
                verify(!page.view)
                page.readyChanged.connect(() => views++)
            }

            let closed = false
            for (const c of watched) c.statusChanged.connect(() => {
                if (closed || !compiled()) return
                closed = true
                late.active = false
            })
            // Closed while the compile goes on. The Teams page asked for the
            // web channel's script too: the request is dropped at once, not
            // answered to a page that's being taken down.
            const teamsPage = early.item, request = teamsPage.channelRequest
            early.active = false
            const kept = teamsPage.channelRequest
            own.destroy()

            tryVerify(() => closed, 60000, "the compile ended with a page still open")
            // Past the turn in which it was closed, and the next ones.
            wait(200)
            compare(views, 0, "views made for closed pages")
            compare(webAppsProfile.asked, 0, "the web profile is not opened for them")
            verify(request, "the web channel's script was asked for")
            compare(kept, null, "the closed page's request")
            compare(request.onreadystatechange, null, "who hears its answer")
        }
    }
}
