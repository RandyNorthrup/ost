// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Workflows dialog (WorkflowsDialog.qml, TASK-0782) with its component
// behaviour bound: builds chat and channel workflow URLs and parses app
// metadata without activating the lazy WebApp Loader or raising warnings;
// opened, its page is made on the channel's or the chat's address (no web
// engine is there), and closed it is gone again.
Item {
    id: top
    width: 960
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; userOid: "oid-1"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), tenantId: "tenant-1" }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ clientRing: "general" }) }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.appHost = appHostBackend
    }

    TestCase {
        name: "WorkflowsDialogBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function test_builds_urls_and_keeps_webapp_lazy_bound() {
            failOnWarning(bad)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/WorkflowsDialog.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const dlg = createTemporaryObject(c, top, {})
            verify(dlg)
            compare(dlg.url, "")

            dlg.chatId = "19:chat@thread.v2"
            dlg.chatName = "Team Chat"
            verify(dlg.url.indexOf("subContext=chatworkflows") >= 0, dlg.url)
            verify(dlg.url.indexOf("chatId=" + encodeURIComponent("19:chat@thread.v2")) >= 0, dlg.url)
            verify(dlg.url.indexOf("tenantId=tenant-1") >= 0, dlg.url)

            dlg.chatId = ""
            dlg.channelId = "19:chan@thread.tacv2"
            dlg.channelName = "General"
            dlg.teamId = "team-1"
            dlg.teamName = "OST Team"
            verify(dlg.url.indexOf("subContext=channelworkflows") >= 0, dlg.url)
            verify(dlg.url.indexOf("channelId=" + encodeURIComponent("19:chan@thread.tacv2")) >= 0, dlg.url)

            appHostBackend.appAboutJson = JSON.stringify({ app: dlg.appId, about: { icon: "" } })
            verify(!!dlg.about)
        }

        /// The Workflows page in the dialog (a WebApp), or null.
        function page(item) {
            if (typeof item.sendFrameMessage === "function" && item.home !== undefined) return item
            for (let i = 0; i < item.children.length; i++) { const f = page(item.children[i]); if (f) return f }
            return null
        }
        function test_the_page_is_made_with_the_open_dialog() {
            // (The page itself reads Main.qml's web profile, which isn't here.)
            failOnWarning(/WorkflowsDialog\.qml[\s\S]*(ReferenceError|TypeError|is not defined|Required property|Unable to assign)/)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/WorkflowsDialog.qml"))
            const dlg = createTemporaryObject(c, top, {})
            verify(dlg)
            verify(!page(dlg.contentItem), "no page before it opens")
            dlg.start("19:chan@thread.tacv2", "General", "team-1", "OST Team")
            tryVerify(() => dlg.opened, 2000)
            const w = page(dlg.contentItem)
            verify(w, "its page")
            compare(w.home.toString(), Qt.resolvedUrl(dlg.url).toString())
            verify(w.home.toString().indexOf("subContext=channelworkflows") >= 0, w.home)
            compare(w.appId, dlg.appId)
            compare([w.hostThread, w.hostSessionId], ["19:chan@thread.tacv2", "19:chan@thread.tacv2"])
            compare([w.teamsHost, w.frameContext, w.deepNaa, w.showHeader], [true, "task", false, false])
            compare([w.width, Math.round(w.height * 10) / 10], [900, 544])
            dlg.close()
            tryVerify(() => !page(dlg.contentItem), 2000, "gone with the closed dialog")
        }
    }
}
