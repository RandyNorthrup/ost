// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtWebEngine
import "pinned_nav.mjs" as PinnedNav
import "sign_in_sso.mjs" as SignInSso

// A recording's player page (a recap's, an event's highlights), kept on its
// own site: a link off it opens in the browser (pinned_nav.mjs). Loaded by
// its address where it shows, so Qt WebEngine is loaded only once a web
// page is first shown (TASK-0492).
WebEngineView {
    id: view
    /// The player's address, OST's shared web profile (Main's
    /// webAppsProfile) and the backend.
    required property string player
    required property var webProfile
    required property var backend
    // The page only once the shared profile is set (as RenewWeb's): an
    // address bound from the start would begin loading in Qt's default
    // profile, without the person's sign-in, and load again after. A player
    // on SharePoint also waits while OST is signing the profile in to it
    // (issue #402; sign_in_sso.mjs).
    property bool ready: false
    property var sso: null
    function openPlayer() { if (!SignInSso.waitsForSharePoint(view.sso, view.player)) view.ready = true }
    Component.onCompleted: {
        profile = view.webProfile.shared()
        sso = view.webProfile.ssoObject()
        openPlayer()
    }
    Connections {
        target: view.ready ? null : view.sso
        function onSharePointPendingChanged() { view.openPlayer() }
    }
    url: ready ? player : ""
    settings.javascriptCanOpenWindows: false
    settings.localContentCanAccessRemoteUrls: false
    onNewWindowRequested: req => { const u = req.requestedUrl.toString(); if (u.indexOf("https://") === 0) view.backend.openExternal(u) }
    onNavigationRequested: req => {
        const u = req.url.toString()
        if (PinnedNav.navigation(u, req.isMainFrame, PinnedNav.originOf(view.player || "")) !== "reject") return
        req.reject()
        if (req.isMainFrame && req.navigationType === WebEngineNavigationRequest.LinkClickedNavigation && u.indexOf("https://") === 0) view.backend.openExternal(u)
    }
    // A passkey or security key asked for on Microsoft's sign-in in this
    // page (issue #402): OST's dialog, as on OST's own sign-in (Qt shows
    // none, so the page would wait with nothing on screen). Its Cancel
    // gives the page Microsoft's other ways to sign in.
    onWebAuthUxRequested: request => playerWebAuth.show(request)
    WebAuthDialog {
        id: playerWebAuth
        th: view.webProfile.theme
    }
}
