// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Rust backends, typed, for QML that reads them as `Backends.chat.x`
//! (TASK-0846) instead of through Main.qml's context (its ids `backend`,
//! `chatBackend`, …), so qmllint checks each member and qmlcachegen compiles
//! the reads.
//!
//! Each member is the live domain object from its slot (backend_domain.rs):
//! Main.qml makes the backends, each registers itself when it is made and
//! leaves when it is destroyed, so a read gets the object or null, never a
//! dangling pointer. QML makes all of Main.qml's objects before it evaluates
//! any binding, so every binding sees them. The members are CONSTANT: a
//! binding that reads one subscribes to no change signal (TASK-0842 measured
//! the reads level with main this way; writable members cost +1.5 %).

#[cxx_qt::bridge]
pub mod qobject {
    // The backends' own bridges make their QObject glue (upcast/downcast).
    // Declared here as plain C++ types (no #[qobject]), so it isn't made a
    // second time (the link fails on duplicate symbols).
    unsafe extern "C++" {
        include!("ost-desktop/src/backend.cxxqt.h");
        type Backend;
        include!("ost-desktop/src/backend_calendar.cxxqt.h");
        type CalendarBackend;
        include!("ost-desktop/src/backend_settings.cxxqt.h");
        type SettingsBackend;
        include!("ost-desktop/src/backend_files.cxxqt.h");
        type FilesBackend;
        include!("ost-desktop/src/backend_app_host.cxxqt.h");
        type AppHostBackend;
        include!("ost-desktop/src/backend_chat.cxxqt.h");
        type ChatBackend;
        include!("ost-desktop/src/backend_calling.cxxqt.h");
        type CallBackend;
    }

    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(*mut Backend, core, READ = core_ptr, CONSTANT)]
        #[qproperty(*mut CalendarBackend, calendar, READ = calendar_ptr, CONSTANT)]
        #[qproperty(*mut SettingsBackend, settings, READ = settings_ptr, CONSTANT)]
        #[qproperty(*mut FilesBackend, files, READ = files_ptr, CONSTANT)]
        #[qproperty(*mut AppHostBackend, app_host, cxx_name = "appHost", READ = app_host_ptr, CONSTANT)]
        #[qproperty(*mut ChatBackend, chat, READ = chat_ptr, CONSTANT)]
        #[qproperty(*mut CallBackend, call, READ = call_ptr, CONSTANT)]
        type Backends = super::BackendsRust;
    }

    extern "RustQt" {
        /// Where the QML `Settings` file `name` is kept in a harness run
        /// (harness_config.rs, TASK-1090), else "": Qt's own place.
        #[qinvokable]
        #[cxx_name = "qmlSettingsLocation"]
        fn qml_settings_location(self: &Backends, name: &QString) -> QString;
    }

    unsafe extern "RustQt" {
        #[cxx_name = "corePtr"]
        fn core_ptr(self: &Backends) -> *mut Backend;
        #[cxx_name = "calendarPtr"]
        fn calendar_ptr(self: &Backends) -> *mut CalendarBackend;
        #[cxx_name = "settingsPtr"]
        fn settings_ptr(self: &Backends) -> *mut SettingsBackend;
        #[cxx_name = "filesPtr"]
        fn files_ptr(self: &Backends) -> *mut FilesBackend;
        #[cxx_name = "appHostPtr"]
        fn app_host_ptr(self: &Backends) -> *mut AppHostBackend;
        #[cxx_name = "chatPtr"]
        fn chat_ptr(self: &Backends) -> *mut ChatBackend;
        #[cxx_name = "callPtr"]
        fn call_ptr(self: &Backends) -> *mut CallBackend;
    }
}

use qobject::*;

/// The singleton holds nothing: each member reads its domain slot.
#[derive(Default)]
pub struct BackendsRust {}

// (Each slot holds the backend's own bridge type, the same C++ class as the
// one declared above, hence the casts.)
impl qobject::Backends {
    fn qml_settings_location(&self, name: &QString) -> QString {
        crate::harness_config::qml_settings_location(&name.to_string())
    }
    fn core_ptr(&self) -> *mut Backend {
        super::BACKEND.ptr().cast()
    }
    fn calendar_ptr(&self) -> *mut CalendarBackend {
        super::calendar::CALENDAR.ptr().cast()
    }
    fn settings_ptr(&self) -> *mut SettingsBackend {
        super::settings::SETTINGS_BACKEND.ptr().cast()
    }
    fn files_ptr(&self) -> *mut FilesBackend {
        super::files::FILES.ptr().cast()
    }
    fn app_host_ptr(&self) -> *mut AppHostBackend {
        super::app_host::APP_HOST.ptr().cast()
    }
    fn chat_ptr(&self) -> *mut ChatBackend {
        super::chat::CHAT.ptr().cast()
    }
    fn call_ptr(&self) -> *mut CallBackend {
        super::calling::CALL.ptr().cast()
    }
}
