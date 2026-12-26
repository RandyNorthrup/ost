// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Cargo's profile folder (`target/[<triple>/]<profile>`) from a build
//! script's OUT_DIR. Shared by build.rs, which puts the identity broker's
//! plugin there beside ost-desktop, and the desktop app's tests.
//!
//! OUT_DIR is `<profile>/build/<crate>-<hash>/out`, or one level deeper,
//! `<profile>/build/<crate>/<hash>/out`, in the layout of cargo 1.100 and
//! later (Flathub's Rust extension on freedesktop 25.08 and 26.08;
//! TASK-1199). A fixed count of folders up is right for only one of them:
//! the profile folder is the one above the nearest folder named `build`.

/// The profile folder for `out_dir`, or a sentence saying why there is
/// none.
pub fn profile_dir(out_dir: &std::path::Path) -> Result<&std::path::Path, String> {
    out_dir
        .ancestors()
        .find(|d| d.file_name() == Some(std::ffi::OsStr::new("build")))
        .and_then(std::path::Path::parent)
        .ok_or_else(|| {
            format!(
                "OUT_DIR {} has no folder named build above it, so cargo's profile folder isn't known",
                out_dir.display()
            )
        })
}
