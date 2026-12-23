// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' Style my room ("Decorate", TASK-0778): one still picture from
//! your camera, sent with a theme, comes back as a background picture.
//!
//! Measured live in Teams 26334.1708 (testpc2, 2026-12-22, a drawn room
//! on a virtual camera): "Generate backgrounds" sends two of these calls at
//! once (ECS `styleMyRoomGenerationInParallel`), each `POST
//! {middle tier}{styleMyRoomURL}` (`/beta/cleanMyRoom/score`) with the
//! middle-tier token and the Skype token, and a `multipart/form-data` body
//! of three fields: `image` (the picture, image/jpeg, no file name),
//! `args` (application/json, `{"theme_id": "<the theme's moodId>"}`, 52
//! bytes) and `enableVisibleWatermark` (`"false"`). Each answers 200 with
//! one image/png (896 x 512, opaque: the whole room redrawn) in 3 to 4 s.

use super::client::TeamsClient;
use anyhow::{Context, Result, bail};

/// Teams' default `styleMyRoomURL` path, used when ECS has none.
pub const SCORE_PATH: &str = "/beta/cleanMyRoom/score";

/// The longest a call may take (Teams' own answers took 3 to 4 s).
pub const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

/// The `args` field: the theme, as Teams writes it.
pub fn args_json(theme_id: &str) -> String {
    format!("{{\"theme_id\": \"{theme_id}\"}}")
}

/// The request body and its content type for `image` (a JPEG) and the
/// theme: Teams' three fields in Teams' order.
pub fn score_body(
    image: &[u8],
    theme_id: &str,
    watermark: bool,
    boundary: &str,
) -> (String, Vec<u8>) {
    let mut body = Vec::with_capacity(image.len() + 512);
    let mut part = |name: &str, extra: &str, data: &[u8]| {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{name}\"{extra}\r\n").as_bytes(),
        );
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n");
    };
    // A Blob without a name goes out as "blob", with its type.
    part(
        "image",
        "; filename=\"blob\"\r\nContent-Type: image/jpeg\r\n",
        image,
    );
    part(
        "args",
        "; filename=\"blob\"\r\nContent-Type: application/json\r\n",
        args_json(theme_id).as_bytes(),
    );
    part(
        "enableVisibleWatermark",
        "\r\n",
        if watermark { b"true" } else { b"false" },
    );
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

/// The middle tier's address for `path` (ECS `styleMyRoomURL`): a path
/// under the middle tier, never another host.
pub fn score_url(middle_tier: &str, path: &str) -> Result<String> {
    let path = if path.is_empty() { SCORE_PATH } else { path };
    if !path.starts_with('/') || path.contains("..") || path.contains("//") || path.contains('?') {
        bail!("Unexpected styleMyRoomURL");
    }
    Ok(format!("{}{path}", middle_tier.trim_end_matches('/')))
}

/// One generation: `image` (a JPEG of your camera) with the theme
/// `theme_id`; the background picture (a PNG) Teams' service makes of it.
pub async fn score(
    client: &TeamsClient,
    path: &str,
    image: &[u8],
    theme_id: &str,
    watermark: bool,
) -> Result<Vec<u8>> {
    if uuid::Uuid::parse_str(theme_id).is_err() {
        bail!("Not a theme");
    }
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let url = score_url(&base, path)?;
    let token = super::directory::middle_tier_token().await?;
    let boundary = format!("----OSTFormBoundary{}", uuid::Uuid::new_v4().simple());
    let (content_type, body) = score_body(image, theme_id, watermark, &boundary);
    let resp = client
        .http()
        .post(url)
        .bearer_auth(token)
        .header("x-skypetoken", client.skype_token_value()?)
        .header("content-type", content_type)
        .timeout(TIMEOUT)
        .body(body)
        .send()
        .await
        .context("Style my room")?;
    let status = resp.status();
    let png = resp.bytes().await.context("Style my room")?;
    if !status.is_success() {
        bail!("Style my room: HTTP {}", status.as_u16());
    }
    if !png.starts_with(b"\x89PNG\r\n\x1a\n") {
        bail!("Style my room: not a picture");
    }
    Ok(png.to_vec())
}

#[cfg(test)]
#[path = "style_my_room_net_tests.rs"]
mod net_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_are_teams_own_52_bytes() {
        let a = args_json("9a8a22c4-504b-4b87-ba18-6f3ebfdfb566");
        assert_eq!(a, r#"{"theme_id": "9a8a22c4-504b-4b87-ba18-6f3ebfdfb566"}"#);
        assert_eq!(a.len(), 52);
    }

    #[test]
    fn the_body_has_teams_three_fields_in_order() {
        let (ct, body) = score_body(b"JPEG", "t", false, "B");
        assert_eq!(ct, "multipart/form-data; boundary=B");
        let text = String::from_utf8(body).unwrap();
        let image = text.find("name=\"image\"").unwrap();
        let args = text.find("name=\"args\"").unwrap();
        let mark = text
            .find("name=\"enableVisibleWatermark\"\r\n\r\nfalse\r\n")
            .unwrap();
        assert!(image < args && args < mark);
        assert!(text.contains("Content-Type: image/jpeg\r\n\r\nJPEG\r\n"));
        assert!(text.contains("Content-Type: application/json\r\n\r\n{\"theme_id\": \"t\"}\r\n"));
        assert!(text.ends_with("--B--\r\n"));
    }

    #[test]
    fn the_address_stays_under_the_middle_tier() {
        let mt = "https://teams.microsoft.com/api/mt/part/amer-03/";
        assert_eq!(
            score_url(mt, "/beta/cleanMyRoom/score").unwrap(),
            "https://teams.microsoft.com/api/mt/part/amer-03/beta/cleanMyRoom/score"
        );
        assert_eq!(
            score_url(mt, "").unwrap(),
            format!("{}{SCORE_PATH}", mt.trim_end_matches('/'))
        );
        for bad in [
            "https://evil.example/x",
            "//evil.example/x",
            "/a/../b",
            "/a?x=1",
            "beta/x",
        ] {
            assert!(score_url(mt, bad).is_err(), "{bad}");
        }
    }
}
