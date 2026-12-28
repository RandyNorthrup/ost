// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Video effects' drawn pictures, pixel checks, upload size and format
//! refusals, catalog/path/hex validation, player edge paths and filter
//! WebSocket error handling.

use super::*;
use futures::{SinkExt, StreamExt};
use serde_json::json;
use teams_cli::test_support::{MockServer, Reply};
use tokio::io::AsyncWriteExt;
use tokio_tungstenite::tungstenite::Message;

const AMS: &str = "https://us-api.asm.skype.com";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const APP: &str = "https://filters.example";
const LIMIT: Duration = Duration::from_secs(30);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("ost-vfx-media-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn own_folders() -> (test_roots::Guard, Scratch) {
    let scratch = Scratch::new();
    (test_roots::under(&scratch.0).await, scratch)
}

/// A 24-bit bottom-up BMP of `w x h` whose pixels come from `rgb(x, y)`
/// (top-down coordinates: `y = 0` is the top row).
pub(super) fn draw_bmp(w: u32, h: u32, mut rgb: impl FnMut(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let row_stride = (w * 3).div_ceil(4) * 4;
    let size = row_stride * h;
    let mut b = b"BM".to_vec();
    for v in [54 + size, 0, 54, 40, w, h] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    for v in [0, size, 2835, 2835, 0, 0] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    for row in (0..h).rev() {
        for x in 0..w {
            let [r, g, bl] = rgb(x, row);
            b.extend_from_slice(&[bl, g, r]);
        }
        b.resize(b.len() + (row_stride - w * 3) as usize, 0);
    }
    b
}

/// An RGBA PNG of `w x h` whose pixels come from `rgba(x, y)`.
fn draw_png(w: u32, h: u32, mut rgba: impl FnMut(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            pixels.extend_from_slice(&rgba(x, y));
        }
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(&pixels).unwrap();
    }
    out
}

/// Parse a baseline/progressive JPEG's width and height from its SOF marker.
fn jpeg_dimensions(bytes: &[u8]) -> Option<(u16, u16)> {
    if bytes.len() < 4 || bytes[0..2] != [0xFF, 0xD8] {
        return None;
    }
    let mut i = 2usize;
    while i + 4 < bytes.len() {
        while i < bytes.len() && bytes[i] != 0xFF {
            i += 1;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if len < 2 || i + len > bytes.len() {
            break;
        }
        if matches!(marker, 0xC0..=0xC3) && len >= 7 {
            let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]);
            let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]);
            return Some((w, h));
        }
        i += len;
    }
    None
}

/// Read `(Y, U, V)` at pixel `(x, y)` of an I420 `Picture`.
fn yuv_at(pic: &Picture, x: u32, y: u32) -> (u8, u8, u8) {
    let (w, h) = (pic.width as usize, pic.height as usize);
    let (xi, yi) = (x as usize, y as usize);
    let y_val = pic.data[yi * w + xi];
    let uv_base = w * h;
    let cw = w / 2;
    let ch = h / 2;
    let u_val = pic.data[uv_base + (yi / 2) * cw + (xi / 2)];
    let v_val = pic.data[uv_base + cw * ch + (yi / 2) * cw + (xi / 2)];
    (y_val, u_val, v_val)
}

fn y4m_frames(frames: u8) -> Vec<u8> {
    let mut b = b"YUV4MPEG2 W16 H16 F2:1 Ip A1:1 C420jpeg\n".to_vec();
    for n in 0..frames {
        b.extend_from_slice(b"FRAME\n");
        b.extend(std::iter::repeat_n(0x40 + n, 256));
        b.extend(std::iter::repeat_n(0x80, 2 * 64));
    }
    b
}

