// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Video effects' files: Teams' catalog and its backgrounds from the CDN,
//! your organization's from the media store, a meeting theme's picture,
//! the copies kept of them, and the player showing a still or animated
//! background. In folders of the test's own ([`test_roots`]), against the
//! engine's local HTTPS test server (teams_cli::test_support).

use super::*;
use serde_json::json;
use teams_cli::test_support::{MockServer, Reply};

const AMS: &str = "https://us-api.asm.skype.com";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const LIMIT: Duration = Duration::from_secs(30);

/// A folder of the test's own, removed after.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("ost-vfx-files-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The backgrounds kept in a folder of the test's own, and the effects'
/// state the test's alone, until both go.
async fn own_folders() -> (test_roots::Guard, Scratch) {
    let scratch = Scratch::new();
    (test_roots::under(&scratch.0).await, scratch)
}

/// Wait (at most [`LIMIT`]) until `done`.
async fn until(what: &str, mut done: impl FnMut() -> bool) {
    tokio::time::timeout(LIMIT, async {
        while !done() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{what}"));
}

fn entry(id: &str, src: &str) -> Entry {
    Entry {
        id: id.into(),
        name: id.into(),
        animated: false,
        src: src.into(),
        thumb: String::new(),
    }
}

/// A 16 x 16 grey picture (PGM).
fn pgm() -> Vec<u8> {
    let mut b = b"P5\n16 16\n255\n".to_vec();
    b.extend(std::iter::repeat_n(0x5a, 256));
    b
}

/// An animation of `frames` 16 x 16 frames at 2 a second (Y4M), each a
/// grey of its own: 0x40, 0x41, ...
fn y4m(frames: u8) -> Vec<u8> {
    let mut b = b"YUV4MPEG2 W16 H16 F2:1 Ip A1:1 C420jpeg\n".to_vec();
    for n in 0..frames {
        b.extend_from_slice(b"FRAME\n");
        b.extend(std::iter::repeat_n(0x40 + n, 256));
        b.extend(std::iter::repeat_n(0x80, 2 * 64));
    }
    b
}

/// A 360 x 360 24-bit BMP, the smallest picture Add new takes
/// (vfxpicture.cpp): a still picture to the player (a PGM, a format it
/// doesn't know for a still one, it plays as an animation).
fn bmp_bytes() -> Vec<u8> {
    let (w, h) = (360u32, 360u32);
    let size = w * h * 3;
    let mut b = b"BM".to_vec();
    for v in [54 + size, 0, 54, 40, w, h] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    for v in [0, size, 2835, 2835, 0, 0] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.resize(b.len() + size as usize, 0x80);
    b
}

/// [`bmp_bytes`] as a file in `dir`, as Add new takes one.
fn bmp(dir: &Path) -> PathBuf {
    let path = dir.join("mine.bmp");
    std::fs::write(&path, bmp_bytes()).unwrap();
    path
}

fn settings(v: serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    v.as_object().unwrap().clone()
}

/// [`apply`] `map`, never a background from the network: apply loads one
/// on the app's runtime, where the test server isn't reached (its route
/// is the test thread's own).
fn apply_own(map: &serde_json::Map<String, serde_json::Value>) {
    let c = enforce(choice(map), &Enforcement::current());
    assert!(
        !matches!(&c, Choice::Catalog(id) if !is_upload_id(id)),
        "{c:?} would be fetched"
    );
    apply(map);
}

/// The background now set on the camera.
fn shown() -> Background {
    ost_vfx::current().background
}

/// The grey of an animation's frame as the camera has it (which tells the
/// player a camera uses it).
fn grey(anim: &Animated) -> Option<u8> {
    anim.frame().map(|p| p.data[0])
}

// ---- Teams' catalog and its backgrounds ----

/// The catalog comes from Teams' CDN and is kept; when the CDN fails, or
/// answers with no catalog, the kept copy is used (and not overwritten);
/// with none kept there is none.
#[tokio::test]
async fn the_catalog_is_kept_for_when_the_cdn_fails() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    let text = json!({"videoBackgroundImages": [{
        "id": "Microsoft_1", "name": "Office", "filetype": "mp4",
        "src": "/bg/office.mp4", "thumb_src": "/bg/office.jpg"
    }]})
    .to_string();
    server.on("GET", CATALOG_URL, move |_| Reply::text(200, &text));
    let list = load_catalog().await;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "Microsoft_1");
    assert_eq!(list[0].src, format!("{CDN}/bg/office.mp4"));
    assert_eq!(catalog(), list);
    let kept = dir().join("animated.json");
    assert_eq!(
        parse_catalog(&std::fs::read_to_string(&kept).unwrap()),
        list
    );

    server.on("GET", CATALOG_URL, |_| Reply::text(503, "down"));
    assert_eq!(load_catalog().await, list);
    server.on("GET", CATALOG_URL, |_| Reply::text(200, "{}"));
    assert_eq!(load_catalog().await, list);
    assert_eq!(
        parse_catalog(&std::fs::read_to_string(&kept).unwrap()),
        list
    );

    std::fs::remove_file(&kept).unwrap();
    server.on("GET", CATALOG_URL, |_| Reply::text(503, "down"));
    assert!(load_catalog().await.is_empty());
    assert!(catalog().is_empty());
    assert_eq!(server.requests_to(CATALOG_URL).len(), 4);
}

