// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The screen share's state that runs without the portal: its restore
//! token file and the shared screen's place.

use super::*;

#[test]
fn restore_tokens_are_kept_for_the_next_share() {
    let dir = std::env::temp_dir().join(format!("ost-sc-restore-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = RestoreFile(dir.join("token"));
    // No file yet: the picker asks.
    assert_eq!(file.token(), None);
    file.keep(Some("tok-1"));
    assert_eq!(file.token().as_deref(), Some("tok-1"));
    // A share the portal can't restore keeps the old token.
    file.keep(None);
    assert_eq!(file.token().as_deref(), Some("tok-1"));
    // Blank files and surrounding whitespace count as no token.
    std::fs::write(&file.0, "  tok-2\n").unwrap();
    assert_eq!(file.token().as_deref(), Some("tok-2"));
    std::fs::write(&file.0, "\n").unwrap();
    assert_eq!(file.token(), None);
    // A token that can't be written (its folder is a file) is only logged.
    RestoreFile(file.0.join("token")).keep(Some("tok-3"));
    assert!(file.0.is_file());
    let _ = std::fs::remove_dir_all(&dir);
    // The variable is a test hook: release builds (no dev-hooks) ignore it.
    if !cfg!(feature = "dev-hooks") {
        assert!(RestoreFile::from_env().is_none());
    }
}

#[test]
fn the_shared_screen_is_known_while_it_is_shared() {
    let g = StreamGeometry::of(Some((1920, 0)), Some((1920, 1080)));
    set_shared_geometry(Some(g));
    assert_eq!(shared_geometry(), Some(g));
    set_shared_geometry(None);
    assert_eq!(shared_geometry(), None);
}

#[test]
fn pictures_too_small_to_convert_are_refused() {
    assert!(to_i420(&[0; 64], 1, 4, 4, Layout::Bgrx).is_none());
    assert!(to_i420(&[0; 64], 4, 1, 16, Layout::Bgrx).is_none());
    // The last row needs only its own pixels, not a whole stride.
    let px = vec![0u8; 32 + 16];
    let f = to_i420(&px, 4, 2, 32, Layout::Rgbx).unwrap();
    // Black is Y 16 and neutral chroma.
    assert!(f.data[..8].iter().all(|&y| y == 16));
    assert!(f.data[8..].iter().all(|&c| c == 128));
    // Never enlarged; odd sides made even.
    assert_eq!(fitted(3, 3), (2, 2));
    assert_eq!(fitted(1, 1), (2, 2));
}