/// Uploading a drawn picture stores full + 280 px thumbnail JPEGs, lists them
/// through `uploads()`, draws the picture's colours at `(SEND_W, SEND_H)` onto
/// the camera, and flattens PNG alpha transparency to white.
#[tokio::test]
async fn uploaded_picture_preserves_drawn_colours_sizes_and_flattens_alpha() {
    let (_held, scratch) = own_folders().await;
    assert!(uploads().is_empty());

    // 400 x 400 BMP: top half red, bottom half blue.
    let bmp_path = scratch.0.join("red-blue.bmp");
    let bmp = draw_bmp(400, 400, |_x, y| {
        if y < 200 {
            [240, 20, 20]
        } else {
            [20, 20, 240]
        }
    });
    std::fs::write(&bmp_path, bmp).unwrap();

    let id = add_upload(&bmp_path).unwrap();
    assert!(is_upload_id(&id));
    let list = uploads();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, id);
    assert_eq!(list[0].mood, None);
    assert_eq!(
        list[0].thumb,
        uploads_dir().join(format!("{id}_thumb.jpeg"))
    );

    // Saved JPEG keeps original size (400x400); thumbnail scales to 280px wide.
    let full_bytes = std::fs::read(uploads_dir().join(format!("{id}.jpeg"))).unwrap();
    let thumb_bytes = std::fs::read(&list[0].thumb).unwrap();
    assert_eq!(jpeg_dimensions(&full_bytes), Some((400, 400)));
    assert_eq!(jpeg_dimensions(&thumb_bytes), Some((280, 280)));

    // Applying the upload draws it onto the camera at (SEND_W, SEND_H) with
    // red in the upper quarter and blue in the lower quarter.
    let map = json!({"videoBackground": id}).as_object().unwrap().clone();
    apply(&map);
    let deadline = tokio::time::Instant::now() + LIMIT;
    while background_state(&id) != "ready" {
        assert!(tokio::time::Instant::now() < deadline, "upload shown");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let Background::Picture(pic) = ost_vfx::current().background else {
        panic!("expected Background::Picture");
    };
    assert_eq!((pic.width, pic.height), (SEND_W, SEND_H));
    assert_eq!(pic.data.len(), (SEND_W * SEND_H * 3 / 2) as usize);
    let (_ty, tu, tv) = yuv_at(&pic, SEND_W / 2, SEND_H / 4);
    let (_by, bu, bv) = yuv_at(&pic, SEND_W / 2, (SEND_H * 3) / 4);
    assert!(tv > 180 && tu < 110, "top should be red, got U={tu} V={tv}");
    assert!(
        bu > 180 && bv < 120,
        "bottom should be blue, got U={bu} V={bv}"
    );

    // 360 x 360 RGBA PNG: transparent left half flattens to white, solid green
    // right half stays green.
    let png_path = scratch.0.join("alpha-green.png");
    let png = draw_png(360, 360, |x, _y| {
        if x < 180 {
            [0, 0, 0, 0]
        } else {
            [20, 220, 20, 255]
        }
    });
    std::fs::write(&png_path, png).unwrap();
    let alpha_id = add_upload(&png_path).unwrap();
    let mut p = Player::open(&uploads_dir().join(format!("{alpha_id}.jpeg"))).unwrap();
    let flat = p.next().unwrap();
    let (ly, lu, lv) = yuv_at(&flat, SEND_W / 4, SEND_H / 2);
    let (_ry, ru, rv) = yuv_at(&flat, (SEND_W * 3) / 4, SEND_H / 2);
    assert!(
        ly > 220 && (120..=136).contains(&lu) && (120..=136).contains(&lv),
        "transparent half should flatten to white, got Y={ly} U={lu} V={lv}"
    );
    assert!(
        ru < 100 && rv < 100,
        "right half should stay green, got U={ru} V={rv}"
    );

    assert!(remove_upload(&id));
    assert!(remove_upload(&alpha_id));
    assert!(uploads().is_empty());
}