/// A background is downloaded once, over https only, into the
/// backgrounds folder under its address's file name, and kept; a refused
/// one is an error and nothing is kept.
#[tokio::test]
async fn a_background_is_downloaded_once_over_https_only() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    let still = format!("{CDN}/bg/still.pgm");
    server.on("GET", &still, |_| {
        Reply::bytes(200, "image/x-portable-graymap", pgm())
    });
    let e = entry("Microsoft_2", &format!("{still}?v=2"));
    let path = download(&e).await.unwrap();
    assert_eq!(path, dir().join("still.pgm"));
    assert_eq!(std::fs::read(&path).unwrap(), pgm());
    assert!(!dir().join("still.part").exists());
    assert_eq!(download(&e).await.unwrap(), path);
    assert_eq!(server.requests_to(&still).len(), 1);

    // The same address over plain http: refused before anything is asked.
    let plain = format!("{CDN}/bg/plain.pgm");
    let http_src = plain.replacen("https", "http", 1);
    assert!(http_src.starts_with("http://"), "{http_src}");
    let http = entry("Microsoft_3", &http_src);
    assert_eq!(
        download(&http).await.unwrap_err().to_string(),
        "Backgrounds load over https only"
    );
    assert!(server.requests_to(&plain).is_empty());
    assert!(server.requests_to(&http_src).is_empty());
    assert!(!dir().join("plain.pgm").exists());
    let unnamed = entry("Microsoft_4", &format!("{CDN}/bg/"));
    assert_eq!(
        download(&unnamed).await.unwrap_err().to_string(),
        "Not a background's address"
    );
    let gone = format!("{CDN}/bg/gone.pgm");
    server.on("GET", &gone, |_| Reply::text(404, "no"));
    assert!(download(&entry("Microsoft_5", &gone)).await.is_err());
    assert!(!dir().join("gone.pgm").exists());
}

/// A kept file is replaced whole, through a temporary file of its own;
/// one that can't be written leaves nothing behind.
#[test]
fn kept_files_are_written_whole_or_not_at_all() {
    let s = Scratch::new();
    let p = s.0.join("a.img");
    write_atomic(&p, b"one").unwrap();
    write_atomic(&p, b"two").unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), b"two");
    assert_eq!(
        write_atomic(Path::new("/"), b"x").unwrap_err().to_string(),
        "No file name"
    );
    assert!(write_atomic(&s.0.join("no/such/x.img"), b"x").is_err());
    // A folder where it goes: not replaced, its temporary file removed.
    let taken = s.0.join("taken");
    std::fs::create_dir_all(taken.join("inside")).unwrap();
    assert!(write_atomic(&taken, b"x").is_err());
    let mut names: Vec<String> = std::fs::read_dir(&s.0)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["a.img", "taken"]);
}

