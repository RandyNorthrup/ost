import QtQuick
import QtQuick.Window
import QtTest
import "../qml" as Ost
Item {
    width: 100; height: 100
    readonly property var theme: ({ radius: 4, highContrast: false, font: "Sans", pick: (a,b) => a })
    QtObject { id: backend; property string userMri: ""; signal photoReady(string id) }
    Ost.Avatar { id: avatar; name: "Test Avatar"; visible: false }
    TestCase {
        name: "AvatarPhoto"
        when: windowShown
        SignalSpy { id: shownChanges; target: avatar; signalName: "picShownChanged" }
        function cleanup() {
            avatar.photo = ""
            avatar.visible = false
            avatar.size = 32
        }
        function test_resize_reloads_same_photo() {
            avatar.visible = true
            avatar.photo = Qt.resolvedUrl("../assets/logo.png")
            tryVerify(() => avatar.picShown)
            shownChanges.clear()
            avatar.size = 64
            // The initials return until the resized picture has been painted.
            tryVerify(() => shownChanges.count >= 2 && avatar.picShown)
        }
        function test_photo_finishes_when_made_visible() {
            avatar.photo = Qt.resolvedUrl("../assets/logo.png")
            verify(!avatar.picShown)
            avatar.visible = true
            tryVerify(() => avatar.picShown)
            // Grab the parent so QtTest doesn't crop the logo on HiDPI screens.
            tryVerify(() => {
                const image = grabImage(avatar.parent)
                const x = Math.floor(avatar.width * avatar.Screen.devicePixelRatio / 2)
                const y = Math.floor(avatar.height * avatar.Screen.devicePixelRatio / 2)
                return image.blue(x, y) > image.red(x, y) + 40
            })
            avatar.photo = ""
            verify(!avatar.picShown)
        }
    }
}