/// `add_upload_in` refuses corrupt image bytes, undersized or over-wide
/// pictures, and unwritable destinations without leaving files behind, while
/// accepting the exact 4:1 aspect boundary.
#[test]
fn add_upload_refuses_corrupt_undersized_overwide_and_unwritable_targets() {
    let scratch = Scratch::new();
    let dir = scratch.0.join("uploads");

    // 1. Corrupt bytes with an allowed extension -> InvalidType (C++ returns 1).
    let corrupt = scratch.0.join("corrupt.png");
    std::fs::write(&corrupt, b"not a real png").unwrap();
    assert_eq!(add_upload_in(&corrupt, &dir), Err(AddError::InvalidType));
    assert!(uploads_in(&dir).is_empty());

    // 2. Too small (100 x 100 < 360) -> InvalidSize (C++ returns 2).
    let small = scratch.0.join("small.bmp");
    std::fs::write(&small, draw_bmp(100, 100, |_, _| [120, 120, 120])).unwrap();
    assert_eq!(add_upload_in(&small, &dir), Err(AddError::InvalidSize));
    assert!(uploads_in(&dir).is_empty());

    // 3. Too wide (1600 x 360, ratio 4.44 > 4.0) -> InvalidSize (C++ returns 2).
    let wide = scratch.0.join("wide.bmp");
    std::fs::write(&wide, draw_bmp(1600, 360, |_, _| [120, 120, 120])).unwrap();
    assert_eq!(add_upload_in(&wide, &dir), Err(AddError::InvalidSize));
    assert!(uploads_in(&dir).is_empty());

    // 4. Exact boundary (1440 x 360, ratio 4.0) -> accepted.
    let ok_wide = scratch.0.join("exact4x.bmp");
    std::fs::write(&ok_wide, draw_bmp(1440, 360, |_, _| [100, 150, 200])).unwrap();
    let id = add_upload_in(&ok_wide, &dir).unwrap();
    let saved = std::fs::read(dir.join(format!("{id}.jpeg"))).unwrap();
    assert_eq!(jpeg_dimensions(&saved), Some((1440, 360)));

    // 5. Destination path is a regular file -> create_private_dir fails -> Failed.
    let file_as_dir = scratch.0.join("not-a-dir");
    std::fs::write(&file_as_dir, b"keep").unwrap();
    assert_eq!(add_upload_in(&ok_wide, &file_as_dir), Err(AddError::Failed));
    assert_eq!(std::fs::read(&file_as_dir).unwrap(), b"keep");

    // 6. Destination directory just under PATH_MAX (4096 bytes) so
    // create_private_dir succeeds, while `<dir>/<uuid>.jpeg` exceeds PATH_MAX
    // and C++ save_private_jpeg returns 3 -> Failed with nothing left behind.
    let mut deep = scratch.0.join("deep");
    let seg = "a".repeat(200);
    while deep.as_os_str().len() + 201 < 4065 {
        deep = deep.join(&seg);
    }
    let rem = 4065usize.saturating_sub(deep.as_os_str().len() + 1);
    if rem > 0 {
        deep = deep.join("b".repeat(rem));
    }
    assert!(deep.as_os_str().len() < 4096);
    assert!(deep.as_os_str().len() + 42 > 4096);
    let good = scratch.0.join("good.bmp");
    std::fs::write(&good, draw_bmp(360, 360, |_, _| [80, 90, 100])).unwrap();
    assert_eq!(add_upload_in(&good, &deep), Err(AddError::Failed));
    assert!(uploads_in(&deep).is_empty());
}

/// Catalog entries without `src`, background URLs with backslashes, empty
/// tenant/theme object ids and wrong-length hex strings are refused with zero
/// network requests and nothing written.
#[tokio::test]
async fn catalog_paths_and_hex_refuse_malformed_inputs() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();

    // Entry with non-empty id but empty/missing src is skipped.
    let list = parse_catalog(
        r#"{"videoBackgroundImages":[
            {"id":"Microsoft_missing_src","name":"Missing"},
            {"id":"Microsoft_empty_src","name":"Empty","src":""},
            {"id":"Microsoft_ok","name":"Ok","src":"/bg/ok.jpg","thumb_src":"/bg/ok_t.jpg"}
        ]}"#,
    );
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "Microsoft_ok");

    // Backslash in filename is refused by local_path and download sends nothing.
    let backslash = Entry {
        id: "Microsoft_bs".into(),
        name: "Bad".into(),
        animated: false,
        src: format!("{CDN}/bg/a\\b.jpg"),
        thumb: String::new(),
    };
    assert!(local_path(&backslash).is_none());
    assert_eq!(
        download(&backslash).await.unwrap_err().to_string(),
        "Not a background's address"
    );

    // Empty object id refused by tenant_file, download_tenant, theme_file, theme_image.
    assert!(tenant_file("", "thumb").is_none());
    assert!(theme_file("").is_none());
    let empty_tenant = TenantEntry {
        id: TENANT_PREFIX.into(),
        name: "Empty".into(),
        required: false,
        thumb: tenant_dir().join("unused.thumb"),
        src: format!("{AMS}/v1/objects/empty/views/imgpsh_fullsize"),
        thumb_src: String::new(),
    };
    assert_eq!(
        download_tenant(&empty_tenant)
            .await
            .unwrap_err()
            .to_string(),
        "Not an organization background"
    );
    assert_eq!(
        theme_image(&format!("{AMS}/v1/objects//views/imgo")).await,
        ""
    );
    assert!(server.requests().is_empty());

    // Wrong-length hex strings are refused; mixed-case 6-digit hex parses.
    assert_eq!(parse_hex("#"), None);
    assert_eq!(parse_hex("#123"), None);
    assert_eq!(parse_hex("#1234567"), None);
    assert_eq!(parse_hex("#1a2B3c"), Some([0x1a, 0x2b, 0x3c]));
}

