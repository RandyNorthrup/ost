// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound

import QtQuick

// Where your sign-in is kept (OST's own card: Teams always has
// the OS's credential store). Shown only when it isn't the
// system keyring: without one OST keeps the sign-in until it
// quits, or in a file readable only by you if you opt in.
Item {
    id: tokenStore
    /// Whether Settings shows the Accounts page (the card reads the
    /// storage again each time it does).
    property bool shown: false
    /// Where the storage is read and the file opt-in set (the desktop
    /// backend: tokenStorageJson, setAllowTokenFile).
    required property var store
    visible: shown && st.storage !== undefined && st.storage !== "keyring"
    height: visible ? tokenCard.height + 16 : 0
    property var st: ({})
    function refresh() { try { st = JSON.parse(tokenStore.store.tokenStorageJson()) } catch (e) { st = ({}) } }
    onShownChanged: if (shown) refresh()
    Component.onCompleted: refresh()
    Component {
        id: toggleComp
        SettingsParts.Toggle {
            on: tokenStore.st.optIn === true
            accessibleName: qsTr("Stay signed in without a keyring")
            onToggled: v => { tokenStore.store.setAllowTokenFile(v); on = v; tokenStore.refresh() }
        }
    }
    SettingsParts.Card {
        id: tokenCard
        y: 16; width: parent.width
        icon: "lock-closed-20"
        title: tokenStore.st.storage === "memory" ? qsTr("Your sign-in isn't saved")
             : tokenStore.st.storage === "keyringLocked" ? qsTr("Your latest sign-in isn't saved")
             : qsTr("Your sign-in is saved in a file")
        // (Locked, or the keyring failed otherwise: it keeps the earlier
        // sign-in, which the next start uses; OST can't tell which, so
        // the text says both; TASK-1027.)
        subtitle: tokenStore.st.forced
            ? qsTr("OST_NO_KEYRING is set, so OST keeps your sign-in in a file readable only by you instead of the system keyring. A keyring protects it better.")
            : tokenStore.st.storage === "keyringLocked"
              ? qsTr("OST couldn't save your latest sign-in to your keyring. If it's locked, unlock it, and OST saves it the next time it renews.")
            : tokenStore.st.storage === "memory"
              ? qsTr("OST couldn't use a system keyring (Secret Service), so you'll sign in again the next time OST starts. To stay signed in, start and unlock a keyring such as GNOME Keyring or KWallet, then restart OST. Or turn this on to keep your sign-in in a file readable only by you, which is less secure than a keyring.")
              : qsTr("You chose to keep your sign-in in a file readable only by you because there's no system keyring. A keyring such as GNOME Keyring or KWallet protects it better; OST moves your sign-in there once one is available.")
        trailing: tokenStore.st.forced || tokenStore.st.storage === "keyringLocked" ? null : toggleComp
    }
}
