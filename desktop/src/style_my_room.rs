// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Style my room's generation (Teams' "Decorate your background",
//! TASK-0778), as measured in Teams 26334.1708 on 2026-12-22: "Generate
//! backgrounds" takes one still picture of your camera and sends it, with
//! the theme, in `styleMyRoomGenerationInParallel` calls at once
//! (teams_cli::api::style_my_room); each answers one background picture.
//!
//! Nothing is taken or sent before that button: the still is asked of the
//! camera only by [`generate`] (webrtc_video's numbered still request,
//! handed back to that request only and dropped when it gives up), and is
//! kept in memory only, as the JPEG the calls send. The pictures that come
//! back are shown from memory too (the frames store, keys
//! `style-my-room-<n>`), until Clear or the view closes; a request whose
//! view closed before its answer came ([`cancel`]) drops its pictures as
//! they come ([`settle`]).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use teams_cli::api::style_my_room as api;
use teams_cli::calling::frames;
use teams_cli::calling::webrtc_video::{ask_still, drop_still, take_still as taken_still};

/// Teams' chips in its order, by `styleMyRoomMoodIdI18nKeyMap` key, with
/// Teams' own moodIds for when ECS sends no map. (Its map also has
/// hearts, which Teams 26334 doesn't offer as a chip.)
pub const THEMES: [(&str, &str); 5] = [
    ("clean_up", "9a8a22c4-504b-4b87-ba18-6f3ebfdfb566"),
    ("fancy", "0872e36a-410c-44f6-940e-12b64e46c467"),
    ("greenhouse", "44cfd039-4938-4837-b7a8-ce75b8b6451e"),
    ("celebration", "95c786dc-cd58-45cc-b687-c8ebdcf6c549"),
    ("surprise", "7116570b-c010-4079-8f9d-09d5309e9cb4"),
];

/// ECS `styleMyRoomGenerationLimit`'s default: backgrounds a day.
pub const GENERATION_LIMIT: u64 = 100;
/// ECS `styleMyRoomStorageLimit`'s default: saved backgrounds a device.
pub const STORAGE_LIMIT: u64 = 200;
/// ECS `styleMyRoomGenerationInParallel`'s default.
pub const PARALLEL: u64 = 2;
/// The still's size: the size Teams' service answers with (its returned
/// pictures were 896 x 512), the camera picture scaled to cover it.
pub const STILL_SIZE: (i32, i32) = (896, 512);
/// How long the camera may take to give the still (it may be opening:
/// the pane starts its preview when your camera is off).
const STILL_WAIT: Duration = Duration::from_secs(5);

/// "Generate backgrounds" pressed (each [`generate`]): the harness checks
/// that opening the view or choosing a theme doesn't count here.
static ASKS: AtomicU32 = AtomicU32::new(0);
/// Stills taken of the camera.
static STILLS: AtomicU32 = AtomicU32::new(0);
/// Calls built.
static REQUESTS: AtomicU32 = AtomicU32::new(0);
/// The next result's frame key number.
static NEXT: AtomicU64 = AtomicU64::new(1);
/// The next request's tag number (one count for every view: the pre-join's
/// and the meeting's).
static NEXT_TAG: AtomicU64 = AtomicU64::new(1);
/// The requests not answered yet, by tag: whether their view closed.
static OPEN: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);

fn open_requests<R>(f: impl FnOnce(&mut HashMap<String, bool>) -> R) -> R {
    let mut g = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(HashMap::new))
}

/// A new request's tag, unique in the process (`eventsReply`'s id).
pub fn new_tag() -> String {
    let tag = format!("styleMyRoom:{}", NEXT_TAG.fetch_add(1, Ordering::SeqCst));
    open_requests(|m| m.insert(tag.clone(), false));
    tag
}

/// The view that sent `tag` closed: its answer's pictures are dropped as
/// they come.
pub fn cancel(tag: &str) {
    open_requests(|m| {
        if let Some(c) = m.get_mut(tag) {
            *c = true;
        }
    });
}

