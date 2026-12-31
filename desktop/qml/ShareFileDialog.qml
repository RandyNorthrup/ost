// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop

// Teams' "Share this file" (a search file card's Share), measured on winpc
// 2026-11-11: a 600-wide Fluent dialog, radius 8, padding 32.
// - "Share this file" (20/28 semibold) over "You can share to any chat or
//   channel." (14/28 #616161); More actions (···: Share outside Teams) and
//   Close (40 x 39.33, a 24 px glyph).
// - "Add recipients *" (12/20, the star #D13438) over a 534.67 x 33.33
//   #F0F0F0 picker (radius 4, padding 0 12): "Enter name, email, group or
//   tag". Suggestions (Teams' peoplepicker.newChat: people, chats,
//   channels, teams in its order) drop below it, 225 at most: 50 px rows, a
//   32 px picture at 12, the name (14/20 #424242, the match bold) and
//   Teams' second line (12/16 #616161). Picks become white 25.33 px pills
//   (24 px picture, the name 14 px, a 12 px dismiss).
// - Under the picker, OST's own line when all the search finds can't join
//   the picks (Teams' picker leaves it out without a word).
// - "Message preview" over a #F5F5F5 box (0.67 #E0E0E0, radius 6, 534.67
//   x 329.33): "Add a message (optional)" (14/20, padding 10 16 8 12), the
//   file card (320 x 236 at 13.67, 42.67: a #FAFAFA head 56.67 tall with the
//   32 px type icon, the name 14/16 semibold and the link line 12/20
//   #424242 that opens Link settings; the c960x540 preview under it), and
//   Emoji at the bottom right. A recipient who can't open the file puts a
//   32 px #FDF3F4 bar under the head: "The recipient can't access this
//   item" (10 px) and Give access (10 px, white, a #D1D1D1 edge, radius 4).
// - Copy link (outline) and Share (brand; #F0F0F0 / #BDBDBD until someone
//   is picked), 96 x 31.33, at the bottom right.
// - A picked chat or channel: its members are asked about once (Teams asks
//   on the card it posts, OST before posting; TASK-1082), and the same bar
//   says that some can't open the file, with a Give access that gives it to
//   them there and then.
// Share posts the message with the file to the picked chat or channel (or
// the people's chat), with the link chosen in Link settings; "People
// currently in this chat" makes a specific-people link the chat service
// opens to the chat.
Popup {
    id: root
    // (No meeting's people: a file's sharing; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: 600; height: 648.33 + (picker.height - 33.33) + (formatting ? 20.67 : 0)
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    Overlay.modal: Rectangle { color: root.th.dialogScrim }

    /// The file: {site, list, item}, its name, type and address.
    property var item: null
    property string fileName: ""
    property string fileType: ""
    property string objectUrl: ""
    property var info: null
    property var picked: []
    property string query: ""
    /// What the picker's service found for `query`, and what of it can be
    /// picked now.
    property var found: []
    readonly property var suggestions: found.filter(s => !picked.some(p => same(p, s)) && canPick(s))
    // The link: scope (3 existing access, 0 anyone, 1 organisation, 4 this
    // chat, 2 people you choose), edit, expiry and password.
    property int scope: 3
    property bool edit: true
    property string expiration: ""
    property string password: ""
    property var noAccess: []
    property bool sharing: false
    property string error: ""
    /// What a screen reader was told last.
    property string spoken: ""
    function speak(text) { spoken = text; contentItem.Accessible.announce(text) }
    /// The share didn't go: Teams' words for it, seen and heard. (What
    /// SharePoint or the chat service said is in the log, without names.)
    function shareFailed() {
        sharing = false
        error = qsTr("Quick Share Failed")
        speak(qsTr("Failed to share the file", "files:k2ko4yukq"))
    }
    property string thumb: ""
    /// Format on: Teams' formatting bar over the message (the box 20.67
    /// taller), and the message sent as formatted HTML.
    property bool formatting: false
    property var richState: ({})

    function openFor(itemRef, name, type, url) {
        item = itemRef; fileName = name || ""; fileType = type || ""; objectUrl = url || ""
        info = null; picked = []; query = ""; found = []; scope = 3; edit = true; expiration = ""; password = ""
        noAccess = []; sharing = false; error = ""; spoken = ""; formatting = false
        forgetMembers()
        thumb = Backends.core.fileThumbnail(objectUrl)
        linkTouched = false
        // Teams starts from the file's default link (its driveItem/commands
        // description, as the compose card's): "Anyone with the link can
        // edit" once the file has one.
        if (objectUrl) Backends.files.driveAction(defaultTag + "attach_prepare", JSON.stringify({ web_url: objectUrl, name: fileName }), "{}")
        open()
        pickerInput.text = ""; note.text = ""
        pickerInput.forceActiveFocus()
        Backends.files.shareAction("sf:info", JSON.stringify(item), "{}")
    }
    Connections {
        target: Backends.core
        function onThumbnailReady(url) { if (url === root.objectUrl) root.thumb = Backends.core.fileThumbnail(root.objectUrl) }
    }
    Connections {
        target: Backends.files
        function onShareDone(op, result, error) {
            if (!root.opened || op.indexOf("sf:") !== 0) return
            const v = result ? JSON.parse(result) : null
            if (op === root.memberTag + "members") {
                // (A check that failed says nothing: nobody is known to be
                // without access.)
                root.checkingMembers = false
                if (!error && v) root.members = v
            } else if (op === root.memberTag + "grant") root.grantDone(!error)
            else if (op === "sf:info") { if (!error) root.info = v }
            else if (op === "sf:recipients") { if (v && v.query === root.query.trim()) root.found = v.items }
            else if (op === "sf:access") { if (v) root.noAccess = v.filter(a => !a.ok).map(a => a.upn.toLowerCase()) }
            else if (op === "sf:copy") {
                if (error) { root.error = qsTr("Couldn't copy link.", "files:k1c5pr96z") + " " + qsTr("Try again later.", "files:kci7ky0l2"); return }
                Backends.core.copyText(v.url); Backends.core.statusText = qsTr("Link copied")
            } else if (op === "sf:link") {
                if (error) { root.shareFailed(); return }
                root.post(v.url, v.share_id)
            } else if (op === "sf:post") {
                if (error) { root.shareFailed(); return }
                root.sharing = false
                root.close()
            }
        }
    }
    property bool linkTouched: false
    readonly property string defaultTag: "sfd" + Math.floor(Math.random() * 1e9) + ":"
    /// The starting choice from a default link's description.
    function startFrom(description, write) {
        const d = String(description || "")
        if (!d || root.linkTouched) return
        if (d.startsWith("Anyone with the link")) { scope = 0; edit = write }
        else if (d.startsWith("People in ")) { scope = 1; edit = write }
        else if (d.startsWith("Specific people") || d.startsWith("Only the people")) { scope = 2; edit = write }
        else if (d.startsWith("People with existing access")) scope = 3
    }
    Connections {
        target: Backends.files
        function onDriveActionDone(op, result, error) {
            if (op !== root.defaultTag + "attach_prepare" || error || !result || !root.opened) return
            const v = JSON.parse(result)
            if (v.file && v.file.object_url === root.objectUrl) root.startFrom(v.file.link_description, v.file.role === "write")
        }
    }
    function same(a, b) { return a.kind === b.kind && (a.kind === "person" ? a.oid === b.oid : a.id === b.id) }
    // Teams' share dialog sends to one conversation (chat-app's quick
    // share): a chat or channel is a pick of its own, offered only while
    // nothing is picked; people add up and go together to their chat.
    readonly property bool single: picked.some(p => p.kind === "chat")
    function canPick(s) { return !single && (s.kind !== "chat" || picked.length === 0) }
    // All that was found can't join the picks: said, or it looks as if there
    // were no such chat or person (the backend refuses such a mix too).
    // Not while something is offered: people are searched for by names that
    // are in chats' names too.
    readonly property bool leftOut: !suggestions.length && found.some(s => !picked.some(p => same(p, s)) && !canPick(s))
    readonly property string leftOutLine: leftOut ? qsTr("A chat or channel can only be shared to by itself") : ""
    onLeftOutLineChanged: if (opened && leftOutLine) speak(leftOutLine)
    function pick(s) {
        if (!canPick(s)) return
        picked = picked.concat([s]); query = ""; found = []; pickerInput.text = ""
        pickerInput.forceActiveFocus()
        checkAccess()
        checkMembers()
    }
    function unpick(i) { const a = picked.slice(); a.splice(i, 1); picked = a; checkAccess(); forgetMembers() }
    function checkAccess() {
        const upns = picked.filter(p => p.kind === "person" && p.upn).map(p => p.upn)
        if (!upns.length) { noAccess = []; return }
        Backends.files.shareAction("sf:access", JSON.stringify(item), JSON.stringify({ upns: upns }))
    }
    readonly property bool blocked: picked.some(p => p.kind === "person" && p.upn && noAccess.indexOf(p.upn.toLowerCase()) >= 0)
    // The picked chat's or channel's members: asked about once a pick, and
    // only while the link chosen may not let them in. Each pick has a tag of
    // its own, so an answer for an earlier one (or an earlier file) is left.
    property int memberRun: 0
    readonly property string memberTag: "sf:" + memberRun + ":"
    property bool membersAsked: false
    property bool checkingMembers: false
    /// {no_access: [{oid, guest}], limit: how many of a bigger chat's people
    /// get access, or 0}; null until the check answers.
    property var members: null
    property bool granting: false
    /// Who the Give access on its way is for.
    property var grantedTo: []
    property bool grantFailed: false
    /// Give access went to the first this many people only (0: to all).
    property int grantLimit: 0
    readonly property bool channelPicked: single && (picked[0].thread_type === "channel" || picked[0].thread_type === "team")
    /// Whether the link chosen opens the file for a member without access:
    /// anyone's does, the organization's for all but guests, and "People
    /// currently in this chat" for a chat's.
    function linkOpensFor(m) { return scope === 0 || (scope === 1 && !m.guest) || (scope === 4 && !channelPicked) }
    readonly property var shutOut: single && members ? members.no_access.filter(m => !linkOpensFor(m)) : []
    readonly property string membersLine: checkingMembers && !linkOpensFor({ guest: true }) ? qsTr("Checking permissions ...", "files:kaglmd94z")
        : shutOut.length ? (grantFailed ? qsTr("Permissions not granted", "files:k8zccvpny") : qsTr("Some people can't access this item.", "files:kb113w2zk"))
        : grantLimit && !linkOpensFor({ guest: false }) ? qsTr("Only %1 people in this chat will get access. Others will have to request access.", "files:k3bgguktc").arg(grantLimit) : ""
    onMembersLineChanged: if (opened && membersLine) speak(membersLine)
    onScopeChanged: checkMembers()
    function forgetMembers() { memberRun++; membersAsked = false; checkingMembers = false; members = null; granting = false; grantFailed = false; grantLimit = 0 }
    function checkMembers() {
        if (!single || membersAsked || linkOpensFor({ guest: true })) return
        membersAsked = true; checkingMembers = true
        Backends.files.shareAction(memberTag + "members", JSON.stringify(item), JSON.stringify({ target: picked[0] }))
    }
    /// Give access: a chat's or channel's members can view the file from now
    /// on (no more than that, whatever the link lets people do); for picked
    /// people it opens Link settings.
    function giveAccess() {
        if (granting) return
        if (!single) { outside.openLinkSettings(item, fileName, fileType, scope, edit, expiration, password); return }
        if (!shutOut.length) return
        granting = true; grantFailed = false; grantedTo = shutOut
        Backends.files.shareAction(memberTag + "grant", JSON.stringify(item), JSON.stringify({ people: grantedTo }))
    }
    function grantDone(ok) {
        granting = false
        if (!ok) { grantFailed = true; return }
        // (The button goes: the focus moves on to the message.)
        if (giveBtn.activeFocus) note.forceActiveFocus()
        grantLimit = members.limit
        members = { no_access: members.no_access.filter(m => !grantedTo.some(g => g.oid === m.oid)), limit: members.limit }
    }
    function org() { return info ? info.tenant : qsTr("your organization") }
    function linkLine() {
        return scope === 3 ? qsTr("People with existing access can use the link")
             : scope === 0 ? (edit ? qsTr("Anyone with the link can edit") : qsTr("Anyone with the link can view"))
             : scope === 1 ? (edit ? qsTr("People in %1 with the link can edit") : qsTr("People in %1 with the link can view")).arg(org())
             : edit ? qsTr("Specific people with the link can edit") : qsTr("Specific people with the link can view")
    }
    function copyLink() {
        error = ""
        if (scope === 3) { if (info) { Backends.core.copyText(info.direct_url); Backends.core.statusText = qsTr("Link copied") } return }
        Backends.files.shareAction("sf:copy", JSON.stringify(item), JSON.stringify({ scope: scope, edit: edit, expiration: expiration, password: password }))
    }
    function share() {
        if (!picked.length || sharing || granting) return
        error = ""; sharing = true
        if (scope === 3) post(info ? info.direct_url : objectUrl, "")
        else Backends.files.shareAction("sf:link", JSON.stringify(item), JSON.stringify({ scope: scope, edit: edit, expiration: expiration, password: password }))
    }
    function post(url, shareId) {
        Backends.files.shareAction("sf:post", JSON.stringify(item), JSON.stringify({
            targets: picked, note: note.getText(0, note.length), note_html: note.length ? rich.exportHtml() : "",
            file: { name: fileName, object_url: objectUrl, share_url: url, share_id: shareId }
        }))
    }
    function bolded(name) {
        const q = query.trim()
        if (!q) return root.th.esc(name || "")
        const re = new RegExp("(^|\\b)(" + q.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") + ")", "gi")
        return root.th.escMarked(name || "", re, "$1<b>$2</b>")
    }
    function fileIcon() {
        const t = String(fileType || fileName.split(".").pop()).toLowerCase()
        const k = t === "doc" || t === "docx" ? "docx" : t === "xls" || t === "xlsx" ? "xlsx" : t === "ppt" || t === "pptx" ? "pptx" : t === "pdf" ? "pdf"
                : t === "one" || t === "onetoc2" ? "one" : t === "loop" || t === "fluid" ? "loop" : t === "txt" ? "txt" : ["png", "jpg", "jpeg", "gif", "bmp", "webp"].indexOf(t) >= 0 ? "photo" : "genericfile"
        return "ft-" + k + "-32"
    }

    // A recipient's picture: a person's, a meeting's calendar, a team's or
    // channel's team picture, a group chat's people.
    component Picture: Avatar {
        property var who: null
        name: who ? (who.plain_name || who.name) : ""
        photoId: !who ? "" : who.kind === "person" ? Mri.work(who.oid) : who.group ? "team:" + who.group : ""
        meeting: !!who && who.thread_type === "Meeting"
        group: !!who && who.kind === "chat" && !who.group && who.thread_type !== "Meeting"
        square: !!who && !!who.group
    }

    Text { x: 32.67; y: 32.67; height: 28; verticalAlignment: Text.AlignVCenter; text: qsTr("Share this file"); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text }
    Text { x: 32.67; y: 60.67; height: 28; verticalAlignment: Text.AlignVCenter; text: qsTr("You can share to any chat or channel."); font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary }
    Rectangle {
        id: moreBtn
        x: 495.33; y: 36.67; width: 32; height: 31.33; radius: 4
        color: mbh.hovered || moreMenu.visible ? root.th.hover : "transparent"
        FluentIcon { anchors.centerIn: parent; size: 20; name: "more-horizontal-20"; color: root.th.onFill(moreBtn, root.th.textStrong) }
        HoverHandler { id: mbh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: moreMenu.open() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("More actions")
        MenuPopup {
            id: moreMenu
            x: parent.width - width; y: parent.height + 4
            items: [{ label: qsTr("Share outside Teams"), icon: "share-20" }]
            onPicked: { close(); const it = root.item, n = root.fileName, t = root.fileType; root.close(); outside.openFor(it, n, t) }
        }
    }
    Rectangle {
        id: hcFill1
        x: 527.33; y: 32.67; width: 40; height: 39.33; radius: 4
        color: clh.hovered ? root.th.hover : "transparent"
        FluentIcon { anchors.centerIn: parent; size: 24; name: "dismiss-20"; color: root.th.onFill(hcFill1, root.th.textStrong) }
        HoverHandler { id: clh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.close() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Close")
    }

    // Recipients.
    Row {
        x: 32.67; y: 114.67
        Text { text: qsTr("Add recipients"); font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
        Text { leftPadding: 4; text: "*"; font.family: root.th.font; font.pixelSize: 12; color: root.th.pick("#D13438", "#F1707B", "#FFFFFF") }
    }
    Rectangle {
        id: picker
        x: 32.67; y: 134.67; width: 534.67; height: root.picked.length ? Math.max(38.67, pillFlow.height + 12) : 33.33
        radius: 4; color: root.th.pick("#F0F0F0", "#1F1F1F", "#000000")
        Flow {
            id: pillFlow
            x: 12; y: 6; width: parent.width - 24; spacing: 4
            Repeater {
                model: root.picked
                Rectangle {
                    id: pill
                    required property var modelData
                    required property int index
                    width: pillName.implicitWidth + 31 + 4 + 19; height: 25.33; radius: 12.67; color: root.th.surface
                    Picture { x: 1; y: 0.67; size: 24; who: pill.modelData }
                    Text { id: pillName; x: 33; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: (pill.modelData.plain_name || pill.modelData.name); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    Item {
                        x: parent.width - 19; width: 19; height: parent.height
                        FluentIcon { anchors.centerIn: parent; size: 12; name: "dismiss-20"; color: root.th.textStrong }
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.unpick(pill.index) }
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Remove %1").arg(pill.modelData.name)
                    }
                }
            }
            TextInput {
                id: pickerInput
                width: Math.max(120, pillFlow.width - (root.picked.length ? 140 : 0)); height: root.picked.length ? 25.33 : 21.33
                verticalAlignment: TextInput.AlignVCenter
                font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                clip: true
                onTextChanged: {
                    root.query = text
                    if (text.trim().length) Backends.files.shareAction("sf:recipients", "{}", JSON.stringify({ query: text.trim() }))
                    else root.found = []
                }
                Keys.onReturnPressed: if (root.suggestions.length) root.pick(root.suggestions[0])
                Keys.onPressed: e => { if (e.key === Qt.Key_Backspace && !text && root.picked.length) { root.unpick(root.picked.length - 1); e.accepted = true } }
                Text { visible: !parent.text && !root.picked.length; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Enter name, email, group or tag"); font: parent.font; color: root.th.textSecondary }
                Accessible.role: Accessible.EditableText
                Accessible.name: qsTr("Enter name, email, group or tag")
            }
        }
        Rectangle { visible: pickerInput.activeFocus; anchors.bottom: parent.bottom; width: parent.width; height: 2; radius: 1; color: root.th.brand }
        TapHandler { onTapped: pickerInput.forceActiveFocus() }
    }

    // (In the gap above "Message preview": nothing moves when it shows.)
    Text {
        id: leftOutText
        objectName: "leftOutLine"
        visible: !!text
        x: picker.x; y: picker.y + picker.height + 4; width: picker.width
        wrapMode: Text.Wrap; maximumLineCount: 2; elide: Text.ElideRight; textFormat: Text.PlainText
        text: root.leftOutLine; font.family: root.th.font; font.pixelSize: 12; color: root.th.text
        Accessible.role: Accessible.AlertMessage
        Accessible.name: text
    }

    // The message, and the file.
    Text { x: 32.67; y: picker.y + picker.height + 37.33; text: qsTr("Message preview"); font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
    Rectangle {
        id: preview
        x: 32.67; y: picker.y + picker.height + 57.33; width: 534.67; height: 329.33 + (root.formatting ? 20.67 : 0)
        radius: 6; color: root.th.pick("#F5F5F5", "#141414", "#000000"); border.width: 0.67; border.color: root.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF")
        clip: true
        Rectangle { visible: note.activeFocus; anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: 2; radius: 1; color: root.th.brand; z: 2 }
        // Teams' formatting bar (458 for its buttons, no Discard), at 6.67, 9.67.
        FormatBar {
            id: fmtBar
            visible: root.formatting
            x: 0.67; y: 0.67; width: 490; tierWidth: 640
            discard: false
            st: root.richState
            selectedText: note.selectedText
            onCommand: (op, arg) => { rich.apply(note.selectionStart, note.selectionEnd, op, arg || ""); note.forceActiveFocus(); root.refreshRichState() }
            onUndoRequested: { note.undo(); note.forceActiveFocus() }
            onRedoRequested: { note.redo(); note.forceActiveFocus() }
        }
        TextEdit {
            id: note
            // A pasted emoji's or sticker's picture, asked by netguard.cpp.
            function ostPicture(url) { return Backends.core.boxPicture(url) }
            x: 12.67; y: root.formatting ? 43.67 : 10; width: parent.width - 28.67
            wrapMode: TextEdit.Wrap; textFormat: TextEdit.RichText
            selectByMouse: true; selectionColor: root.th.selectionFill; selectedTextColor: root.th.text
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
            // The format bar is reached by keyboard (TASK-0857): the box is a Tab
            // stop, it keeps its selection while the bar has the focus (a TextEdit
            // otherwise drops it, and Bold by Enter would bold nothing), and Tab or
            // Shift+Tab leave it, as the compose box's do: no tab character goes in.
            activeFocusOnTab: true; persistentSelection: true
            Keys.onTabPressed: event => { if (event.modifiers & Qt.ControlModifier) { event.accepted = false; return } const to = note.nextItemInFocusChain(!(event.modifiers & Qt.ShiftModifier)); if (to && to !== note) to.forceActiveFocus((event.modifiers & Qt.ShiftModifier) ? Qt.BacktabFocusReason : Qt.TabFocusReason) }
            Keys.onBacktabPressed: event => { if (event.modifiers & Qt.ControlModifier) { event.accepted = false; return } const to = note.nextItemInFocusChain(false); if (to && to !== note) to.forceActiveFocus(Qt.BacktabFocusReason) }
            onCursorPositionChanged: root.refreshRichState()
            onTextChanged: root.refreshRichState()
            RichText { id: rich }
            // A rich-text editor's text is never empty (it is HTML): its length is.
            Text { visible: note.length === 0; text: qsTr("Add a message (optional)"); font: parent.font; color: root.th.textSecondary }
            Accessible.role: Accessible.EditableText
            Accessible.name: qsTr("Add a message (optional)")
        }
        // The file card.
        Rectangle {
            x: 13.67; y: Math.max(42.67, note.y + note.height + 12.67); width: 320; height: 236
            radius: 6; color: root.th.surface; border.width: 0.67; border.color: root.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF")
            clip: true
            Rectangle { width: parent.width; height: 56.67; radius: 6; color: root.th.pick("#FAFAFA", "#1A1A1A", "#000000") }
            FluentIcon { x: 16.67; y: 12.67; size: 32; name: root.fileIcon() }
            Text { x: 60.67; y: 11; width: 240; height: 16; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.fileName; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
            Text {
                x: 60.67; y: 25.67; width: 240; height: 20; elide: Text.ElideRight
                textFormat: Text.PlainText
                text: root.linkLine(); font.family: root.th.font; font.pixelSize: 12; color: root.th.textStrong
                font.underline: llh.hovered
                HoverHandler { id: llh; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: outside.openLinkSettings(root.item, root.fileName, root.fileType, root.scope, root.edit, root.expiration, root.password) }
                Accessible.role: Accessible.Button
                Accessible.name: text
            }
            Rectangle { y: 56.67; width: parent.width; height: root.th.tableBorder; color: root.th.divider }
            // A recipient, or some of the chat's members, can't open it.
            Rectangle {
                id: warn
                readonly property bool alarm: root.blocked || root.shutOut.length > 0
                visible: root.blocked || !!root.membersLine
                y: 57.33; width: parent.width; height: Math.max(32, warnText.implicitHeight + 8)
                color: alarm ? root.th.pick("#FDF3F4", "#3F1011", "#000000") : root.th.pick("#F0F0F0", "#1F1F1F", "#000000")
                Text {
                    id: warnText
                    x: 8; width: parent.width - 16 - (giveBtn.visible ? giveBtn.width + 8 : 0); anchors.verticalCenter: parent.verticalCenter
                    wrapMode: Text.Wrap; textFormat: Text.PlainText
                    text: root.blocked ? qsTr("The recipient can’t access this item") : root.membersLine
                    font.family: root.th.font; font.pixelSize: 10; color: root.th.text
                    // (Spoken by onMembersLineChanged: its text changes in place.)
                    Accessible.role: Accessible.StaticText
                    Accessible.name: text
                }
                Rectangle {
                    id: giveBtn
                    visible: warn.alarm
                    anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter
                    width: gaText.implicitWidth + 16; height: 21.33; radius: 4
                    color: gah.hovered ? root.th.hover : root.th.surface
                    border.width: activeFocus ? 2 : 0.67; border.color: activeFocus ? root.th.text : root.th.pick("#D1D1D1", "#666666", "#FFFFFF")
                    Text { id: gaText; anchors.centerIn: parent; text: qsTr("Give access"); font.family: root.th.font; font.pixelSize: 10; color: root.granting ? root.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F") : root.th.onFill(giveBtn, root.th.text) }
                    HoverHandler { id: gah; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.giveAccess() }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: root.giveAccess()
                    Keys.onEnterPressed: root.giveAccess()
                    Keys.onSpacePressed: root.giveAccess()
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Give access")
                    Accessible.onPressAction: root.giveAccess()
                }
            }
            Rectangle {
                y: 57.33 + (warn.visible ? warn.height : 0); width: parent.width; height: parent.height - y
                color: root.th.pick("#F5F5F5", "#2E2E2E", "#000000")
                clip: true
                Image { id: pimg; width: parent.width; height: parent.height; fillMode: Image.PreserveAspectCrop; verticalAlignment: Image.AlignTop; asynchronous: true; source: root.thumb }
                FluentIcon { visible: pimg.status !== Image.Ready; anchors.centerIn: parent; size: 32; name: "ft-genericfile-32" }
            }
            Accessible.role: Accessible.Grouping
            Accessible.name: root.fileName
        }
        // Format (Show / Hide Formatting option).
        Rectangle {
            id: hcFill3
            x: parent.width - 8 - 64; y: parent.height - 36.67; width: 32; height: 32; radius: 4
            color: fmh.hovered ? root.th.hover : "transparent"
            FluentIcon { anchors.centerIn: parent; size: 20; name: "format-20"; color: root.th.onFill(hcFill3, root.formatting ? root.th.brand : root.th.textStrong) }
            HoverHandler { id: fmh; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: { root.formatting = !root.formatting; note.forceActiveFocus() } }
            Accessible.role: Accessible.Button
            Accessible.name: root.formatting ? qsTr("Hide Formatting options") : qsTr("Show Formatting options")
        }
        Rectangle {
            id: hcFill4
            x: parent.width - 8 - 32; y: parent.height - 36.67; width: 32; height: 32; radius: 4
            color: emh.hovered ? root.th.hover : "transparent"
            FluentIcon { anchors.centerIn: parent; size: 20; name: "emoji-20"; color: root.th.onFill(hcFill4, root.th.textStrong) }
            HoverHandler { id: emh; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: noteEmoji.open() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Emoji, GIFs and Stickers")
            EmojiPicker { id: noteEmoji; y: -height - 4; x: parent.width - width; onPicked: e => { note.insert(note.cursorPosition, e); close(); note.forceActiveFocus() } }
        }
    }
    Text {
        visible: !!root.error
        x: 32.67; y: preview.y + preview.height + 6; width: 534.67; elide: Text.ElideRight
        textFormat: Text.PlainText
        text: root.error; font.family: root.th.font; font.pixelSize: 12; color: root.th.pick("#C4314B", "#F1707B", "#FFFFFF")
    }

    // Copy link, Share.
    Row {
        x: 367.33; y: preview.y + preview.height + 24; spacing: 8
        Rectangle {
            id: hcFill5
            width: 96; height: 31.33; radius: 4
            color: cph.hovered ? root.th.hover : root.th.surface; border.width: 0.67; border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF")
            Text { anchors.centerIn: parent; text: qsTr("Copy link"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill5, root.th.text) }
            HoverHandler { id: cph; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.copyLink() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Copy link")
        }
        Rectangle {
            id: hcFill6
            readonly property bool on: root.picked.length > 0 && !root.sharing && !root.granting
            width: 96; height: 31.33; radius: 4
            color: !on ? root.th.pick("#F0F0F0", "#2E2E2E", "#000000") : shh.hovered ? root.th.brandHover : root.th.checkedFill
            Text { anchors.centerIn: parent; text: qsTr("Share"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill6, parent.on ? "white" : root.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
            HoverHandler { id: shh; cursorShape: parent.on ? Qt.PointingHandCursor : Qt.ArrowCursor }
            TapHandler { enabled: parent.on; onTapped: root.share() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Share")
        }
    }

    // The suggestions, over everything under the picker.
    Rectangle {
        objectName: "suggestionList"
        visible: root.suggestions.length > 0 && pickerInput.activeFocus
        x: picker.x; y: picker.y + picker.height + 4; width: picker.width
        height: Math.min(225, root.suggestions.length * 52 + 4)
        radius: 4; color: root.th.surface
        FluentSurface { anchors.fill: parent; depth: 16; radius: 4; color: root.th.surface; z: -1 }
        ListView {
            x: 4; y: 4; width: parent.width - 8; height: parent.height - 4; clip: true; spacing: 2
            boundsBehavior: Flickable.StopAtBounds
            model: root.suggestions
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                id: sug
                required property var modelData
                width: ListView.view.width - 10; height: 50; radius: 4
                color: sgh.hovered ? root.th.hover : "transparent"
                Picture { x: 12; y: 9; size: 32; who: sug.modelData }
                Column {
                    x: 60; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 72
                    Text { width: parent.width; elide: Text.ElideRight; textFormat: Text.StyledText; text: root.bolded(sug.modelData.name); font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(sug, root.th.textStrong) }
                    Text { visible: !!sug.modelData.sub; width: parent.width; elide: Text.ElideRight; textFormat: Text.StyledText; text: root.bolded(sug.modelData.sub); font.family: root.th.font; font.pixelSize: 12; color: root.th.onFill(sug, root.th.textSecondary) }
                }
                HoverHandler { id: sgh; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.pick(sug.modelData) }
                Accessible.role: Accessible.ListItem
                Accessible.name: modelData.name + (modelData.sub ? ", " + modelData.sub : "")
            }
        }
    }

    // OneDrive's dialog: Share outside Teams, and Link settings for the
    // link line and Give access.
    OneDriveShare {
        id: outside
        onLinkChosen: (s, e, x, p) => { root.linkTouched = true; root.scope = s; root.edit = e; root.expiration = x; root.password = p }
    }

    function refreshRichState() { try { richState = JSON.parse(rich.state(note.cursorPosition)) } catch (e) { richState = ({}) } }

    // Test hooks.
    function formatForTest(op) { formatting = true; note.selectAll(); rich.apply(note.selectionStart, note.selectionEnd, op, ""); refreshRichState() }
    function typeForTest(q) { pickerInput.forceActiveFocus(); pickerInput.text = q }
    function pickForTest(name) { const s = suggestions.find(x => x.name === name); if (s) pick(s); return !!s }
    function noteForTest(t) { note.text = t }
    function noteHtmlForTest() { return rich.exportHtml() }
    function giveForTest() { return giveBtn }
    function linkForTest(s, e) { scope = s; edit = e }
    function stateForTest() { return { picked: picked.map(p => p.name), suggestions: suggestions.map(s => s.name + " | " + s.sub), blocked: blocked, scope: scope, line: linkLine(), error: error, spoken: spoken, sharing: sharing, bar: warn.visible ? warnText.text : "", give: giveBtn.visible } }
}
