// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! VA-API, the graphics chip's video units: libva's loader and a device,
//! shared by the GPU video code (the camera's MJPEG decoder, vaapi_jpeg,
//! first).
//!
//! libva is loaded when first needed (`dlopen`): nothing is linked, so a
//! machine without it just keeps the CPU's decoder and encoder.
//! `OST_VAAPI=0` turns the GPU off.
//!
//! Struct layouts follow libva 2.x's va.h.

use std::ffi::{CStr, c_int, c_uint, c_void};

pub(super) type Display = *mut c_void;
pub(super) type Status = c_int;
pub(super) const OK: Status = 0;

pub(super) const ATTRIB_RT_FORMAT: c_int = 0;
pub(super) const RT_YUV420: c_uint = 0x01;
pub(super) const PROGRESSIVE: c_int = 1;

pub(super) const fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

#[repr(C)]
pub(super) struct ConfigAttrib {
    pub kind: c_int,
    pub value: u32,
}

#[repr(C)]
#[derive(Default)]
pub(super) struct ImageFormat {
    pub fourcc: u32,
    pub byte_order: u32,
    pub bits_per_pixel: u32,
    pub depth: u32,
    pub masks: [u32; 4],
    pub reserved: [u32; 4],
}

#[repr(C)]
#[derive(Default)]
pub(super) struct Image {
    pub id: u32,
    pub format: ImageFormat,
    pub buf: u32,
    pub width: u16,
    pub height: u16,
    pub data_size: u32,
    pub num_planes: u32,
    pub pitches: [u32; 3],
    pub offsets: [u32; 3],
    pub palette_entries: i32,
    pub entry_bytes: i32,
    pub component_order: [i8; 4],
    pub reserved: [u32; 4],
}

/// The libva functions used, from libva.so.2 and libva-drm.so.2.
#[derive(Clone, Copy)]
pub(super) struct Va {
    pub get_display_drm: unsafe extern "C" fn(c_int) -> Display,
    pub initialize: unsafe extern "C" fn(Display, *mut c_int, *mut c_int) -> Status,
    pub terminate: unsafe extern "C" fn(Display) -> Status,
    pub create_config:
        unsafe extern "C" fn(Display, c_int, c_int, *mut ConfigAttrib, c_int, *mut u32) -> Status,
    pub destroy_config: unsafe extern "C" fn(Display, u32) -> Status,
    pub create_surfaces: unsafe extern "C" fn(
        Display,
        c_uint,
        c_uint,
        c_uint,
        *mut u32,
        c_uint,
        *mut c_void,
        c_uint,
    ) -> Status,
    pub destroy_surfaces: unsafe extern "C" fn(Display, *mut u32, c_int) -> Status,
    pub create_context: unsafe extern "C" fn(
        Display,
        u32,
        c_int,
        c_int,
        c_int,
        *mut u32,
        c_int,
        *mut u32,
    ) -> Status,
    pub destroy_context: unsafe extern "C" fn(Display, u32) -> Status,
    pub create_buffer:
        unsafe extern "C" fn(Display, u32, c_int, c_uint, c_uint, *mut c_void, *mut u32) -> Status,
    pub destroy_buffer: unsafe extern "C" fn(Display, u32) -> Status,
    pub begin_picture: unsafe extern "C" fn(Display, u32, u32) -> Status,
    pub render_picture: unsafe extern "C" fn(Display, u32, *mut u32, c_int) -> Status,
    pub end_picture: unsafe extern "C" fn(Display, u32) -> Status,
    pub sync_surface: unsafe extern "C" fn(Display, u32) -> Status,
    pub derive_image: unsafe extern "C" fn(Display, u32, *mut Image) -> Status,
    pub destroy_image: unsafe extern "C" fn(Display, u32) -> Status,
    pub map_buffer: unsafe extern "C" fn(Display, u32, *mut *mut c_void) -> Status,
    pub unmap_buffer: unsafe extern "C" fn(Display, u32) -> Status,
}