/// `tag`'s answer, for its view: `None` (its pictures forgotten) when the
/// view closed first.
pub fn settle(
    tag: &str,
    out: Result<Vec<String>, Failure>,
) -> Option<Result<Vec<String>, Failure>> {
    if open_requests(|m| m.remove(tag)).unwrap_or(false) {
        if let Ok(keys) = &out {
            clear(keys);
        }
        return None;
    }
    Some(out)
}

unsafe extern "C" {
    // vfxpicture.cpp: the RGBA picture, cut to cover out_w x out_h, as a
    // JPEG handed to `sink` (in memory, no file).
    fn ost_still_to_jpeg(
        rgba: *const u8,
        width: i32,
        height: i32,
        out_w: i32,
        out_h: i32,
        quality: i32,
        ctx: *mut std::ffi::c_void,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const u8, usize),
    ) -> bool;
}

/// ECS Calling's number `key`, within 1..=`max`, else `default`.
fn ecs_number(key: &str, default: u64, max: u64) -> u64 {
    teams_cli::api::ecs::setting("calling", key)
        .and_then(|v| v.as_u64().or_else(|| v.as_str()?.trim().parse().ok()))
        .filter(|n| (1..=max).contains(n))
        .unwrap_or(default)
}

pub fn generation_limit() -> u64 {
    ecs_number("styleMyRoomGenerationLimit", GENERATION_LIMIT, 10_000)
}

pub fn storage_limit() -> u64 {
    ecs_number("styleMyRoomStorageLimit", STORAGE_LIMIT, 10_000)
}

pub fn parallel() -> u64 {
    ecs_number("styleMyRoomGenerationInParallel", PARALLEL, 4)
}

/// The theme `key`'s moodId: ECS's map, else Teams' own.
pub fn mood_id(key: &str) -> Option<String> {
    let from_ecs = teams_cli::api::ecs::setting("calling", "styleMyRoomMoodIdI18nKeyMap")
        .and_then(|v| mood_from_map(&v, key));
    from_ecs.or_else(|| {
        THEMES
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, m)| m.to_string())
    })
}

/// `key`'s moodId in ECS's `[{moodId, i18nKey: "calling_style_my_room_mood_<key>"}]`.
fn mood_from_map(map: &serde_json::Value, key: &str) -> Option<String> {
    let want = format!("calling_style_my_room_mood_{key}");
    map.as_array()?
        .iter()
        .find(|e| e.get("i18nKey").and_then(|k| k.as_str()) == Some(want.as_str()))?
        .get("moodId")?
        .as_str()
        .filter(|m| uuid::Uuid::parse_str(m).is_ok())
        .map(str::to_string)
}

/// Where today's count of generated backgrounds is kept.
fn count_path() -> std::path::PathBuf {
    crate::video_effects::uploads_dir()
        .parent()
        .map(|p| p.join("style-my-room.json"))
        .unwrap_or_else(|| std::env::temp_dir().join("ost-style-my-room.json"))
}

/// Today (UTC days since 1970).
fn today() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

/// Backgrounds generated on `day` per the count file's `text`.
fn count_on(text: &str, day: u64) -> u64 {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    if v.get("day").and_then(|d| d.as_u64()) == Some(day) {
        v.get("generated").and_then(|g| g.as_u64()).unwrap_or(0)
    } else {
        0
    }
}

/// Backgrounds generated today.
pub fn generated_today() -> u64 {
    count_on(
        &std::fs::read_to_string(count_path()).unwrap_or_default(),
        today(),
    )
}

fn add_generated(n: u64) {
    let day = today();
    let total = generated_today() + n;
    let path = count_path();
    if let Some(dir) = path.parent() {
        let _ = teams_cli::private_fs::create_private_dir(dir);
    }
    let body = serde_json::json!({ "day": day, "generated": total }).to_string();
    if let Err(e) = teams_cli::private_fs::write_private(&path, body.as_bytes()) {
        tracing::warn!("Style my room's count: {e}");
    }
}

/// What the view reads: the limits, today's count and the asks so far.
pub fn info() -> serde_json::Value {
    serde_json::json!({
        "themes": THEMES.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
        "generationLimit": generation_limit(),
        "storageLimit": storage_limit(),
        "generatedToday": generated_today(),
        "parallel": parallel(),
        "asks": ASKS.load(Ordering::SeqCst),
        "stills": STILLS.load(Ordering::SeqCst),
        "requests": REQUESTS.load(Ordering::SeqCst),
    })
}

