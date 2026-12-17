// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Where the Backend's domain QObjects are (docs/desktop-backend.md).
//!
//! QML makes each domain object once (Main.qml) and it lives as long as the
//! window. Its constructor registers it here, and the Rust half's `Drop`
//! (run while the C++ object is destroyed) takes it out again, so:
//! - code on the Qt thread reaches another domain's properties and signals
//!   with `with(|obj| …)` (none before the object exists or after it's gone);
//! - code on any thread queues work to it with `queue(move |obj| …)`, as a
//!   domain's own async calls do with their `qt_thread()`.
//!
//! The objects are cxx opaque C++ types (zero-sized on the Rust side, every
//! access through the FFI), so a `Pin<&mut T>` handed out here overlaps no
//! Rust memory with one held further up the stack; the domain's Rust struct
//! is only borrowed through `rust()`/`rust_mut()` for a statement at a time,
//! and a borrow of it must not be held across a call into another domain.

use std::cell::Cell;
use std::pin::Pin;
use std::sync::Mutex;

use cxx_qt::{CxxQtThread, Threading};

/// One domain object's place: its C++ object (only ever read on the Qt
/// thread, where it was registered) and its Qt thread handle.
pub(crate) struct Slot<T: Threading + 'static> {
    thread: Mutex<Option<CxxQtThread<T>>>,
    object: &'static std::thread::LocalKey<Cell<*mut T>>,
}

impl<T: Threading + 'static> Slot<T> {
    pub(crate) const fn new(object: &'static std::thread::LocalKey<Cell<*mut T>>) -> Self {
        Self {
            thread: Mutex::new(None),
            object,
        }
    }

    /// The object was made (its constructor's `initialize`, Qt thread).
    pub(crate) fn register(&self, mut obj: Pin<&mut T>) {
        let thread = obj.qt_thread();
        // SAFETY: only the address is kept; it's dereferenced on this thread
        // while the object is alive (see `with`).
        let ptr = unsafe { obj.as_mut().get_unchecked_mut() } as *mut T;
        self.object.with(|c| c.set(ptr));
        *self.thread.lock().unwrap_or_else(|e| e.into_inner()) = Some(thread);
    }

    /// The object is being destroyed (its Rust half's `Drop`).
    pub(crate) fn unregister(&self) {
        // On another thread (never: QML destroys its objects on the Qt
        // thread) the thread-local is that thread's own, already null.
        self.object.with(|c| c.set(std::ptr::null_mut()));
        *self.thread.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// The object's address on the Qt thread; null when it doesn't exist
    /// (yet, any more, or this isn't the Qt thread). For QML's typed
    /// reference to it (backends_registry.rs), which Qt only reads on the
    /// Qt thread.
    pub(crate) fn ptr(&self) -> *mut T {
        self.object.with(Cell::get)
    }

    /// Run `f` on the object, on the Qt thread; None when it doesn't exist
    /// (yet, any more, or this isn't the Qt thread).
    pub(crate) fn with<R>(&self, f: impl FnOnce(Pin<&mut T>) -> R) -> Option<R> {
        let ptr = self.object.with(Cell::get);
        if ptr.is_null() {
            return None;
        }
        // SAFETY: `ptr` was registered on this thread by the live object
        // and is cleared before its memory goes; T is an opaque C++ type,
        // so this reference covers no Rust-visible bytes (module comment).
        Some(f(unsafe { Pin::new_unchecked(&mut *ptr) }))
    }

    /// The object's Qt thread handle (from any thread), for code that
    /// queues to it repeatedly; None when it doesn't exist.
    pub(crate) fn thread(&self) -> Option<CxxQtThread<T>> {
        self.thread
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Queue `f` to run on the object on the Qt thread (from any thread);
    /// false when the object doesn't exist.
    pub(crate) fn queue<F>(&self, f: F) -> bool
    where
        F: FnOnce(Pin<&mut T>) + Send + 'static,
    {
        let thread = self
            .thread
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        thread.is_some_and(|t| t.queue(f).is_ok())
    }
}

/// Declare a domain object's slot: `domain_slot!(CALENDAR, Type)`.
macro_rules! domain_slot {
    ($name:ident, $ty:ty) => {
        pub(crate) static $name: $crate::backend::domain::Slot<$ty> = {
            ::std::thread_local! {
                static OBJECT: ::std::cell::Cell<*mut $ty> =
                    const { ::std::cell::Cell::new(::std::ptr::null_mut()) };
            }
            $crate::backend::domain::Slot::new(&OBJECT)
        };
    };
}
pub(crate) use domain_slot;
