import QtQuick
import com.ost.desktop

// --video-item-test=<dir> (test harness): VideoFrame drawing synthetic
// frames (src/video_item_test.rs publishes them), grabbed at each step
// into <dir>/<step>-<rhi|software>.png for the Rust side to check pixel by
// pixel: filled and cropped, fitted with and without bars, mirrored,
// rounded, straight alpha, YUV frames' colours (converted by the shader)
// with and without an alpha plane; then a new frame drawn with no timer
// asking for it; then the stream cleared.
//
// --video-item-bench=<tiles> (with --video-item-bench-secs=<n>, default
// 20; --video-item-bench-timers to also poll each tile every 33 ms as
// the QML used to; --video-item-bench-format=rgba to feed RGBA instead of
// YUV): <tiles> VideoFrame tiles in a grid, fed at 30 fps.
Window {
    id: win
    readonly property var args: Qt.application.arguments
    function arg(k, d) { const a = args.find(x => x.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d }
    readonly property string dir: arg("video-item-test", "")
    readonly property int benchTiles: Number(arg("video-item-bench", "0"))
    readonly property bool benchTimers: args.indexOf("--video-item-bench-timers") >= 0
    readonly property string api: content.GraphicsInfo.api === GraphicsInfo.Software ? "software" : "rhi"
    width: benchTiles > 0 ? 1280 : 330
    height: benchTiles > 0 ? 720 : 330
    visible: true
    color: "#00ff00"

    Rectangle {
        id: content
        anchors.fill: parent
        color: "#00ff00"

        // The checks' tiles.
        Item {
            visible: win.benchTiles === 0
            anchors.fill: parent
            VideoFrame { id: a; x: 0; y: 0; width: 100; height: 100; source: "vt-a" }
            VideoFrame { id: b; x: 110; y: 0; width: 100; height: 100; source: "vt-a"; fit: true }
            VideoFrame {
                id: c; x: 220; y: 0; width: 100; height: 100; source: "vt-a"
                transform: Scale { origin.x: c.width / 2; xScale: -1 }
            }
            VideoFrame { id: d; x: 0; y: 110; width: 100; height: 100; source: "vt-a"; radius: 20 }
            VideoFrame { id: e; x: 110; y: 110; width: 100; height: 100; source: "vt-a"; fit: true; letterbox: false }
            VideoFrame { id: f; x: 220; y: 110; width: 100; height: 100; source: "vt-mask" }
            // YUV frames, shown 1:1.
            VideoFrame { id: g; x: 0; y: 220; width: 200; height: 100; source: "vt-yuv" }
            VideoFrame { id: k; x: 220; y: 220; width: 100; height: 100; source: "vt-yuva" }
        }

        // The bench's tiles, as a meeting's gallery.
        Grid {
            id: grid
            visible: win.benchTiles > 0
            anchors.fill: parent
            readonly property int cols: Math.ceil(Math.sqrt(Math.max(1, win.benchTiles)))
            readonly property int rows: Math.ceil(Math.max(1, win.benchTiles) / cols)
            columns: cols
            spacing: 8
            Repeater {
                model: win.benchTiles
                VideoFrame {
                    id: tile
                    required property int index
                    width: (grid.width - (grid.cols - 1) * grid.spacing) / grid.cols
                    height: (grid.height - (grid.rows - 1) * grid.spacing) / grid.rows
                    source: "vb-" + index
                    radius: 6
                    visible: hasFrame
                    Timer {
                        interval: 33; repeat: true
                        running: win.benchTimers
                        onTriggered: tile.refresh()
                    }
                }
            }
        }
    }

    property int step: 0
    function grab(name, then) {
        content.grabToImage(r => {
            if (!r.saveToFile(win.dir + "/" + name + "-" + win.api + ".png")) {
                console.warn("video-item-test: couldn't save", name)
                Qt.exit(3)
                return
            }
            then()
        })
    }
    // Steps wait on the items' own properties: frames come from the Rust
    // side, and are drawn without anything here asking for them.
    Timer {
        interval: 50; repeat: true
        running: win.benchTiles === 0 && win.dir.length > 0
        onTriggered: {
            if (win.step === 0 && a.hasFrame && f.hasFrame && g.hasFrame && k.hasFrame && a.frameWidth === 200) {
                win.step = 1
                win.grab("1", () => win.step = 2)
            } else if (win.step === 2 && a.frameWidth === 100) {
                win.step = 3
                win.grab("2", () => win.step = 4)
            } else if (win.step === 4 && !a.hasFrame) {
                win.step = 5
                win.grab("3", () => Qt.quit())
            }
        }
    }
    Timer {
        interval: 30000; running: win.benchTiles === 0
        onTriggered: { console.warn("video-item-test: timed out at step", win.step); Qt.exit(3) }
    }
    Timer {
        interval: Number(win.arg("video-item-bench-secs", "20")) * 1000
        running: win.benchTiles > 0
        onTriggered: Qt.quit()
    }
}
