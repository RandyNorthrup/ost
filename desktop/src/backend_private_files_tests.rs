// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The pictures backend.rs keeps in OST's cache are the user's alone
//! (0600; TASK-0995): a custom emoji's, a team picture's note.

use super::*;
use std::os::unix::fs::PermissionsExt;
use teams_cli::test_support::{MockServer, Reply, signed_in_config};

const V2: &str = "https://us-prod.asyncgw.teams.microsoft.com";

/// Run again in a process of its own whose cache is `cache` (these read
/// the environment); true in that process.
fn in_its_own_cache(cache: &std::path::Path) -> bool {
    const AGAIN: &str = "OST_TEST_OWN_CACHE";
    if std::env::var_os(AGAIN).is_some() {
        return true;
    }
    let me = std::thread::current().name().unwrap().to_string();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &me])
        .env(AGAIN, "1")
        .env("XDG_CACHE_HOME", cache)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success() && text.contains("1 passed"), "{text}");
    false
}

fn mode(p: &std::path::Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

#[tokio::test]
async fn cached_pictures_are_owner_only() {
    let cache = std::env::temp_dir().join(format!("ost-own-{}", uuid::Uuid::new_v4().simple()));
    if !in_its_own_cache(&cache) {
        let group = "00000000-0000-4000-8000-00000000000a";
        assert_eq!(
            mode(&cache.join(format!("ost/photos/team-{group}.etag"))),
            0o600
        );
        assert_eq!(mode(&cache.join("ost/custom-emoji/0-wus-d1-abc")), 0o600);
        std::fs::remove_dir_all(&cache).unwrap();
        return;
    }
    let server = MockServer::start();
    let mut config = signed_in_config();
    config.set_region_gtms(json!({ "amsV2": V2 }));
    let client = server.sign_in_with(config);
    server.on("GET", V2, |_| {
        Reply::bytes(200, "image/png", b"png".to_vec())
    });
    team_picture_changed("00000000-0000-4000-8000-00000000000a", "\"v1\"");
    let emoji = custom_emoji_file(&client, "0-wus-d1-abc").await.unwrap();
    assert_eq!(std::fs::read(emoji).unwrap(), b"png");
}
