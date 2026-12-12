import QtQuick
import QtWebEngine
import "sign_in_nav.mjs" as SignInNav

// Sign-in, as Teams: Microsoft's sign-in page (Teams on the web's sign-in,
// in OST's web profile so embedded apps share the session). Its return
// address is caught before it loads and the code is redeemed; the app loads
// once that's done. A failure shows under the page's own header area.
Rectangle {
    id: root
    /// Microsoft's sign-in page, while a sign-in is running.
    property string page
    property var webProfile
    property bool busy
    property string error
    /// The window's theme (typed, for this file's newer code).
    readonly property Theme th: theme
    signal signIn()
    color: root.th.pane
    // Straight to Microsoft's page, as Teams: after signing out (at start-up
    // the backend begins it once it knows nobody is signed in).
    onVisibleChanged: if (visible && !page && !busy && !backend.hasCredentials) Qt.callLater(root.signIn)

    WebEngineView {
        id: signInView
        visible: root.page.length > 0
        anchors.fill: parent
        // OST's shared web profile, once it exists (see WebApp).
        property bool ready: false
        Component.onCompleted: Qt.callLater(() => {
            if (root.webProfile) profile = root.webProfile.shared()
            // Teams desktop's sign-in takes a work or a personal address.
            // Microsoft's work page refuses a personal one ("You can't sign
            // in here with a personal account"): its refusal (the
            // #usernameError box beside the address) is reported, and OST
            // goes on with the personal sign-in when it is a Microsoft
            // account's address.
            var watch = WebEngine.script()
            watch.name = "ost-sign-in-address"
            watch.injectionPoint = WebEngineScript.DocumentReady
            watch.worldId = WebEngineScript.ApplicationWorld
            watch.runsOnSubFrames = false
            watch.sourceCode = "(function () {\n"
                + "  if (location.hostname !== 'login.microsoftonline.com') return;\n"
                + "  var sent = '';\n"
                + "  setInterval(function () {\n"
                + "    var e = document.getElementById('usernameError');\n"
                + "    var u = document.querySelector('input[name=loginfmt]');\n"
                + "    var v = u ? (u.value || '').trim() : '';\n"
                + "    if (e && e.offsetParent !== null && (e.textContent || '').trim() && v && v !== sent) {\n"
                + "      sent = v; console.log('ost-sign-in-address-refused ' + v);\n"
                + "    }\n"
                + "  }, 300);\n"
                + "})();"
            userScripts.insert(watch)
            ready = true
        })
        onJavaScriptConsoleMessage: (level, message, line, source) => {
            const tag = "ost-sign-in-address-refused "
            if (!message.startsWith(tag) || !url.toString().startsWith("https://login.microsoftonline.com/")) return
            backend.signInAddressRefused(message.slice(tag.length))
        }
        // Nothing loads (no renderer) until there is a page; about:blank once
        // one has been (TASK-0484).
        property bool used: false
        url: ready && root.page ? root.page : used ? "about:blank" : ""
        onUrlChanged: if (url.toString() !== "") used = true
        settings.javascriptCanOpenWindows: false
        onNavigationRequested: req => {
            // Only the page itself answers the sign-in: a frame inside it
            // going to the return address is refused and changes nothing
            // (sign_in_nav.mjs).
            if (SignInNav.navigation(req.url.toString(), req.isMainFrame,
                                     u => backend.signInReturnAddress(u),
                                     u => backend.signInNavigated(u, false)) === "reject")
                req.reject()
        }
        onPermissionRequested: p => p.deny()
        // A passkey on a security key (WebAuthn): Qt asks for a dialog and
        // has none of its own, so OST shows one; its Cancel lets
        // Microsoft's page offer its other ways to sign in (issue #402).
        onWebAuthUxRequested: request => webAuth.show(request)
        // --seti-signin --shots=<dir> (TASK-0078): a new profile's sign-in
        // page, logged and pictured once Microsoft's page has loaded.
        onLoadingChanged: info => {
            if (Qt.application.arguments.indexOf("--seti-signin") < 0 || info.status !== WebEngineView.LoadSucceededStatus || url.toString() === "about:blank") return
            console.warn("SETI signin loaded", url.toString().split("?")[0], JSON.stringify(title))
            signInShot.restart()
        }
        Timer {
            id: signInShot
            interval: 3000
            onTriggered: {
                const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
                window.contentItem.grabToImage(r => { r.saveToFile(dir + "si-signin.png"); console.warn("SETI signin shot"); Qt.quit() })
            }
        }
    }

    WebAuthDialog {
        id: webAuth
        th: root.th
    }

    // While the sign-in is redeemed, or after it failed: OST's card.
    Rectangle {
        visible: root.page.length === 0
        anchors.centerIn: parent
        width: 440
        height: content.implicitHeight + 88
        radius: 8
        color: root.th.surface
        border.color: root.th.dividerSoft
        Column {
            id: content
            x: 44; y: 44
            width: parent.width - 88
            spacing: 16
            Image {
                source: "../assets/logo.png"
                width: 56; height: 56
                fillMode: Image.PreserveAspectFit
                smooth: true
            }
            Text {
                text: root.busy ? qsTr("Signing in…") : qsTr("Sign in to OST")
                font.family: root.th.font; font.pixelSize: 24; font.weight: Font.DemiBold
                color: root.th.text
            }
            Text {
                visible: root.error.length > 0
                width: parent.width
                wrapMode: Text.WordWrap
                textFormat: Text.PlainText
                text: root.error
                font.family: root.th.font; font.pixelSize: root.th.small
                color: root.th.danger
            }
            Rectangle {
                visible: !root.busy
                width: parent.width; height: 32; radius: root.th.radius
                color: tryHover.hovered ? root.th.brandHover : root.th.brandFill
                Text { anchors.centerIn: parent; text: qsTr("Sign in"); color: root.th.onFill(parent, root.th.textOnBrand); font.family: root.th.font; font.pixelSize: root.th.base; font.weight: Font.DemiBold }
                HoverHandler { id: tryHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.signIn() }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Sign in")
            }
        }
    }
}