/// `preview_colour_in` samples exact pixels across a drawn picture, clamps
/// out-of-range coordinates, and returns `None` for zero-width, zero-height or
/// truncated buffers.
#[test]
fn preview_colour_samples_drawn_pixels_and_refuses_empty_frames() {
    use teams_cli::calling::frames::Frame;

    let rgba = [
        [10, 20, 30, 255],
        [40, 50, 60, 255],
        [70, 80, 90, 255],
        [100, 110, 120, 255],
    ]
    .concat();
    let f = Frame::from_rgba(2, 2, rgba);
    assert_eq!(preview_colour_in(&f, 0.0, 0.0), Some([10, 20, 30]));
    assert_eq!(preview_colour_in(&f, 1.0, 0.0), Some([40, 50, 60]));
    assert_eq!(preview_colour_in(&f, 0.0, 1.0), Some([70, 80, 90]));
    assert_eq!(preview_colour_in(&f, 1.0, 1.0), Some([100, 110, 120]));
    assert_eq!(preview_colour_in(&f, -3.0, 4.0), Some([70, 80, 90]));
    assert_eq!(preview_colour_in(&f, 4.0, -3.0), Some([40, 50, 60]));

    assert_eq!(
        preview_colour_in(&Frame::from_rgba(0, 2, vec![]), 0.5, 0.5),
        None
    );
    assert_eq!(
        preview_colour_in(&Frame::from_rgba(2, 0, vec![]), 0.5, 0.5),
        None
    );
    assert_eq!(
        preview_colour_in(&Frame::from_rgba(2, 2, vec![1, 2, 3, 255]), 1.0, 1.0),
        None
    );
}

/// `load_background` on an organization background when `tenant_loaded()` is
/// false first runs `load_tenant()`, then fetches the image and draws its
/// pixels onto the camera.
#[tokio::test]
async fn load_background_fetches_unloaded_tenant_and_draws_its_picture() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    test_roots::set_ecs(Some(Some(json!({
        "TeamsNorthstar": {
            "calling": {"enableTenantMeetingBackgroundImages": true}
        }
    }))));
    let map = json!({"videoBackground": "tenant:0-fresh"})
        .as_object()
        .unwrap()
        .clone();
    test_roots::set_settings(Some(map.clone()));

    let policies = format!("{MT}/beta/users/effectivePolicies");
    let thumb_url = format!("{AMS}/v1/objects/0-fresh/views/imgo");
    let img_url = format!("{AMS}/v1/objects/0-fresh/views/imgpsh_fullsize");
    server.json(
        "POST",
        &policies,
        200,
        json!({"teamsMeetingBrandingPolicy": {"value": {
            "enableMeetingBackgroundImages": true,
            "meetingBackgroundImages": [{
                "name": "Fresh Blue",
                "imageUri": format!("{AMS}/v1/objects/0-fresh"),
                "order": 1,
            }]
        }}}),
    );
    server.on("GET", &thumb_url, |_| {
        Reply::bytes(200, "image/jpeg", b"t".to_vec())
    });
    let blue_bmp = draw_bmp(360, 360, |_, _| [20, 20, 240]);
    server.on("GET", &img_url, move |_| {
        Reply::bytes(200, "image/bmp", blue_bmp.clone())
    });

    assert!(!tenant_loaded());
    apply(&map);
    let generation = GENERATION.load(Ordering::SeqCst);
    let deadline = tokio::time::Instant::now() + LIMIT;
    while background_state("tenant:0-fresh") != "ready" {
        assert!(tokio::time::Instant::now() < deadline, "tenant fresh ready");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    assert!(tenant_loaded());
    assert_eq!(SHOWN.load(Ordering::SeqCst), generation);
    assert_eq!(server.requests_to(&policies).len(), 1);
    assert_eq!(server.requests_to(&img_url).len(), 1);
    let Background::Picture(pic) = ost_vfx::current().background else {
        panic!("expected Background::Picture");
    };
    assert_eq!((pic.width, pic.height), (SEND_W, SEND_H));
    let (_y, u, v) = yuv_at(&pic, SEND_W / 2, SEND_H / 2);
    assert!(u > 180 && v < 120, "expected blue picture, got U={u} V={v}");
}

