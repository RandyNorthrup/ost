import QtQuick

// Teams' Record video clip for a window's compose boxes: the recorder,
// opened for the box that asked; its clip goes into that box and is stored
// at once (Teams uploads it as the recorder closes). A conversation view
// has one, and a channel in a window of its own has its own, so the
// recorder opens over that window (TASK-0434).
Item {
    id: root
    /// The conversation a recorded clip is stored for.
    property string chat: ""
    /// The box filled when none asked: the view's own compose box.
    property Item defaultBox: null
    /// The box the recorder fills: the view's own, a reply box or a
    /// message's edit box (Teams' edit box ▸ Actions and apps ▸ Record
    /// video clip).
    property Item clipBox: null
    /// The boxes whose clips are being rendered or stored (several reply
    /// boxes can each be waiting for theirs, TASK-0420); a result goes to
    /// the box whose clip it is.
    property var clipWaiting: []
    /// The boxes given a clip (a closing window's are discarded).
    property var filled: []
    /// A box's clip was stored (it can be sent now).
    signal stored(Item box)
    readonly property alias recorder: clipRecorder

    /// Record a clip for `box`.
    function recordFor(box) {
        root.clipBox = box
        clipRecorder.openFor(root.chat)
    }
    function clipWaitingFor(box) { if (box && root.clipWaiting.indexOf(box) < 0) root.clipWaiting = root.clipWaiting.concat([box]) }
    function clipDone(box) { root.clipWaiting = root.clipWaiting.filter(b => b !== box) }
    function clipBoxes() { return [root.clipBox || root.defaultBox].concat(root.clipWaiting).filter(b => !!b && !!b.clip) }
    /// A clip taken out of a box (its recordings deleted).
    function dropClip(box) {
        root.clipDone(box)
        if (!box || !box.clip) return
        if (box.clip.path) backend.removeRecorderFile(box.clip.path)
        if (box.clip.spec) for (const sg of box.clip.spec.segments) backend.removeRecorderFile(sg.path)
        box.clip = null
    }
    /// The view is closing: a recording under way and the clips its boxes
    /// still hold are deleted (the boxes go with it).
    function discardAll() {
        if (clipRecorder.opened) { clipRecorder.reset(); clipRecorder.close() }
        for (const b of root.filled) if (b && b.clip) root.dropClip(b)
        root.filled = []
        root.clipWaiting = []
    }
    /// A box's clip rendered or stored again (after it failed).
    function retryClip(box) {
        root.clipBox = box
        box.clip = Object.assign({}, box.clip, { uploading: true, error: "", rendering: !box.clip.path })
        root.clipWaitingFor(box)
        if (box.clip.path) backend.videoClipUpload(root.chat, box.clip.path, box.clip.thumb)
        else backend.renderClip(JSON.stringify(box.clip.spec))
    }

    VideoClipRecorder {
        id: clipRecorder
        onFinished: clip => {
            const box = root.clipBox || root.defaultBox
            if (!box) return
            box.clip = Object.assign({}, clip, { uploading: true, id: "", url: "", rendering: !!clip.spec })
            root.clipWaitingFor(box)
            if (root.filled.indexOf(box) < 0) root.filled = root.filled.concat([box])
            // An edited clip is made into one file first (Teams' recorder
            // does the same before it hands the clip over).
            if (clip.spec) backend.renderClip(JSON.stringify(clip.spec))
            else backend.videoClipUpload(root.chat, clip.path, clip.thumb)
        }
    }
    Connections {
        target: backend
        function onClipRendered(json) {
            // (The box whose clip it is: its first recording, told back.)
            const r = JSON.parse(json)
            const first = c => c.spec && c.spec.segments && c.spec.segments.length ? String(c.spec.segments[0].path) : ""
            const box = root.clipBoxes().find(b => b.clip.rendering && (!r.source || first(b.clip) === r.source))
            if (!box) return
            if (r.error) { console.warn("CLIP render failed", r.error); box.clip = Object.assign({}, box.clip, { uploading: false, rendering: false, error: r.error }); root.clipDone(box); return }
            // The parts' recordings are no longer needed.
            for (const sg of box.clip.spec.segments) backend.removeRecorderFile(sg.path)
            box.clip = Object.assign({}, box.clip, { rendering: false, path: r.path, duration: r.duration })
            backend.videoClipUpload(root.chat, r.path, box.clip.thumb)
        }
        function onVideoClipUploaded(path, json) {
            const box = root.clipBoxes().find(b => b.clip.path === path)
            if (!box) return
            root.clipDone(box)
            const r = JSON.parse(json)
            if (r.error) { console.warn("CLIP upload failed", r.error); box.clip = Object.assign({}, box.clip, { uploading: false, error: r.error }); return }
            box.clip = Object.assign({}, box.clip, { uploading: false, id: r.id, url: r.url })
            console.info("CLIP stored", box === root.defaultBox ? "compose" : "edit")
            root.stored(box)
        }
    }
}
