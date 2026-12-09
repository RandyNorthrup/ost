// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// Your video effects as every view shows them (Camera ▾, the pre-join
// picker, the Video effects and settings pane): the background, the blur
// kind, Adjust brightness, Soft focus, Denoising and Mirror my video. They are
// settings, so they persist; backend applies them to the camera as they
// change (src/video_effects.rs). Teams' catalog is loaded on first use.
QtObject {
    id: fx
    /// "none", "blur", a catalog id or one of your uploads' uuid.
    property string background: settingsBackend.setting("videoBackground") || "none"
    property string blurKind: settingsBackend.setting("videoBlur") === "portrait" ? "portrait" : "standard"
    property bool brightness: settingsBackend.setting("adjustBrightness") === "true"
    property bool softFocus: settingsBackend.setting("softFocus") === "true"
    /// Teams' Denoising: on unless you turn it off. Like Teams' (a device
    /// setting, its videoDenoisingEnabled) it stays on this device.
    property bool denoising: settingsBackend.setting("videoDenoising") !== "false"
    /// Teams mirrors your own preview unless you turn it off.
    property bool mirror: settingsBackend.setting("mirrorMyVideo") !== "false"
    property var catalog: []
    /// Your own backgrounds (Add new), oldest first: [{id, thumb}].
    property var uploads: []
    /// The chosen filter (Teams' Custom Filters app), "" for none.
    property string filter: settingsBackend.setting("videoFilter") || ""
    /// The app's page and filters: {url, filters: [{id, name, category,
    /// thumb}]}.
    property var filters: ({})
    /// Teams' quick-picker filters (videoEffectsQuickPickerFilters, the
    /// Custom Filters ones: Sweet, Animated purple gradient, Blue waves).
    readonly property var quickFilterIds: ["a0d54440-381e-4328-baf9-bf0323b4b39c", "8e94f1b1-4eca-49a2-96ba-80485b8d17e9", "b46b3bf9-f679-4547-9787-e5731deb6fc5"]
    readonly property var quickFilters: (filters.filters || []).filter(f => quickFilterIds.indexOf(f.id) >= 0)
        .sort((a, b) => quickFilterIds.indexOf(a.id) - quickFilterIds.indexOf(b.id))

    function load() {
        if (catalog.length === 0) catalog = JSON.parse(callBackend.videoBackgrounds())
        uploads = JSON.parse(callBackend.videoUploads())
        if (!filters.url) filters = JSON.parse(callBackend.videoFilters())
    }
    property Connections watch: Connections {
        target: callBackend
        function onVideoBackgroundsReady() { fx.catalog = JSON.parse(callBackend.videoBackgrounds()) }
        function onVideoFiltersReady() { fx.filters = JSON.parse(callBackend.videoFilters()) }
    }
    // A filter chosen in an earlier run needs the app's page.
    Component.onCompleted: if (filter.length > 0) filters = JSON.parse(callBackend.videoFilters())
    function setFilter(id) {
        filter = id
        settingsBackend.setSetting("videoFilter", id)
    }

    function setBackground(id) {
        background = id
        settingsBackend.setSetting("videoBackground", id)
    }
    function setBlur(kind) {
        blurKind = kind
        settingsBackend.setSetting("videoBlur", kind)
        setBackground("blur")
    }
    function setBrightness(on) { brightness = on; settingsBackend.setSetting("adjustBrightness", on ? "true" : "false") }
    function setSoftFocus(on) { softFocus = on; settingsBackend.setSetting("softFocus", on ? "true" : "false") }
    function setDenoising(on) { denoising = on; settingsBackend.setSetting("videoDenoising", on ? "true" : "false") }
    /// Teams' Green Screen (Settings ▸ Devices) and your backdrop colour
    /// ("#RRGGBB", "" until you pick one: then the detected one is used).
    property bool greenScreen: settingsBackend.setting("greenScreen") === "true"
    property string greenScreenColor: settingsBackend.setting("greenScreenColor") || ""
    property string detectedColor: ""
    function setGreenScreen(on) { greenScreen = on; settingsBackend.setSetting("greenScreen", on ? "true" : "false") }
    function setGreenScreenColor(c) { greenScreenColor = c; settingsBackend.setSetting("greenScreenColor", c) }
    function setMirror(on) { mirror = on; settingsBackend.setSetting("mirrorMyVideo", on ? "true" : "false") }
    /// Teams' Add new with the chosen file's URL: the picture becomes one
    /// of your backgrounds and is applied. Teams' message for the banner.
    /// The picture is read on a worker; `done` gets the message.
    function addUpload(url, done) {
        const path = decodeURIComponent(String(url).replace(/^file:\/\//, ""))
        const tag = "videoBackgroundAdd:" + (++addSeq)
        addPending[tag] = done || null
        callBackend.addVideoBackground(path, tag)
    }
    property int addSeq: 0
    property var addPending: Object.create(null)
    property Connections addReplies: Connections {
        target: backend
        function onEventsReply(id, json) {
            if (id.indexOf("videoBackgroundAdd:") !== 0 || !(id in fx.addPending)) return
            const done = fx.addPending[id]
            delete fx.addPending[id]
            let r = {}
            try { r = JSON.parse(json) } catch (e) { r = { error: qsTr("Couldn't add background.") } }
            let msg = r.error || ""
            if (!r.error) {
                fx.uploads = JSON.parse(callBackend.videoUploads())
                fx.setBackground(r.id)
                msg = qsTr("Background added.")
            }
            if (done) done(msg)
        }
    }
    function removeUpload(id) {
        if (!callBackend.removeVideoBackground(id)) return qsTr("Couldn't remove background.")
        uploads = JSON.parse(callBackend.videoUploads())
        if (background === id) setBackground("none")
        return qsTr("Background removed.")
    }
    readonly property string blurLabel: blurKind === "portrait" ? qsTr("Portrait blur") : qsTr("Standard blur")

    // Teams' avatars (its Avatars app, hosted by AvatarHost): the avatar
    // and background chosen, kept as Teams keeps your last used one
    // (lastUsedAvatarFilter {appId, filterId, imageId}); whether the avatar
    // is the camera (Teams' avatar mode, its virtual camera).
    readonly property var lastAvatar: { try { return JSON.parse(settingsBackend.setting("avatarLastUsed") || "{}") } catch (e) { return {} } }
    property string avatarId: lastAvatar.filterId || ""
    property string avatarBackground: lastAvatar.imageId || ""
    property bool avatarCamera: false
    /// Somewhere shows avatars (a picker, Camera ▾'s Avatars tab, the
    /// pane): Teams then runs the app.
    property int avatarViews: 0
    function selectAvatar(id) {
        avatarId = id || ""
        avatarHost.select(avatarId, avatarBackground)
        saveAvatar()
    }
    function selectAvatarBackground(id) {
        avatarBackground = id || ""
        avatarHost.select(avatarId, avatarBackground)
        saveAvatar()
    }
    function saveAvatar() {
        settingsBackend.setSetting("avatarLastUsed", JSON.stringify({ appId: avatarHost.app.appId || "96a116ab-6847-4d22-90f3-f4dd6af74938", filterId: avatarId, imageId: avatarBackground }))
    }
    /// Teams' setAvatarModeState: the avatar becomes the camera (or your
    /// camera comes back).
    function setAvatarCamera(on) {
        // The backend first: views that start a preview on this change
        // must get the avatar (never your camera) as the camera.
        callBackend.setAvatarCamera(on)
        avatarCamera = on
        if (on) avatarHost.select(avatarId, avatarBackground)
    }
    // An avatar that's gone from the app's list (deleted) is cleared.
    property Connections avatarList: Connections {
        target: avatarHost
        function onItemsChanged() {
            if (fx.avatarId && avatarHost.listed && !avatarHost.avatars.some(a => a.id === fx.avatarId)) {
                fx.avatarId = ""
                fx.saveAvatar()
            }
        }
    }
}
