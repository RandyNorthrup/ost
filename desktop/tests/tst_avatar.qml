import QtQuick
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
        function test_photo_finishes_when_made_visible() {
            avatar.photo = Qt.resolvedUrl("../assets/logo.png")
            verify(!avatar.picShown)
            avatar.visible = true
            tryVerify(() => avatar.picShown)
            // The centre of the bundled logo is blue, not a blank canvas.
            tryVerify(() => {
                const image = grabImage(avatar)
                const x = Math.floor(image.width / 2), y = Math.floor(image.height / 2)
                return image.blue(x, y) > image.red(x, y) + 40
            })
            avatar.photo = ""
            verify(!avatar.picShown)
        }
    }
}
