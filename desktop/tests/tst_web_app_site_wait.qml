// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A web app's SharePoint page (WebApp.qml) opened while OST is just signing
// the web pages in to SharePoint (issue #402): it isn't asked for before the
// sign-in is in, as it would go to Microsoft's sign-in and stay there. Then
// the last page asked for loads, once. Any other page loads at once.
//
// Asked in the turn that makes the page, before its view's files are compiled
// (tst_web_app_closed_early.qml): a view made here would end the runner. They
// compile once in a process, so one test function has it all.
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
        property QtObject sso: QtObject { property bool sharePointPending: true }
        function ssoObject() { return sso }
        function shared() { return null }
    }
    Component.onCompleted: {
        Backends.core = backend
        Backends.call = callBackend
        Backends.chat = chatBackend
        Backends.appHost = appHostBackend
    }

    Component { id: pageComponent; Ost.WebApp { appName: "Site" } }

    TestCase {
        name: "WebAppSiteWait"
        when: windowShown

        function test_a_sharepoint_page_waits_for_its_sign_in() {
            failOnWarning(/ReferenceError|TypeError|is not a function|invalid context|Cannot read/)
            const site = "https://contoso.sharepoint.com/sites/x"
            const sso = webAppsProfile.sso
            const page = pageComponent.createObject(top, { home: site })
            const lists = pageComponent.createObject(top, { teamsHost: true, homeTemplate: "https://{teamSiteDomain}{teamSitePath}/_layouts/15/listhome.aspx" })
            const other = pageComponent.createObject(top, { home: "https://example.invalid/page" })
            for (const p of [page, lists, other]) verify(p && !p.ready, "no view yet")
            const loads = []
            page.whenPageReady(() => loads.push("site, first"))
            page.whenPageReady(() => loads.push("site"))
            lists.whenPageReady(() => loads.push("lists"))
            compare(loads, [], "SharePoint's pages wait")
            other.whenPageReady(() => loads.push("other"))
            compare(loads, ["other"], "another page doesn't")

            sso.sharePointPending = false
            compare(loads.slice().sort(), ["lists", "other", "site"], "each page once, the last asked for")
            page.whenPageReady(() => loads.push("again"))
            compare(loads.length, 4, "signed in: at once")
            sso.sharePointPending = true
            sso.sharePointPending = false
            compare(loads.length, 4, "nothing left waiting")

            // Another address meanwhile: that page loads, the first never.
            sso.sharePointPending = true
            page.whenPageReady(() => loads.push("left"))
            page.home = "https://example.invalid/next"
            page.whenPageReady(() => loads.push("next"))
            sso.sharePointPending = false
            compare(loads.slice(4), ["next"])
            for (const p of [page, lists, other]) p.destroy()
        }
    }
}