impl Va {
    fn load() -> Option<Va> {
        fn open(name: &CStr) -> Option<*mut c_void> {
            // SAFETY: a NUL-terminated name; loading libva runs no code of
            // ours (its initialisers are libva's own).
            let h = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
            (!h.is_null()).then_some(h)
        }
        /// The symbol as a function pointer of type `T`.
        ///
        /// # Safety
        /// `T` must be the function pointer type of that symbol.
        unsafe fn sym<T: Copy>(lib: *mut c_void, name: &CStr) -> Option<T> {
            // SAFETY: lib is a handle from dlopen; name is NUL-terminated.
            let p = unsafe { libc::dlsym(lib, name.as_ptr()) };
            // SAFETY: the caller's promise: T is this symbol's type, and
            // a function pointer is pointer-sized.
            (!p.is_null()).then(|| unsafe { std::mem::transmute_copy::<*mut c_void, T>(&p) })
        }
        // The libraries stay loaded for the process's life.
        let va = open(c"libva.so.2")?;
        let drm = open(c"libva-drm.so.2")?;
        // SAFETY: each field's type is the signature va.h and va_drm.h
        // declare for that function.
        unsafe {
            Some(Va {
                get_display_drm: sym(drm, c"vaGetDisplayDRM")?,
                initialize: sym(va, c"vaInitialize")?,
                terminate: sym(va, c"vaTerminate")?,
                create_config: sym(va, c"vaCreateConfig")?,
                destroy_config: sym(va, c"vaDestroyConfig")?,
                create_surfaces: sym(va, c"vaCreateSurfaces")?,
                destroy_surfaces: sym(va, c"vaDestroySurfaces")?,
                create_context: sym(va, c"vaCreateContext")?,
                destroy_context: sym(va, c"vaDestroyContext")?,
                create_buffer: sym(va, c"vaCreateBuffer")?,
                destroy_buffer: sym(va, c"vaDestroyBuffer")?,
                begin_picture: sym(va, c"vaBeginPicture")?,
                render_picture: sym(va, c"vaRenderPicture")?,
                end_picture: sym(va, c"vaEndPicture")?,
                sync_surface: sym(va, c"vaSyncSurface")?,
                derive_image: sym(va, c"vaDeriveImage")?,
                destroy_image: sym(va, c"vaDestroyImage")?,
                map_buffer: sym(va, c"vaMapBuffer")?,
                unmap_buffer: sym(va, c"vaUnmapBuffer")?,
            })
        }
    }
}

/// An initialised VA display on a render node, terminated (and the node
/// closed) when dropped.
pub(super) struct Device {
    pub va: Va,
    pub display: Display,
    fd: c_int,
}

/// A libva call on a device's display. It hides an `unsafe` call: the
/// caller passes only ids made on this device and pointers to values that
/// outlive the call (the invariant its SAFETY comment states).
macro_rules! call {
    ($d:expr, $f:ident $(, $a:expr)* $(,)?) => {{
        let d: &$crate::calling::vaapi::Device = &$d;
        // SAFETY: `d.display` was set up by vaInitialize and stays valid
        // until the Device's Drop terminates it; the function has the
        // signature va.h declares; ids passed were made on this display,
        // and pointers passed point at values that outlive the call.
        unsafe { (d.va.$f)(d.display $(, $a)*) }
    }};
}
pub(crate) use call;

impl Device {
    /// The first render device whose driver initialises and that `fits`
    /// (has the decoder or encoder wanted). None when VA-API is turned off
    /// (`OST_VAAPI=0`), missing, or no device fits.
    pub fn open(fits: impl Fn(&Device) -> bool) -> Option<Device> {
        if std::env::var("OST_VAAPI").is_ok_and(|v| v == "0") {
            return None;
        }
        let va = Va::load()?;
        (128..136).find_map(|n| {
            let path = format!("/dev/dri/renderD{n}\0");
            // SAFETY: `path` is NUL-terminated and lives across the call.
            let fd = unsafe { libc::open(path.as_ptr().cast(), libc::O_RDWR | libc::O_CLOEXEC) };
            if fd < 0 {
                return None;
            }
            // SAFETY: fd is an open DRM render node; libva only reads it.
            let display = unsafe { (va.get_display_drm)(fd) };
            let (mut major, mut minor) = (0, 0);
            let mut up = || {
                // SAFETY: display came from vaGetDisplayDRM; the
                // out-pointers are locals.
                unsafe { (va.initialize)(display, &mut major, &mut minor) }
            };
            if display.is_null() || up() != OK {
                // SAFETY: fd is ours and nothing else holds it.
                unsafe { libc::close(fd) };
                return None;
            }
            // (Dropped, it terminates the display and closes the device.)
            let d = Device { va, display, fd };
            fits(&d).then_some(d)
        })
    }

    /// A config for `profile` at `entrypoint` with these attributes.
    pub fn config(
        &self,
        profile: c_int,
        entrypoint: c_int,
        attribs: &mut [ConfigAttrib],
    ) -> Option<u32> {
        let mut config = 0;
        let s = call!(
            self,
            create_config,
            profile,
            entrypoint,
            attribs.as_mut_ptr(),
            attribs.len() as c_int,
            &mut config
        );
        (s == OK).then_some(config)
    }

    /// A parameter buffer holding `data` (libva copies it).
    pub fn buffer<T>(&self, context: u32, kind: c_int, data: &mut T) -> Option<u32> {
        self.bytes(
            context,
            kind,
            (data as *mut T).cast(),
            std::mem::size_of::<T>(),
        )
    }

    /// A buffer holding `len` bytes at `data` (libva copies them; a null
    /// `data` leaves it to be written, as a coded buffer is).
    pub fn bytes(&self, context: u32, kind: c_int, data: *mut c_void, len: usize) -> Option<u32> {
        let mut id = 0;
        let s = call!(
            self,
            create_buffer,
            context,
            kind,
            len as c_uint,
            1,
            data,
            &mut id
        );
        (s == OK).then_some(id)
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        call!(self, terminate);
        // SAFETY: fd is the device this display opened, closed only here.
        unsafe { libc::close(self.fd) };
    }
}

// SAFETY: libva serialises calls on a display itself, and a Device is
// used by its one owner (a camera or send thread) at a time; moving it
// to another thread changes nothing libva relies on.
unsafe impl Send for Device {}