// ---- The media store's pictures ----

/// A meeting theme's picture is fetched once from the media store with the
/// Skype token and kept, as `file://`; one that isn't a media store
/// object, or can't be had, is none.
#[tokio::test]
async fn a_meeting_themes_picture_is_fetched_once_and_kept() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    let uri = format!("{AMS}/v1/objects/0-wus-d3-theme/views/imgo");
    server.on("GET", &uri, |_| {
        Reply::bytes(200, "image/png", b"logo".to_vec())
    });
    let got = theme_image(&uri).await;
    let path = theme_dir().join("0-wus-d3-theme.img");
    assert_eq!(got, format!("file://{}", path.display()));
    assert_eq!(std::fs::read(&path).unwrap(), b"logo");
    let sent = server.requests_to(&uri);
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0]
            .header("Authorization")
            .is_some_and(|a| a.starts_with("skype_token ")),
        "{:?}",
        sent[0].header("Authorization")
    );
    assert_eq!(theme_image(&uri).await, got);
    assert_eq!(server.requests_to(&uri).len(), 1);

    assert_eq!(theme_image("https://example.com/logo.png").await, "");
    assert_eq!(theme_image(&format!("{AMS}/v1/objects/0|b")).await, "");
    let gone = format!("{AMS}/v1/objects/0-gone/views/imgo");
    server.on("GET", &gone, |_| Reply::text(404, "no"));
    assert_eq!(theme_image(&gone).await, "");
    assert!(!theme_dir().join("0-gone.img").exists());
}

/// Your organization's backgrounds as the meeting branding policy lists
/// them (an object id that isn't a file name passed over), each with its
/// thumbnail's file to come.
#[tokio::test]
async fn your_organizations_backgrounds_are_read_from_the_branding_policy() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    let policies = format!("{MT}/beta/users/effectivePolicies");
    server.json(
        "POST",
        &policies,
        200,
        json!({"teamsMeetingBrandingPolicy": {"value": {
            "enableMeetingBackgroundImages": true,
            "meetingBackgroundImages": [
                {"name": "Odd", "imageUri": format!("{AMS}/v1/objects/0|b"), "order": 2},
                {"name": "Lobby", "imageUri": format!("{AMS}/v1/objects/0-a"), "isRequired": true, "order": 1}
            ]
        }}}),
    );
    let list = fetch_tenant().await.unwrap();
    assert_eq!(
        list,
        [TenantEntry {
            id: "tenant:0-a".into(),
            name: "Lobby".into(),
            required: true,
            thumb: tenant_dir().join("0-a.thumb"),
            src: format!("{AMS}/v1/objects/0-a/views/imgpsh_fullsize"),
            thumb_src: format!("{AMS}/v1/objects/0-a/views/imgo"),
        }]
    );
    assert_eq!(server.requests_to(&policies).len(), 1);

    server.on("POST", &policies, |_| Reply::text(500, "down"));
    assert!(fetch_tenant().await.is_err());
}

fn tenant_entry(object: &str) -> TenantEntry {
    TenantEntry {
        id: format!("{TENANT_PREFIX}{object}"),
        name: object.into(),
        required: false,
        thumb: tenant_dir().join(format!("{object}.thumb")),
        src: format!("{AMS}/v1/objects/{object}/views/imgpsh_fullsize"),
        thumb_src: format!("{AMS}/v1/objects/{object}/views/imgo"),
    }
}