/// One still of the camera (the preview's or the call's, before the video
/// effects), as a JPEG in memory. Only [`generate`] asks for it.
fn take_still() -> anyhow::Result<Vec<u8>> {
    let id = ask_still();
    let until = std::time::Instant::now() + STILL_WAIT;
    let frame = loop {
        if let Some(f) = taken_still(id) {
            break f;
        }
        if std::time::Instant::now() >= until {
            // Also drops a picture the camera took just now.
            drop_still(id);
            anyhow::bail!("no picture from the camera");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    STILLS.fetch_add(1, Ordering::SeqCst);
    let rgba = frame.rgba();
    let mut jpeg: Vec<u8> = Vec::new();
    unsafe extern "C" fn sink(ctx: *mut std::ffi::c_void, data: *const u8, len: usize) {
        // SAFETY: ctx is `jpeg` below, data/len Qt's buffer for this call.
        unsafe {
            (*(ctx as *mut Vec<u8>)).extend_from_slice(std::slice::from_raw_parts(data, len));
        }
    }
    // SAFETY: `rgba` holds width x height x 4 bytes for the call; the sink
    // only appends to `jpeg`, alive for the call.
    let ok = unsafe {
        ost_still_to_jpeg(
            rgba.as_ptr(),
            frame.width as i32,
            frame.height as i32,
            STILL_SIZE.0,
            STILL_SIZE.1,
            90,
            &mut jpeg as *mut Vec<u8> as *mut std::ffi::c_void,
            sink,
        )
    };
    anyhow::ensure!(ok && !jpeg.is_empty(), "the picture couldn't be made");
    Ok(jpeg)
}

/// A returned PNG as RGBA.
fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width, info.height);
    let px = match info.color_type {
        png::ColorType::Rgba => buf.get(..(w * h * 4) as usize)?.to_vec(),
        png::ColorType::Rgb => buf
            .get(..(w * h * 3) as usize)?
            .chunks(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        _ => return None,
    };
    Some((w, h, px))
}

/// Why a generation gave nothing, as the view says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// Today's [`generation_limit`] is used up (Teams' k2z6gnqh0).
    Limit,
    /// No still from the camera.
    Camera,
    /// The calls failed, timed out or answered no picture.
    Service,
}

impl Failure {
    pub fn code(self) -> &'static str {
        match self {
            Failure::Limit => "limit",
            Failure::Camera => "camera",
            Failure::Service => "service",
        }
    }
}

/// "Generate backgrounds" with the theme `key`: one still, the parallel
/// calls, the pictures that came back published as frames. Their keys, or
/// why there are none.
pub async fn generate(key: &str) -> Result<Vec<String>, Failure> {
    ASKS.fetch_add(1, Ordering::SeqCst);
    let mood = mood_id(key).ok_or(Failure::Service)?;
    let n = parallel();
    if generated_today() + n > generation_limit() {
        return Err(Failure::Limit);
    }
    let jpeg = tokio::task::spawn_blocking(take_still)
        .await
        .map_err(|_| Failure::Camera)?
        .map_err(|e| {
            tracing::warn!("Style my room: {e}");
            Failure::Camera
        })?;
    let client = teams_cli::api::client::TeamsClient::new()
        .await
        .map_err(|_| Failure::Service)?;
    let path = teams_cli::api::ecs::setting("calling", "styleMyRoomURL")
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    REQUESTS.fetch_add(n as u32, Ordering::SeqCst);
    let calls = (0..n).map(|_| api::score(&client, &path, &jpeg, &mood, false));
    let answers = tokio::time::timeout(
        api::TIMEOUT + Duration::from_secs(5),
        futures::future::join_all(calls),
    )
    .await
    .map_err(|_| Failure::Service)?;
    drop(jpeg);
    let mut keys = Vec::new();
    for a in answers {
        match a.ok().as_deref().and_then(decode_png) {
            Some((w, h, px)) => {
                let k = format!("style-my-room-{}", NEXT.fetch_add(1, Ordering::SeqCst));
                frames::publish(&k, w, h, px);
                keys.push(k);
            }
            None => tracing::warn!("Style my room: a call gave no picture"),
        }
    }
    if keys.is_empty() {
        return Err(Failure::Service);
    }
    add_generated(keys.len() as u64);
    Ok(keys)
}

