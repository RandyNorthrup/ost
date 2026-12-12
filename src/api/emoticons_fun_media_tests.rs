//! A message's GIFs and stickers kept on disk: only from Giphy or Teams'
//! sticker host, counted while on screen, and gone with the account at
//! sign-out. (Nothing here reaches the network: the addresses refused are
//! refused before any request.)

use super::*;

/// A fresh folder under the system's temporary one, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ost-fun-media-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn gifs_on_screen_are_counted_and_the_folder_goes_at_sign_out() {
    let url = format!(
        "https://media1.giphy.com/media/{}/giphy.gif",
        uuid::Uuid::new_v4()
    );
    // Shown in two places: still pinned after one goes.
    pin_fun_media(&url, true);
    pin_fun_media(&url, true);
    pin_fun_media(&url, false);
    assert!(pinned_fun_media().contains(&url));
    pin_fun_media(&url, false);
    assert!(!pinned_fun_media().contains(&url));
    // Unpinning what isn't pinned is fine.
    pin_fun_media(&url, false);
    // Signing out takes the profile's folder with it; again is fine.
    let dir = TempDir::new();
    let folder = dir.0.join(fun_media_folder());
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("a.gif"), b"GIF89a").unwrap();
    forget_fun_media(&dir.0);
    assert!(!folder.exists());
    forget_fun_media(&dir.0);
}

#[tokio::test]
async fn only_giphy_and_teams_sticker_addresses_are_fetched() {
    let dir = TempDir::new();
    for url in [
        "https://example.com/a.gif",
        "http://media.giphy.com/a.gif",
        "https://user@media.giphy.com/a.gif",
        "https://media.giphy.com:8443/a.gif",
        "not a url",
    ] {
        let e = fun_media_file(url, &dir.0).await.unwrap_err();
        assert!(e.to_string().contains("Not a GIF or sticker"), "{url}: {e}");
    }
}