/// The thumbnails not fetched yet are fetched; one that fails is fetched
/// again next time (and a load waits a while after), the others not.
#[tokio::test]
async fn missing_thumbnails_are_fetched_until_they_all_came() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    let (a, b) = (tenant_entry("0-a"), tenant_entry("0-b"));
    *TENANT.lock().unwrap() = Some(vec![a.clone(), b.clone()]);
    server.on("GET", &a.thumb_src, |_| {
        Reply::bytes(200, "image/jpeg", b"a".to_vec())
    });
    server.on("GET", &b.thumb_src, |_| Reply::text(503, "down"));
    assert!(tenant_thumbs_missing());
    fetch_tenant_thumbs_noting().await;
    assert_eq!(std::fs::read(&a.thumb).unwrap(), b"a");
    assert!(!b.thumb.exists());
    assert!(tenant_thumbs_missing());
    assert!(!tenant_may_retry());
    assert_eq!(
        tenant()[0].json()["thumb"],
        format!("file://{}", a.thumb.display())
    );
    assert_eq!(tenant()[1].json()["thumb"], "");

    server.on("GET", &b.thumb_src, |_| {
        Reply::bytes(200, "image/jpeg", b"b".to_vec())
    });
    fetch_tenant_thumbs_noting().await;
    assert_eq!(std::fs::read(&b.thumb).unwrap(), b"b");
    assert!(!tenant_thumbs_missing());
    assert!(tenant_may_retry());
    assert!(fetch_tenant_thumbs().await);
    assert_eq!(server.requests_to(&a.thumb_src).len(), 1);
    assert_eq!(server.requests_to(&b.thumb_src).len(), 2);
}

/// One of your organization's backgrounds is fetched once from the media
/// store and kept; one whose id isn't a file name isn't fetched.
#[tokio::test]
async fn an_organization_background_is_fetched_once() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    let a = tenant_entry("0-a");
    server.on("GET", &a.src, |_| Reply::bytes(200, "image/jpeg", pgm()));
    let path = download_tenant(&a).await.unwrap();
    assert_eq!(path, tenant_dir().join("0-a.img"));
    assert_eq!(std::fs::read(&path).unwrap(), pgm());
    assert_eq!(download_tenant(&a).await.unwrap(), path);
    assert_eq!(server.requests_to(&a.src).len(), 1);

    let mut odd = tenant_entry("0-b");
    odd.id = format!("{TENANT_PREFIX}../0-b");
    assert_eq!(
        download_tenant(&odd).await.unwrap_err().to_string(),
        "Not an organization background"
    );
    let gone = tenant_entry("0-gone");
    server.on("GET", &gone.src, |_| Reply::text(404, "no"));
    assert!(download_tenant(&gone).await.is_err());
    assert!(!tenant_dir().join("0-gone.img").exists());
}

// ---- Playing a background ----

/// Your own picture, chosen, is shown once loaded; once it's gone a
/// choice of it fails and what covered the camera stays; None shows none.
#[tokio::test]
async fn your_own_picture_is_shown_and_a_removed_one_fails() {
    let (_held, scratch) = own_folders().await;
    let id = add_upload(&bmp(&scratch.0)).unwrap();
    let mine = settings(json!({"videoBackground": id}));
    apply_own(&mine);
    until("shown", || background_state(&id) == "ready").await;
    assert!(matches!(shown(), Background::Picture(_)), "not Picture");

    assert!(remove_upload(&id));
    apply_own(&mine);
    until("failed", || background_state(&id) == "failed").await;
    assert!(matches!(shown(), Background::Picture(_)), "not Picture");

    apply_own(&settings(json!({"videoBackground": "none"})));
    assert!(matches!(shown(), Background::None), "not None");
    assert_eq!(background_state(&id), "loading");
}

/// Another choice, as far as a player is concerned: it ends at its next
/// frame. Also when a test fails, so no player is left running (a test's
/// runtime waits for it).
struct ChooseAnother;

impl Drop for ChooseAnother {
    fn drop(&mut self) {
        GENERATION.fetch_add(1, Ordering::SeqCst);
    }
}

/// The animation's frames, from the start (16 x 16, 2 a second, each a
/// grey of its own, darker first), as the camera gets them.
fn served_animation() -> (MockServer, String) {
    let server = MockServer::start();
    let src = format!("{CDN}/bg/anim.y4m");
    server.on("GET", &src, |_| {
        Reply::bytes(200, "video/x-yuv4mpeg", y4m(20))
    });
    (server, src)
}