/// `play` returns immediately without overwriting the camera when an animated
/// background's generation is already stale, and breaks cleanly if a truncated
/// animation ends on a subsequent frame while a camera reads it.
#[tokio::test]
async fn play_skips_stale_animation_and_ends_when_stream_stops() {
    let (_held, scratch) = own_folders().await;

    // 1. Stale generation on an animated Y4M: existing Portrait blur stays on
    // the camera and SHOWN is untouched.
    let anim_path = scratch.0.join("stale.y4m");
    std::fs::write(&anim_path, y4m_frames(4)).unwrap();
    let mut s = ost_vfx::current();
    s.background = Background::Blur(Blur::Portrait);
    ost_vfx::set(s);
    let stale_gen = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let current_gen = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let shown_before = SHOWN.load(Ordering::SeqCst);
    assert_ne!(stale_gen, current_gen);
    play(&anim_path, stale_gen).unwrap();
    assert!(matches!(
        ost_vfx::current().background,
        Background::Blur(Blur::Portrait)
    ));
    assert_eq!(SHOWN.load(Ordering::SeqCst), shown_before);

    // 2. An animated background whose cache file is truncated while playing
    // (larger than FFmpeg's 32 KB AVIO read buffer so frame 2 must read from
    // disk): once a camera reads it, `player.next()` returns None and `play`
    // exits cleanly without needing GENERATION to change.
    let (w, h) = (320usize, 240usize);
    let mut big = format!("YUV4MPEG2 W{w} H{h} F2:1 Ip A1:1 C420jpeg\n").into_bytes();
    for y_val in [0x44u8, 0x88u8] {
        big.extend_from_slice(b"FRAME\n");
        big.extend(std::iter::repeat_n(y_val, w * h));
        big.extend(std::iter::repeat_n(0x80, (w / 2) * (h / 2) * 2));
    }
    let gone_path = scratch.0.join("truncated-midplay.y4m");
    std::fs::write(&gone_path, &big).unwrap();
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let path_for_play = gone_path.clone();
    let handle = tokio::task::spawn_blocking(move || play(&path_for_play, generation));
    let deadline = tokio::time::Instant::now() + LIMIT;
    while SHOWN.load(Ordering::SeqCst) != generation {
        assert!(tokio::time::Instant::now() < deadline, "big.y4m shown");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    // Truncate the file before the camera wakes the player up.
    std::fs::write(&gone_path, b"").unwrap();
    let Background::Animated(anim) = ost_vfx::current().background else {
        panic!("expected Background::Animated");
    };
    let shown_frame = anim.frame().expect("first frame shown");
    assert_eq!((shown_frame.width, shown_frame.height), (SEND_W, SEND_H));
    assert_eq!(shown_frame.data[0], 0x44);
    tokio::time::timeout(LIMIT, handle)
        .await
        .expect("play exits when stream ends")
        .unwrap()
        .unwrap();
    assert_eq!(GENERATION.load(Ordering::SeqCst), generation);
}

/// The filter frame WebSocket stays alive across idle periods (`next_frame`
/// timeout), ignores non-binary and truncated replies without corrupting the
/// camera frame, applies valid processed pixels, and releases `FILTER_BUSY` on
/// a WebSocket protocol error.
#[tokio::test]
async fn filter_socket_ignores_idle_nonbinary_and_malformed_answers_and_recovers_on_drop() {
    let _ws = test_roots::ws_lock().await;
    let (w, h) = (6u32, 4u32);
    let url = filter_socket_for(APP);
    ost_vfx::filter::set_active(true);

    let mut ws = crate::loopback_ws::connect_as(&url, APP).await.unwrap();

    // Wait past one 500 ms next_frame poll with no camera frames so the server
    // takes the `None => continue` branch and stays connected.
    tokio::time::sleep(Duration::from_millis(600)).await;

    let camera = |y: u8, u: u8, v: u8| {
        let mut f = vec![y; 24];
        f.extend([u; 6]);
        f.extend([v; 6]);
        f
    };

    // Frame 1: page replies with a non-binary Text message -> ignored, camera
    // frame stays untouched.
    let mut f1 = camera(40, 50, 60);
    ost_vfx::filter::apply(w, h, &mut f1, false);
    let sent1 = loop {
        let m = tokio::time::timeout(Duration::from_secs(10), ws.next())
            .await
            .expect("frame 1 delivered after idle")
            .unwrap()
            .unwrap();
        if let Message::Binary(b) = m {
            break decode_frame(&b).unwrap();
        }
    };
    assert_eq!((sent1.width, sent1.height), (w, h));
    assert!(sent1.data[..24].iter().all(|&y| y == 40));
    ws.send(Message::Text("not-a-frame".into())).await.unwrap();

    // Frame 2: page replies with truncated binary bytes -> answer_to returns
    // None, camera frame is not replaced with garbage.
    let mut f2 = camera(45, 55, 65);
    ost_vfx::filter::apply(w, h, &mut f2, false);
    assert_eq!(f2, camera(45, 55, 65));
    let sent2 = loop {
        let m = tokio::time::timeout(Duration::from_secs(10), ws.next())
            .await
            .expect("frame 2 delivered")
            .unwrap()
            .unwrap();
        if let Message::Binary(b) = m {
            break decode_frame(&b).unwrap();
        }
    };
    assert!(sent2.seq > sent1.seq);
    ws.send(Message::Binary(vec![1, 2, 3, 4].into()))
        .await
        .unwrap();

    // Frame 3: page sends a valid processed NV12 frame -> replaces next camera frame.
    let mut f3 = camera(50, 60, 70);
    ost_vfx::filter::apply(w, h, &mut f3, false);
    assert_eq!(f3, camera(50, 60, 70));
    let sent3 = loop {
        let m = tokio::time::timeout(Duration::from_secs(10), ws.next())
            .await
            .expect("frame 3 delivered")
            .unwrap()
            .unwrap();
        if let Message::Binary(b) = m {
            break decode_frame(&b).unwrap();
        }
    };
    let mut processed = vec![11u8; 24];
    processed.extend([22, 33].repeat(6));
    let answer = ost_vfx::filter::Frame {
        width: w,
        height: h,
        seq: sent3.seq,
        data: processed,
    };
    ws.send(Message::Binary(encode_frame(&answer).into()))
        .await
        .unwrap();

    let end = std::time::Instant::now() + Duration::from_secs(10);
    let out = loop {
        let mut f = camera(50, 60, 70);
        ost_vfx::filter::apply(w, h, &mut f, false);
        if f[0] == 11 {
            break f;
        }
        assert!(std::time::Instant::now() < end, "processed frame arrived");
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    assert_eq!(out, camera(11, 22, 33));

    // Frame 4: trigger a WebSocket protocol error by writing an unmasked
    // malformed 1-byte Close frame (RFC 6455 forbids 1-byte close payload)
    // directly to the underlying TCP stream while the server awaits our reply.
    let mut f4 = camera(60, 70, 80);
    ost_vfx::filter::apply(w, h, &mut f4, false);
    let _ = tokio::time::timeout(Duration::from_secs(10), ws.next())
        .await
        .expect("frame 4 delivered")
        .unwrap()
        .unwrap();
    ws.get_mut().write_all(&[0x88, 0x01, 0x00]).await.unwrap();
    let _ = ws.get_mut().shutdown().await;
    drop(ws);
    // Clear frame 4 from the inbound slot before ws2 connects so ws2 cannot
    // receive stale frame 4 ahead of frame 5.
    ost_vfx::filter::set_active(false);

    // Server handles the error and releases FILTER_BUSY so a new connection
    // succeeds and receives camera frames again.
    let end = std::time::Instant::now() + Duration::from_secs(10);
    let mut ws2 = loop {
        match crate::loopback_ws::connect_as(&url, APP).await {
            Ok(s) => break s,
            Err(_) if std::time::Instant::now() < end => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(e) => panic!("reconnect after protocol error failed: {e}"),
        }
    };
    ost_vfx::filter::set_active(true);
    let mut f5 = camera(70, 80, 90);
    ost_vfx::filter::apply(w, h, &mut f5, false);
    let sent5 = loop {
        let m = tokio::time::timeout(Duration::from_secs(10), ws2.next())
            .await
            .expect("frame 5 delivered on reconnected socket")
            .unwrap()
            .unwrap();
        if let Message::Binary(b) = m {
            break decode_frame(&b).unwrap();
        }
    };
    assert_eq!((sent5.width, sent5.height), (w, h));
    assert!(sent5.data[..24].iter().all(|&y| y == 70));
    let _ = ws2.close(None).await;
    ost_vfx::filter::set_active(false);
}