/// Clear: forget the pictures `keys` (only Style my room's own).
pub fn clear(keys: &[String]) {
    for k in keys.iter().filter(|k| k.starts_with("style-my-room-")) {
        frames::clear(k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chips_are_teams_five_with_its_mood_ids() {
        let keys: Vec<_> = THEMES.iter().map(|(k, _)| *k).collect();
        assert_eq!(
            keys,
            ["clean_up", "fancy", "greenhouse", "celebration", "surprise"]
        );
        assert_eq!(
            mood_id("fancy").as_deref(),
            Some("0872e36a-410c-44f6-940e-12b64e46c467")
        );
        assert_eq!(mood_id("hearts"), None);
    }

    #[test]
    fn ecs_map_moods_win_when_they_are_ids() {
        let map = serde_json::json!([
            { "moodId": "11111111-2222-3333-4444-555555555555", "i18nKey": "calling_style_my_room_mood_fancy" },
            { "moodId": "not-an-id", "i18nKey": "calling_style_my_room_mood_greenhouse" },
        ]);
        assert_eq!(
            mood_from_map(&map, "fancy").as_deref(),
            Some("11111111-2222-3333-4444-555555555555")
        );
        assert_eq!(mood_from_map(&map, "greenhouse"), None);
        assert_eq!(mood_from_map(&map, "clean_up"), None);
    }

    #[test]
    fn the_count_is_today_s_only() {
        assert_eq!(count_on(r#"{"day":5,"generated":8}"#, 5), 8);
        assert_eq!(count_on(r#"{"day":4,"generated":8}"#, 5), 0);
        assert_eq!(count_on("", 5), 0);
    }

    #[test]
    fn clear_forgets_only_its_own_pictures() {
        frames::publish("style-my-room-test-a", 1, 1, vec![0, 0, 0, 255]);
        frames::publish("self-test-a", 1, 1, vec![0, 0, 0, 255]);
        clear(&["style-my-room-test-a".into(), "self-test-a".into()]);
        assert!(frames::latest("style-my-room-test-a").is_none());
        assert!(frames::latest("self-test-a").is_some());
        frames::clear("self-test-a");
    }

    /// Nothing asks the camera for a still but [`generate`]: take_still
    /// alone asks, and nothing is held at rest.
    #[test]
    fn only_generate_asks_the_camera() {
        let src = include_str!("style_my_room.rs");
        let asks = src.matches(concat!("ask_", "still()")).count();
        assert_eq!(asks, 1, "take_still alone asks the camera");
        assert!(!teams_cli::calling::webrtc_video::still_held());
    }

    /// Tags are unique across views; a request whose view closed before
    /// its answer drops the answer's pictures, and the others' answers go
    /// to their views as they are.
    #[test]
    fn a_closed_view_s_answer_drops_its_pictures() {
        let (a, b) = (new_tag(), new_tag());
        assert_ne!(a, b);
        frames::publish("style-my-room-test-late", 1, 1, vec![0, 0, 0, 255]);
        frames::publish("style-my-room-test-kept", 1, 1, vec![0, 0, 0, 255]);
        cancel(&a);
        assert_eq!(settle(&a, Ok(vec!["style-my-room-test-late".into()])), None);
        assert!(frames::latest("style-my-room-test-late").is_none());
        assert_eq!(
            settle(&b, Ok(vec!["style-my-room-test-kept".into()])),
            Some(Ok(vec!["style-my-room-test-kept".to_string()]))
        );
        assert!(frames::latest("style-my-room-test-kept").is_some());
        frames::clear("style-my-room-test-kept");
        // Answered: nothing is kept for it, and a late cancel changes nothing.
        cancel(&b);
        assert!(open_requests(|m| m.is_empty() || !m.contains_key(&b)));
        // A failure's answer of a closed view: nothing to drop.
        let c = new_tag();
        cancel(&c);
        assert_eq!(settle(&c, Err(Failure::Service)), None);
    }
}