/// One of Teams' backgrounds, animated: the catalog loaded, it is
/// downloaded and played, resting on its first frame while no camera uses
/// it, then frame by frame.
#[tokio::test]
async fn an_animated_background_plays_while_a_camera_uses_it() {
    let (_held, _scratch) = own_folders().await;
    let (server, anim_src) = served_animation();
    *catalog_cell().lock().unwrap() = Vec::new();
    let text = json!({"videoBackgroundImages": [
        {"id": "Microsoft_anim", "filetype": "mp4", "src": "/bg/anim.y4m"}
    ]})
    .to_string();
    server.on("GET", CATALOG_URL, move |_| Reply::text(200, &text));
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let _stop = ChooseAnother;
    let camera = async {
        until("animated", || {
            SHOWN.load(Ordering::SeqCst) == generation && matches!(shown(), Background::Animated(_))
        })
        .await;
        let Background::Animated(anim) = shown() else {
            unreachable!()
        };
        // No camera for more than two frames' time.
        tokio::time::sleep(Duration::from_millis(1200)).await;
        let mut seen = vec![grey(&anim).unwrap()];
        until("frames after it", || {
            let g = grey(&anim).unwrap();
            if seen.last() != Some(&g) {
                seen.push(g);
            }
            seen.len() == 3
        })
        .await;
        GENERATION.fetch_add(1, Ordering::SeqCst);
        seen
    };
    let (played, seen) = tokio::join!(load_background("Microsoft_anim", generation), camera);
    played.unwrap();
    // The first frame was there when the camera came; later ones followed.
    let first = Player::open(&dir().join("anim.y4m"))
        .and_then(|mut p| p.next())
        .expect("the downloaded animation plays");
    assert_eq!(seen[0], first.data[0], "{seen:?}");
    assert!(seen[0] < seen[1] && seen[1] < seen[2], "{seen:?}");
    assert_eq!(SHOWN.load(Ordering::SeqCst), generation);
    assert_eq!(server.requests_to(&anim_src).len(), 1);
    assert_eq!(server.requests_to(CATALOG_URL).len(), 1);
}

