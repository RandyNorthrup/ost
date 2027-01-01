// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop

// The calls ringing in: each one's toast, and the ringer. One is the ringing
// call (callState "ringing"); a second is the waiting call (callWaitingJson),
// over the call you're in (Teams' call waiting, TASK-0502) or beside the
// first while that still rings (TASK-1138: Teams 26334 shows a toast for
// each, and rings as long as one is left). A toast is its call's (`key`):
// when the first call goes, or the second is accepted, the calls change
// places in the backend and each toast stays as it is. Main.qml has one, and
// takes the toasts' buttons to the backend.
Item {
    id: root
    visible: false
    /// The in-app banners the toasts go to.
    required property NotificationBanners banners
    /// A Teams Rooms device rings on its home screen instead.
    property bool roomMode: false

    readonly property bool ringing: !!Backends.call && Backends.call.callState === "ringing"
    readonly property var ringingToast: Backends.call && Backends.call.callToastJson ? JSON.parse(Backends.call.callToastJson) : null
    readonly property var waitingCall: Backends.call && Backends.call.callWaitingJson ? JSON.parse(Backends.call.callWaitingJson) : null
    /// The toasts on show, and the calls whose toast was dismissed (Ignore:
    /// it stops ringing here, and isn't declined), by toast id.
    property var toasted: []
    property var ignored: []
    /// The toasts saying who took the call, each with the timer that ends it.
    /// (Written in place: no object literal, see qml_maps.test.mjs.)
    readonly property var answered: Object.create(null)

    /// Teams' ringtone while a call rings (Settings ▸ Calls ▸ Choose a
    /// ringtone for you; Ring by default).
    readonly property string ringtone: {
        // A call waiting over the call you're in beeps instead (Teams'
        // getRingtoneAssetUrl: ECS enableCallWaitingRingtone, on by default,
        // and any call active: beep.mp3, its 5 s looped; TASK-0606).
        if (waitingCall && !ringing && Backends.core.ecsSetting("calling", "enableCallWaitingRingtone") !== "false") return "Beep"
        let s = {}
        try { s = JSON.parse(Backends.settings.settingsJson || "{}") } catch (e) {}
        const list = (((s.mt || {}).voice || {}).ringtoneSettings || {}).assignments
        // A forwarded or delegated call rings with its own choice (Teams'
        // getRingtoneCallType: CallGroup, Delegate; "Ring" unless chosen).
        const toast = waitingCall && (!ringing || ignored.indexOf(toastId(ringingToast, "call")) >= 0) ? waitingCall.toast : ringingToast
        const kind = toast && toast.ringtone ? toast.ringtone : "Regular"
        const own = list && list.ringToneAssignments ? list.ringToneAssignments.find(a => a.type === kind) : null
        return own && own.value ? own.value : "Ring"
    }

    /// (`key`: the invitation's own, in incoming_toast_json. A call's id isn't
    /// it: not every call has one.)
    function toastId(toast, without) { return toast && toast.key ? "call:" + toast.key : without }

    /// Teams' toast for a ringing call (TASK-0606): its lines under the
    /// picture, and the header naming who forwarded or transferred it, the
    /// delegator or the queue (the push may give only their id: the name is
    /// looked up, and the toast grows by the header once it's known).
    function callToast(base, ctx) {
        const c = ctx || {}
        let name = c.headerName || ""
        if (!name && c.headerMri) {
            let names = {}
            try { names = JSON.parse(Backends.core.peopleNamesJson || "{}") } catch (e) {}
            const key = Object.keys(names).find(k => k.toLowerCase() === c.headerMri.toLowerCase())
            name = key ? names[key] : ""
            if (!name) Backends.core.resolveNames(JSON.stringify([c.headerMri]))
        }
        base.header = c.headerTitle && name ? { title: c.headerTitle, name: name, mri: c.headerMri || "" } : null
        base.subtitle = c.subtitle || ""
        if (c.title) base.title = c.title
        if (c.callerMri) base.senderMri = c.callerMri
        base.videoAllowed = c.videoAllowed !== false
        return base
    }
    function ringingCallToast() {
        const call = Backends.call
        return callToast({ id: toastId(ringingToast, "call"), kind: "call", title: call.callPeer, senderMri: call.callPeerId, video: call.callVideoOffered, silent: true }, ringingToast)
    }
    /// The toasts and the ringer as the calls are now.
    function refresh() {
        if (!Backends.call) return
        const want = []
        const rings = []
        // (A call changing places is both for a moment: one toast. As the
        // waiting one its toast has all its lines itself.)
        if (waitingCall) {
            const id = toastId(waitingCall.toast, "waiting")
            rings.push(id)
            want.push(callToast({ id: id, kind: "call", waiting: true, title: waitingCall.name, senderMri: waitingCall.id, video: waitingCall.video, silent: true }, waitingCall.toast))
        }
        if (ringing && rings.indexOf(toastId(ringingToast, "call")) < 0) {
            rings.push(toastId(ringingToast, "call"))
            if (!roomMode) want.push(ringingCallToast())
        }
        const kept = ignored.filter(id => rings.indexOf(id) >= 0)
        if (kept.length !== ignored.length) ignored = kept
        const show = want.filter(t => kept.indexOf(t.id) < 0)
        const gone = toasted.filter(id => !show.some(t => t.id === id))
        toasted = show.map(t => t.id)
        for (const id of gone) if (!answered[id]) banners.dismiss(id)
        for (const t of show) banners.add(t)
        Backends.call.setRinger(rings.some(id => kept.indexOf(id) < 0))
    }
    /// The toast's dismiss button: that call stops ringing here.
    function ignore(id) {
        ignored = ignored.concat([id])
        refresh()
    }
    onRingingChanged: {
        // A queue's call someone else took: its toast says who for 4 s
        // (TASK-0628), with no buttons.
        if (!ringing && ringingToast && ringingToast.answered && !roomMode) {
            const t = ringingCallToast()
            t.answered = ringingToast.answered
            if (!answered[t.id]) answered[t.id] = answeredFor.createObject(root, { toast: t.id })
            answered[t.id].restart()
            banners.add(t)
        }
        refresh()
    }
    onRingingToastChanged: if (ringing) refresh()
    onWaitingCallChanged: refresh()
    // (One for each: two of a queue's calls can be taken within the 4 s.)
    Component {
        id: answeredFor
        Timer {
            required property string toast
            interval: 4000
            onTriggered: {
                delete root.answered[toast]
                if (root.toasted.indexOf(toast) < 0) root.banners.dismiss(toast)
                destroy()
            }
        }
    }
    Connections {
        target: Backends.call
        // A video call is often known only after it starts ringing.
        function onCallVideoOfferedChanged() { if (root.ringing) root.refresh() }
    }
    Connections {
        target: Backends.core
        // A header's name looked up while it rings.
        function onPeopleNamesJsonChanged() {
            const nameless = toast => !!toast && !!toast.headerMri && !toast.headerName
            if (root.ringing && nameless(root.ringingToast) || root.waitingCall && nameless(root.waitingCall.toast)) root.refresh()
        }
    }
}