/// Another choice stops an animation that is playing, while a camera
/// still uses it; a background not in the catalog, or not among your
/// organization's, isn't played.
#[tokio::test]
async fn another_choice_stops_an_animation() {
    let (_held, _scratch) = own_folders().await;
    let (_server, anim_src) = served_animation();
    *catalog_cell().lock().unwrap() = vec![entry("Microsoft_anim", &anim_src)];
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let _stop = ChooseAnother;
    let camera = async {
        until("animated", || {
            SHOWN.load(Ordering::SeqCst) == generation && matches!(shown(), Background::Animated(_))
        })
        .await;
        let Background::Animated(anim) = shown() else {
            unreachable!()
        };
        let first = grey(&anim);
        until("a second frame", || grey(&anim) != first).await;
        GENERATION.fetch_add(1, Ordering::SeqCst);
        // The camera stays on (for at most LIMIT).
        for _ in 0..LIMIT.as_millis() / 10 {
            let _ = grey(&anim);
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::select! {
        played = load_background("Microsoft_anim", generation) => played.unwrap(),
        () = camera => panic!("the animation didn't stop"),
    }

    let g = GENERATION.load(Ordering::SeqCst);
    assert_eq!(
        load_background("Microsoft_gone", g)
            .await
            .unwrap_err()
            .to_string(),
        "not in Teams' catalog"
    );
    *TENANT.lock().unwrap() = Some(Vec::new());
    assert_eq!(
        load_background("tenant:0-gone", g)
            .await
            .unwrap_err()
            .to_string(),
        "not among your organization's backgrounds"
    );
}

/// One of your organization's backgrounds, a still picture: fetched from
/// the media store and shown once.
#[tokio::test]
async fn an_organization_picture_is_shown() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    let a = tenant_entry("0-a");
    *TENANT.lock().unwrap() = Some(vec![a.clone()]);
    server.on("GET", &a.src, |_| {
        Reply::bytes(200, "image/bmp", bmp_bytes())
    });
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let _stop = ChooseAnother;
    tokio::time::timeout(LIMIT, load_background(&a.id, generation))
        .await
        .expect("shown once")
        .unwrap();
    assert_eq!(SHOWN.load(Ordering::SeqCst), generation);
    assert!(matches!(shown(), Background::Picture(_)), "not Picture");
    // Something else chosen meanwhile: not shown.
    GENERATION.fetch_add(1, Ordering::SeqCst);
    set_background(Background::None, generation);
    assert!(matches!(shown(), Background::Picture(_)), "not Picture");
    assert_eq!(server.requests_to(&a.src).len(), 1);
}

/// Load `bytes`, served as one of Teams' backgrounds named `name`, as far
/// as it goes: shown, or ended, within [`LIMIT`] (never left loading), then
/// another background chosen. Whether it was shown, and how the load
/// ended.
async fn play_served(server: &MockServer, name: &str, bytes: &'static [u8]) -> (bool, String) {
    let src = format!("{CDN}/bg/{name}");
    server.on("GET", &src, move |_| {
        Reply::bytes(200, "application/octet-stream", bytes.to_vec())
    });
    let id = format!("Microsoft_{name}");
    *catalog_cell().lock().unwrap() = vec![entry(&id, &src)];
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let load = load_background(&id, generation);
    tokio::pin!(load);
    let ended = tokio::select! {
        r = &mut load => Some(r),
        () = until("shown or ended", || SHOWN.load(Ordering::SeqCst) == generation) => None,
    };
    let shown = SHOWN.load(Ordering::SeqCst) == generation;
    GENERATION.fetch_add(1, Ordering::SeqCst);
    let ended = match ended {
        Some(r) => r,
        None => tokio::time::timeout(LIMIT, load)
            .await
            .expect("another choice ends it"),
    };
    (
        shown,
        ended.map_or_else(|e| e.to_string(), |()| "ok".into()),
    )
}

/// Files that play badly, played by the real player: a GIF of one frame
/// and a video whose first frame can't be decoded are shown (the one
/// frame, a later one); a download cut short in its first frame fails
/// ("has no picture"); one cut after it shows that frame. None is left
/// loading, and another choice ends each.
#[tokio::test]
async fn files_that_play_badly_are_shown_or_fail_never_left_loading() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    let _stop = ChooseAnother;
    let gif: &[u8] = include_bytes!("testdata/vfx-one-frame.gif");
    let undecodable: &[u8] = include_bytes!("testdata/vfx-first-frame-undecodable.mp4");
    let cut_in: &[u8] = include_bytes!("testdata/vfx-cut-in-first-frame.mp4");
    let cut_after: &[u8] = include_bytes!("testdata/vfx-cut-after-first-frame.mp4");
    assert_eq!(
        play_served(&server, "one.gif", gif).await,
        (true, "ok".into())
    );
    assert_eq!(
        play_served(&server, "undecodable.mp4", undecodable).await,
        (true, "ok".into())
    );
    assert_eq!(
        play_served(&server, "cut-in.mp4", cut_in).await,
        (false, "has no picture".into())
    );
    assert_eq!(
        play_served(&server, "cut-after.mp4", cut_after).await,
        (true, "ok".into())
    );
}

/// An animation's frame stays its time: until the planned time, at once
/// past it when late; after a rest (no camera), its own time from when it
/// is shown, not giving way at once to the next.
#[test]
fn an_animation_frame_stays_its_time_also_after_a_rest() {
    let t0 = std::time::Instant::now();
    let every = Duration::from_millis(500);
    assert_eq!(frame_until(t0, t0 + every, every, false), t0 + every);
    let late = t0 + every * 3;
    assert_eq!(frame_until(late, t0 + every, every, false), late);
    // The rest began a while before: the time planned then has passed.
    let back = t0 + Duration::from_secs(5);
    assert_eq!(frame_until(back, t0 + every, every, true), back + every);
}
