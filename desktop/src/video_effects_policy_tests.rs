// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Video effects' ECS flags, video filters policy, mandatory blur, green
//! screen, Style my room's licence gate, organization-background loading
//! (`load_tenant`, `start_load`, `ecs_loaded`), `reapply_if_enforcement_changed`,
//! `apply` and `retry_required`.

use super::*;
use serde_json::json;
use std::sync::atomic::AtomicUsize;
use teams_cli::test_support::{MockServer, Reply, signed_in_config};

const AMS: &str = "https://us-api.asm.skype.com";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const LIMIT: Duration = Duration::from_secs(30);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("ost-vfx-policy-{}", uuid::Uuid::new_v4()));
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

fn settings_map(v: serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    v.as_object().unwrap().clone()
}

fn ecs_doc(calling: serde_json::Value, host: serde_json::Value) -> serde_json::Value {
    json!({
        "TeamsNorthstar": {
            "calling": calling,
            "host": host,
        }
    })
}

fn branding_reply(images: serde_json::Value) -> serde_json::Value {
    json!({
        "teamsMeetingBrandingPolicy": {
            "value": {
                "enableMeetingBackgroundImages": true,
                "meetingBackgroundImages": images,
            }
        }
    })
}

fn tenant_entry(object: &str, required: bool) -> TenantEntry {
    TenantEntry {
        id: format!("{TENANT_PREFIX}{object}"),
        name: object.into(),
        required,
        thumb: tenant_dir().join(format!("{object}.thumb")),
        src: format!("{AMS}/v1/objects/{object}/views/imgpsh_fullsize"),
        thumb_src: format!("{AMS}/v1/objects/{object}/views/imgo"),
    }
}

async fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = tokio::time::Instant::now() + LIMIT;
    while !done() {
        assert!(tokio::time::Instant::now() < deadline, "{what}");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// ECS flags accept booleans and case-insensitive "true" strings, fall back to
/// their default when absent, and govern video filters policy, green screen
/// preference, mandatory blur and `Enforcement::current`.
#[tokio::test]
async fn ecs_flags_and_enforcement_modes_follow_teams_rules() {
    let (_held, _scratch) = own_folders().await;

    // ECS not loaded: every flag its default. (Said here: another test of
    // this process may have loaded the process's own ECS.)
    test_roots::set_ecs(Some(None));
    assert!(!ecs_is_loaded());
    assert!(!ecs_wait_loaded(Duration::ZERO).await);
    assert!(ecs_flag("enableMandatoryBackground", true));
    assert!(!ecs_flag("enableStyleMyRoom", false));

    // Boolean, string ("TRUE"/"false") and non-boolean values in Calling ECS.
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({
            "flagBoolTrue": true,
            "flagBoolFalse": false,
            "flagStrTrue": "TrUe",
            "flagStrFalse": "false",
            "flagNumber": 1,
            "enableMandatoryBackground": false,
            "enableRequiredTenantBackground": false,
            "enableMandatoryTenantBackground": false,
            "enableTenantMeetingBackgroundImages": true,
            "customVideoBackgroundsFilterByPolicy": "BlurOnly",
            "enableGreenScreenVideoEffectPreference": false,
        }),
        json!({}),
    ))));
    assert!(ecs_is_loaded());
    assert!(ecs_wait_loaded(Duration::from_secs(30)).await);
    assert!(ecs_flag("flagBoolTrue", false));
    assert!(!ecs_flag("flagBoolFalse", true));
    assert!(ecs_flag("flagStrTrue", false));
    assert!(!ecs_flag("flagStrFalse", true));
    assert!(!ecs_flag("flagNumber", true));
    assert!(ecs_flag("missingKey", true));
    assert!(!ecs_flag("missingKey", false));

    // Mandatory blur is false when ECS disables enableMandatoryBackground,
    // even if requireBackgroundEffect is true.
    REQUIRE_BACKGROUND_EFFECT.store(true, Ordering::SeqCst);
    assert!(!mandatory_blur());

    // Enforcement::current respects enableRequiredTenantBackground = false and
    // enableMandatoryTenantBackground = false, and reads ECS videoFiltersMode.
    let req = tenant_entry("0-req", true);
    *TENANT.lock().unwrap() = Some(vec![req.clone()]);
    let enf = Enforcement::current();
    assert_eq!(enf.required, None);
    assert!(!enf.mandatory_blur);
    assert_eq!(enf.offered, Some(vec!["tenant:0-req".into()]));
    assert_eq!(enf.filters.as_deref(), Some("BlurOnly"));
    assert!(!enf.org_images);

    // Green screen pref: calling false + host absent -> false.
    assert!(!green_screen_pref());

    // Host green-screen pref as string "true" overrides calling false.
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({
            "enableMandatoryBackground": true,
            "enableRequiredTenantBackground": true,
            "enableMandatoryTenantBackground": true,
            "enableTenantMeetingBackgroundImages": false,
            "customVideoBackgroundsFilterByPolicy": "",
            "enableGreenScreenVideoEffectPreference": false,
        }),
        json!({
            "enableGreenscreenVideoEffectPreference": "TRUE",
        }),
    ))));
    assert!(mandatory_blur());
    assert!(green_screen_pref());
    // Empty ECS filter mode is treated as None.
    assert_eq!(video_filters_policy(), None);
    let enf = Enforcement::current();
    assert_eq!(enf.required.as_deref(), Some("tenant:0-req"));
    assert!(enf.mandatory_blur);
    // enableTenantMeetingBackgroundImages = false turns org_images off too.
    assert!(!enf.org_images);

    // Host boolean true and calling true both enable green screen pref;
    // meeting policy overrides ECS customVideoBackgroundsFilterByPolicy.
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({
            "customVideoBackgroundsFilterByPolicy": "NoFilters",
            "enableGreenScreenVideoEffectPreference": true,
        }),
        json!({
            "enableGreenscreenVideoEffectPreference": true,
        }),
    ))));
    assert!(green_screen_pref());
    assert_eq!(video_filters_policy().as_deref(), Some("NoFilters"));
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({
            "customVideoBackgroundsFilterByPolicy": "NoFilters",
            "enableGreenScreenVideoEffectPreference": true,
        }),
        json!({
            "enableGreenscreenVideoEffectPreference": false,
        }),
    ))));
    assert!(green_screen_pref());
    // ECS spells Host either way; `host` counts where both are there.
    let off = json!({ "enableGreenScreenVideoEffectPreference": false });
    let host = |on: bool| json!({ "enableGreenscreenVideoEffectPreference": on });
    for (settings, on) in [
        (json!({ "calling": off, "Host": host(true) }), true),
        (json!({ "calling": off, "Host": host(false) }), false),
        (
            json!({ "calling": off, "host": host(false), "Host": host(true) }),
            false,
        ),
    ] {
        test_roots::set_ecs(Some(Some(json!({ "TeamsNorthstar": settings }))));
        assert_eq!(green_screen_pref(), on, "{settings}");
    }
    *FILTERS_POLICY.lock().unwrap() = Some("AllFilters".into());
    assert_eq!(video_filters_policy().as_deref(), Some("AllFilters"));
}

/// Style my room checks ECS Calling `enableStyleMyRoom` and (when ECS `host`
/// or `Host` sets `enableLicenseCheckForTeamsPremium`) asks the licence once,
/// retries when the licence returns `None`, and re-reads after
/// `licence_refreshed`.
#[tokio::test]
async fn style_my_room_gate_checks_ecs_and_asks_licence_once() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();

    // Licence check off: enableStyleMyRoom alone offers the tile.
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({"enableStyleMyRoom": true}),
        json!({"enableLicenseCheckForTeamsPremium": false}),
    ))));
    assert!(style_my_room_offered());

    // Licence check on via capital-"Host" string "true", but unsigned-in
    // client yields None: not offered, and `asked` resets so the next look
    // asks again.
    server.sign_in_with(teams_cli::config::Config::default());
    test_roots::set_ecs(Some(Some(json!({
        "TeamsNorthstar": {
            "calling": {"enableStyleMyRoom": true},
            "Host": {"enableLicenseCheckForTeamsPremium": "true"},
        }
    }))));
    assert!(!style_my_room_offered());
    // Wait for the spawned licence check to finish and clear `asked`.
    wait_for("seat asked cleared on None", || !seat_of(&SEAT).asked).await;
    assert!(!seat_of(&SEAT).on);

    // Now signed in with Teams Premium seat (`isTPManagement: true`) and
    // lowercase `host` boolean true: first look asks once and populates SEAT;
    // second look sees `asked == true` and does not re-ask; then offered.
    let mut cfg = signed_in_config();
    cfg.set_license_details(json!({"isTPManagement": true}));
    server.sign_in_with(cfg);
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({"enableStyleMyRoom": true}),
        json!({"enableLicenseCheckForTeamsPremium": true}),
    ))));
    assert!(!style_my_room_offered());
    // Calling again while the ask is in flight hits seat_ask_due -> None.
    assert!(!style_my_room_offered());
    wait_for("seat answer true", || seat_of(&SEAT).on).await;
    assert!(style_my_room_offered());

    // After licence_refreshed, SEAT keeps its answer until re-read, and a new
    // look reads the updated licence (now false).
    let mut cfg = signed_in_config();
    cfg.set_license_details(json!({"isTPManagement": false}));
    server.sign_in_with(cfg);
    licence_refreshed();
    assert!(seat_of(&SEAT).on);
    assert!(!seat_of(&SEAT).asked);
    assert!(style_my_room_offered());
    wait_for("seat answer false after refresh", || !seat_of(&SEAT).on).await;
    assert!(!style_my_room_offered());
}

/// Changing `set_require_background_effect` and `set_filters_policy` reapplies
/// effects only when the enforced background or green-screen state actually
/// changes, and `apply` writes every effect mode (blur kind, brightness, soft
/// focus, denoising default/off, green screen colour) into `ost_vfx`.
#[tokio::test]
async fn policy_changes_reapply_only_when_effective_mode_changes() {
    let (_held, _scratch) = own_folders().await;
    test_roots::set_ecs(Some(Some(ecs_doc(json!({}), json!({})))));

    // Start with blur portrait + all filters + denoising off + green screen on.
    let portrait = settings_map(json!({
        "videoBackground": "blur",
        "videoBlur": "portrait",
        "adjustBrightness": "true",
        "softFocus": "true",
        "videoDenoising": "false",
        "greenScreen": "true",
        "greenScreenColor": "#00B294",
    }));
    test_roots::set_settings(Some(portrait.clone()));
    set_filters_policy(Some("AllFilters"));
    let s = ost_vfx::current();
    assert!(matches!(s.background, Background::Blur(Blur::Portrait)));
    assert!(s.brightness);
    assert!(s.soft_focus);
    assert!(!s.denoise);
    assert_eq!(
        s.green_screen.as_ref().and_then(|g| g.color),
        Some([0, 0xB2, 0x94])
    );

    // Repeating the same filters policy is a no-op (GENERATION unchanged).
    let gen_before = GENERATION.load(Ordering::SeqCst);
    set_filters_policy(Some("AllFilters"));
    assert_eq!(GENERATION.load(Ordering::SeqCst), gen_before);

    // Switching to BlurAndDefaultBackgrounds keeps Blur(Portrait) AND keeps
    // green_screen_wanted == true: reapply_if_enforcement_changed sees neither
    // background nor green screen changed, so apply does not run.
    set_filters_policy(Some("BlurAndDefaultBackgrounds"));
    assert_eq!(GENERATION.load(Ordering::SeqCst), gen_before);
    assert_eq!(
        filters_policy().as_deref(),
        Some("BlurAndDefaultBackgrounds")
    );

    // Switching to BlurOnly keeps Blur(Portrait) unchanged, BUT turns
    // green_screen_wanted from true -> false: second branch of
    // reapply_if_enforcement_changed triggers apply, clearing green_screen.
    set_filters_policy(Some("BlurOnly"));
    assert!(GENERATION.load(Ordering::SeqCst) > gen_before);
    let s = ost_vfx::current();
    assert!(matches!(s.background, Background::Blur(Blur::Portrait)));
    assert!(s.green_screen.is_none());

    // Empty string clears filters_policy back to None, which also turns green
    // screen off; switch settings to None + default denoise (true).
    let none_with_green = settings_map(json!({
        "videoBackground": "none",
        "greenScreen": "true",
        "greenScreenColor": "not-hex",
    }));
    test_roots::set_settings(Some(none_with_green.clone()));
    apply(&none_with_green);
    let s = ost_vfx::current();
    assert!(matches!(s.background, Background::None));
    assert!(s.denoise);
    assert!(s.green_screen.is_none());

    // Turning on require_background_effect forces Standard blur; repeating true
    // is a no-op; turning it off restores Background::None.
    set_require_background_effect(true);
    let gen_mb = GENERATION.load(Ordering::SeqCst);
    assert!(matches!(
        ost_vfx::current().background,
        Background::Blur(Blur::Standard)
    ));
    set_require_background_effect(true);
    assert_eq!(GENERATION.load(Ordering::SeqCst), gen_mb);
    set_require_background_effect(false);
    assert!(matches!(ost_vfx::current().background, Background::None));

    // Re-enabling AllFilters with invalid hex keeps green screen on with None color.
    set_filters_policy(Some("AllFilters"));
    let s = ost_vfx::current();
    assert_eq!(s.green_screen.as_ref().map(|g| g.color), Some(None));
    set_filters_policy(Some(""));
    assert_eq!(filters_policy(), None);
}

/// `load_tenant` respects ECS `enableTenantMeetingBackgroundImages`, handles
/// branding-policy errors without requesting thumbnails, records cooldown on
/// thumbnail failure, and `fetch_tenant_thumbs` fails cleanly without sign-in.
#[tokio::test]
async fn load_tenant_handles_ecs_gate_policy_errors_and_thumbnail_outcomes() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    test_roots::set_settings(Some(settings_map(json!({"videoBackground": "none"}))));
    let policies = format!("{MT}/beta/users/effectivePolicies");

    // 1. ECS disables tenant meeting background images: empty list, loaded,
    // zero HTTP requests, no cooldown.
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({"enableTenantMeetingBackgroundImages": false}),
        json!({}),
    ))));
    let list = load_tenant().await;
    assert!(list.is_empty());
    assert!(tenant_loaded());
    assert!(TENANT_WITH_ECS.load(Ordering::SeqCst));
    assert!(tenant_may_retry());
    assert!(server.requests_to(&policies).is_empty());

    // 2. ECS enabled, effectivePolicies fails (500): list is None, previous
    // TENANT is not overwritten, zero AMS thumbnail calls, cooldown set.
    forget_tenant();
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({"enableTenantMeetingBackgroundImages": true}),
        json!({}),
    ))));
    server.on("POST", &policies, |_| Reply::text(500, "down"));
    let list = load_tenant().await;
    assert!(list.is_empty());
    assert!(!tenant_loaded());
    assert!(!tenant_may_retry());
    assert_eq!(server.requests_to(&policies).len(), 1);
    assert!(server.requests_to(AMS).is_empty());

    // 3. effectivePolicies succeeds with 1 entry, thumbnail 503 -> TENANT
    // loaded, thumbnail missing, cooldown set.
    let thumb_url = format!("{AMS}/v1/objects/0-bg1/views/imgo");
    server.json(
        "POST",
        &policies,
        200,
        branding_reply(json!([{
            "name": "HQ",
            "imageUri": format!("{AMS}/v1/objects/0-bg1"),
            "order": 1,
        }])),
    );
    server.on("GET", &thumb_url, |_| Reply::text(503, "busy"));
    let list = load_tenant().await;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "tenant:0-bg1");
    assert!(tenant_loaded());
    assert!(tenant_thumbs_missing());
    assert!(!tenant_may_retry());

    // 4. Thumbnail succeeds -> thumb written on disk, cooldown cleared.
    server.on("GET", &thumb_url, |_| {
        Reply::bytes(200, "image/jpeg", b"thumb-ok".to_vec())
    });
    let list = load_tenant().await;
    assert_eq!(list.len(), 1);
    assert!(!tenant_thumbs_missing());
    assert_eq!(std::fs::read(&list[0].thumb).unwrap(), b"thumb-ok");
    assert!(tenant_may_retry());

    // 5. fetch_tenant_thumbs when not signed in returns false and sends nothing.
    std::fs::remove_file(&list[0].thumb).unwrap();
    let ams_before = server.requests_to(AMS).len();
    server.sign_in_with(teams_cli::config::Config::default());
    assert!(!fetch_tenant_thumbs().await);
    assert_eq!(server.requests_to(AMS).len(), ams_before);
}

/// `start_tenant_load` / `start_load` refuses during cooldown or an active
/// load, fetches only missing thumbnails when already loaded (`!full`),
/// re-fetches the full list when `full` is set, and re-runs once if ECS
/// finishes loading mid-flight.
#[tokio::test]
async fn start_load_gates_concurrency_thumbs_only_and_ecs_midflight() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    test_roots::set_settings(Some(settings_map(json!({"videoBackground": "none"}))));
    let policies = format!("{MT}/beta/users/effectivePolicies");
    let thumb_url = format!("{AMS}/v1/objects/0-s1/views/imgo");

    // 1. Cooldown active -> start_tenant_load refuses (false) and calls nothing.
    note_tenant(false);
    let done_count = Arc::new(AtomicUsize::new(0));
    let c = done_count.clone();
    assert!(!start_tenant_load(move || {
        c.fetch_add(1, Ordering::SeqCst);
    }));
    assert_eq!(done_count.load(Ordering::SeqCst), 0);
    assert!(server.requests_to(&policies).is_empty());

    // 2. Concurrent call while TENANT_LOADING is true -> refused (false).
    note_tenant(true);
    TENANT_LOADING.store(true, Ordering::SeqCst);
    let c = done_count.clone();
    assert!(!start_tenant_load(move || {
        c.fetch_add(1, Ordering::SeqCst);
    }));
    assert_eq!(done_count.load(Ordering::SeqCst), 0);
    TENANT_LOADING.store(false, Ordering::SeqCst);

    // 3. Not loaded, ECS not loaded, server fails (500): runs load_tenant,
    // tenant stays unloaded, does NOT retry in the mid-flight check, calls done.
    test_roots::set_ecs(Some(None));
    server.on("POST", &policies, |_| Reply::text(500, "down"));
    let done = Arc::new(AtomicBool::new(false));
    let d = done.clone();
    assert!(start_tenant_load(move || d.store(true, Ordering::SeqCst)));
    wait_for("failed start_load done", || done.load(Ordering::SeqCst)).await;
    assert!(!tenant_loaded());
    assert!(!TENANT_LOADING.load(Ordering::SeqCst));
    assert_eq!(server.requests_to(&policies).len(), 1);

    // 4. Loaded without ECS, ECS still unloaded -> stays loaded with
    // TENANT_WITH_ECS == false and does NOT re-run load_tenant.
    note_tenant(true);
    server.json(
        "POST",
        &policies,
        200,
        branding_reply(json!([{
            "name": "Room 1",
            "imageUri": format!("{AMS}/v1/objects/0-s1"),
            "order": 1,
        }])),
    );
    server.on("GET", &thumb_url, |_| {
        Reply::bytes(200, "image/jpeg", b"t1".to_vec())
    });
    let done = Arc::new(AtomicBool::new(false));
    let d = done.clone();
    assert!(start_tenant_load(move || d.store(true, Ordering::SeqCst)));
    wait_for("pre-ecs start_load done", || done.load(Ordering::SeqCst)).await;
    assert!(tenant_loaded());
    assert!(!TENANT_WITH_ECS.load(Ordering::SeqCst));
    assert_eq!(server.requests_to(&policies).len(), 2);

    // 5. Already loaded, !full (start_tenant_load) with missing thumbnail and
    // ECS still unloaded: fetches ONLY the missing thumbnail (no effectivePolicies).
    std::fs::remove_file(tenant_dir().join("0-s1.thumb")).unwrap();
    assert!(tenant_thumbs_missing());
    let done = Arc::new(AtomicBool::new(false));
    let d = done.clone();
    assert!(start_tenant_load(move || d.store(true, Ordering::SeqCst)));
    wait_for("thumbs-only start_load done", || {
        done.load(Ordering::SeqCst)
    })
    .await;
    assert!(!tenant_thumbs_missing());
    assert_eq!(server.requests_to(&policies).len(), 2);
    assert_eq!(server.requests_to(&thumb_url).len(), 2);

    // 6. ECS arrives mid-flight during a pre-ECS load: start_load sees
    // `tenant_loaded() && !TENANT_WITH_ECS && ecs_is_loaded()` and immediately
    // re-runs load_tenant() with the new ECS settings (here disabling tenant
    // images so the list becomes empty without a 3rd policy request).
    forget_tenant();
    test_roots::set_ecs(Some(None));
    let test_tid = std::thread::current().id();
    let reply_body = branding_reply(json!([{
        "name": "Room 1",
        "imageUri": format!("{AMS}/v1/objects/0-s1"),
        "order": 1,
    }]));
    server.on("POST", &policies, move |_| {
        test_roots::set_ecs_for(
            test_tid,
            Some(ecs_doc(
                json!({"enableTenantMeetingBackgroundImages": false}),
                json!({}),
            )),
        );
        Reply::json(200, reply_body.clone())
    });
    let done = Arc::new(AtomicBool::new(false));
    let d = done.clone();
    assert!(start_tenant_load(move || d.store(true, Ordering::SeqCst)));
    wait_for("mid-flight ecs reload done", || done.load(Ordering::SeqCst)).await;
    assert!(tenant_loaded());
    assert!(TENANT_WITH_ECS.load(Ordering::SeqCst));
    assert!(tenant().is_empty());
    assert_eq!(server.requests_to(&policies).len(), 3);

    // 7. Loaded with ECS + full = true: re-reads effectivePolicies and does
    // not re-run a second time (TENANT_WITH_ECS is already true).
    test_roots::set_ecs(Some(Some(ecs_doc(
        json!({"enableTenantMeetingBackgroundImages": true}),
        json!({}),
    ))));
    server.json(
        "POST",
        &policies,
        200,
        branding_reply(json!([{
            "name": "Room 2",
            "imageUri": format!("{AMS}/v1/objects/0-s1"),
            "order": 1,
        }])),
    );
    let done = Arc::new(AtomicBool::new(false));
    let d = done.clone();
    assert!(start_load(
        true,
        Box::new(move || d.store(true, Ordering::SeqCst))
    ));
    wait_for("full reload done", || done.load(Ordering::SeqCst)).await;
    assert_eq!(tenant().len(), 1);
    assert_eq!(tenant()[0].name, "Room 2");
    assert_eq!(server.requests_to(&policies).len(), 4);
}

/// `ecs_loaded` reapplies enforcement, forgets the previous account's seat,
/// starts a full load when tenant backgrounds are unloaded or stale (loaded
/// before ECS), skips loading when already fresh with ECS, and falls back to
/// `notify_picker` when a load cannot start.
#[tokio::test]
async fn ecs_loaded_reloads_when_unloaded_or_stale_and_skips_when_fresh() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    server.mint_tokens();
    test_roots::set_settings(Some(settings_map(json!({"videoBackground": "none"}))));
    let policies = format!("{MT}/beta/users/effectivePolicies");
    server.json("POST", &policies, 200, branding_reply(json!([])));

    // Pre-existing seat answer from an earlier sign-in is forgotten on ecs_loaded.
    {
        let mut s = seat_of(&SEAT);
        s.on = true;
        s.asked = true;
    }

    // 1. Unloaded + cooldown active -> start_load(true) returns false, sends nothing.
    test_roots::set_ecs(Some(Some(ecs_doc(json!({}), json!({})))));
    note_tenant(false);
    ecs_loaded();
    assert!(!seat_of(&SEAT).on);
    assert!(!seat_of(&SEAT).asked);
    assert!(server.requests_to(&policies).is_empty());

    // 2. Unloaded + ready -> starts full load and marks TENANT_WITH_ECS = true.
    note_tenant(true);
    ecs_loaded();
    wait_for("ecs_loaded initial load", || {
        tenant_loaded() && !TENANT_LOADING.load(Ordering::SeqCst)
    })
    .await;
    assert!(TENANT_WITH_ECS.load(Ordering::SeqCst));
    assert_eq!(server.requests_to(&policies).len(), 1);

    // 3. Already loaded WITH ECS (fresh) -> read == false, zero new requests.
    ecs_loaded();
    tokio::task::yield_now().await;
    assert_eq!(server.requests_to(&policies).len(), 1);

    // 4. Loaded BEFORE ECS (stale: TENANT_WITH_ECS == false) -> re-reads full
    // list with ECS and updates TENANT_WITH_ECS to true.
    TENANT_WITH_ECS.store(false, Ordering::SeqCst);
    ecs_loaded();
    wait_for("ecs_loaded stale reload", || {
        TENANT_WITH_ECS.load(Ordering::SeqCst) && !TENANT_LOADING.load(Ordering::SeqCst)
    })
    .await;
    assert_eq!(server.requests_to(&policies).len(), 2);
}

/// A superseded background load that fails does not mark `FAILED` or clear
/// `APPLIED`, leaving the newer choice intact.
#[tokio::test]
async fn superseded_failed_load_leaves_current_choice_and_state_intact() {
    let (_held, _scratch) = own_folders().await;
    let missing = "00000000-0000-4000-8000-00000000cafe";

    // Queue the failing upload load, then immediately supersede it with Blur
    // before yielding so the spawned failure runs to completion and observes a
    // newer GENERATION and a different APPLIED value.
    apply(&settings_map(json!({"videoBackground": missing})));
    assert!(matches!(ost_vfx::current().background, Background::Loading));
    apply(&settings_map(json!({"videoBackground": "blur"})));
    assert!(matches!(
        ost_vfx::current().background,
        Background::Blur(Blur::Standard)
    ));

    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    let failed = FAILED.lock().unwrap().clone();
    let applied = APPLIED.lock().unwrap().clone();
    assert_eq!(failed, None);
    assert_eq!(applied, Some(Choice::Blur(Blur::Standard)));
    assert!(matches!(
        ost_vfx::current().background,
        Background::Blur(Blur::Standard)
    ));
}

/// The same background chosen again (another effect was changed, say) while
/// its first load still runs: when that one fails after the second has shown
/// it, the background stays the one in use.
#[tokio::test]
async fn an_older_load_of_the_same_background_failing_late_leaves_it_in_use() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    let entry = tenant_entry("0-twice", false);
    *TENANT.lock().unwrap() = Some(vec![entry.clone()]);
    // The first request is answered (404) once the test says so, the second
    // at once with the picture.
    let (fail, failing) = std::sync::mpsc::channel::<()>();
    let failing = Mutex::new(Some(failing));
    let answered = Arc::new(AtomicBool::new(false));
    let told = answered.clone();
    server.on("GET", &entry.src, move |_| {
        let Some(gate) = failing.lock().unwrap().take() else {
            let bmp = media_tests::draw_bmp(360, 360, |_, _| [20, 20, 240]);
            return Reply::bytes(200, "image/bmp", bmp);
        };
        let _ = gate.recv_timeout(LIMIT);
        told.store(true, Ordering::SeqCst);
        Reply::text(404, "gone")
    });

    let map = settings_map(json!({"videoBackground": entry.id}));
    apply(&map);
    wait_for("the first load's request", || {
        server.requests_to(&entry.src).len() == 1
    })
    .await;
    apply(&map);
    wait_for("the second load shown", || {
        background_state(&entry.id) == "ready"
    })
    .await;

    fail.send(()).unwrap();
    wait_for("the first load's answer", || {
        answered.load(Ordering::SeqCst)
    })
    .await;
    // Time for its failure to be taken in: nothing changes.
    for _ in 0..100 {
        assert_eq!(background_state(&entry.id), "ready");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let applied = APPLIED.lock().unwrap().clone();
    assert_eq!(applied, Some(Choice::Catalog(entry.id.clone())));
    assert_eq!(server.requests_to(&entry.src).len(), 2);
}

/// Calling `apply` outside a Tokio runtime uses `backend::runtime()` and still
/// covers the camera while a missing upload fails cleanly.
#[test]
fn apply_from_sync_thread_uses_app_runtime_and_marks_missing_upload_failed() {
    let _held = test_roots::held();
    let missing = "00000000-0000-4000-8000-00000000dead";
    apply(&settings_map(json!({"videoBackground": missing})));
    assert!(matches!(ost_vfx::current().background, Background::Loading));
    let deadline = std::time::Instant::now() + LIMIT;
    while background_state(missing) != "failed" {
        assert!(
            std::time::Instant::now() < deadline,
            "missing upload failed"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(matches!(ost_vfx::current().background, Background::Loading));
}

/// A required organization background that cannot load keeps Standard blur on
/// the camera, retries at 60 s and 120 s on the paused clock, skips a pending
/// retry when the effects changed meanwhile, and caps retries at three.
#[tokio::test(start_paused = true)]
async fn required_background_retries_with_backoff_stops_on_change_and_caps_at_three() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    // Unsigned-in config makes `download_tenant` fail immediately without
    // opening a socket (whose reqwest timeout would interact with the paused
    // clock) and proves nothing is sent to any service.
    server.sign_in_with(teams_cli::config::Config::default());
    test_roots::set_ecs(Some(Some(ecs_doc(json!({}), json!({})))));

    let req = tenant_entry("0-req-retry", true);
    *TENANT.lock().unwrap() = Some(vec![req.clone()]);

    let map = settings_map(json!({"videoBackground": "none"}));
    test_roots::set_settings(Some(map.clone()));

    let settle = || async {
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
    };

    // Initial failure -> Blur(Standard) covers camera; schedules retry #1 (60 s).
    apply(&map);
    let gen1 = GENERATION.load(Ordering::SeqCst);
    assert!(matches!(
        ost_vfx::current().background,
        Background::Blur(Blur::Standard)
    ));
    settle().await;
    assert_eq!(background_state(&req.id), "failed");
    let applied = APPLIED.lock().unwrap().clone();
    assert_eq!(applied, None);

    // 59 s is too early; at 60 s retry #1 fires -> gen2, schedules retry #2 (120 s).
    tokio::time::advance(Duration::from_secs(59)).await;
    settle().await;
    assert_eq!(GENERATION.load(Ordering::SeqCst), gen1);
    tokio::time::advance(Duration::from_secs(2)).await;
    settle().await;
    let gen2 = GENERATION.load(Ordering::SeqCst);
    assert_eq!(gen2, gen1 + 1);
    assert_eq!(background_state(&req.id), "failed");

    // 119 s is too early; at 120 s retry #2 fires -> gen3, schedules retry #3 (180 s).
    tokio::time::advance(Duration::from_secs(119)).await;
    settle().await;
    assert_eq!(GENERATION.load(Ordering::SeqCst), gen2);
    tokio::time::advance(Duration::from_secs(2)).await;
    settle().await;
    let gen3 = GENERATION.load(Ordering::SeqCst);
    assert_eq!(gen3, gen2 + 1);
    assert_eq!(background_state(&req.id), "failed");

    // Effects change before retry #3 wakes up -> retry #3 sees a newer
    // generation and does not call apply.
    let gen_changed = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    tokio::time::advance(Duration::from_secs(200)).await;
    settle().await;
    assert_eq!(GENERATION.load(Ordering::SeqCst), gen_changed);

    // A 4th failure in a row schedules no further retry even after 600 s.
    apply(&map);
    let gen4 = GENERATION.load(Ordering::SeqCst);
    assert_eq!(gen4, gen_changed + 1);
    settle().await;
    assert_eq!(background_state(&req.id), "failed");
    tokio::time::advance(Duration::from_secs(600)).await;
    settle().await;
    assert_eq!(GENERATION.load(Ordering::SeqCst), gen4);
    assert!(matches!(
        ost_vfx::current().background,
        Background::Blur(Blur::Standard)
    ));
    assert!(server.requests().is_empty());
}

/// Tasks started so far run as far as they can (the clock is paused).
async fn settle() {
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
}

/// `secs` later, how often the effects were applied meanwhile.
async fn applied_within(secs: u64) -> u64 {
    let before = GENERATION.load(Ordering::SeqCst);
    tokio::time::advance(Duration::from_secs(secs)).await;
    settle().await;
    GENERATION.load(Ordering::SeqCst) - before
}

/// The three tries of a required background that can't load are for one row
/// of failures: they start again once a background is shown, for another
/// image, and for whoever signs in next (TASK-1308).
#[tokio::test(start_paused = true)]
async fn a_required_backgrounds_tries_start_again() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in_with(teams_cli::config::Config::default());
    test_roots::set_ecs(Some(Some(ecs_doc(json!({}), json!({})))));
    let map = settings_map(json!({"videoBackground": "none"}));
    test_roots::set_settings(Some(map.clone()));
    let requires = |object: &str| {
        *TENANT.lock().unwrap() = Some(vec![tenant_entry(object, true)]);
    };
    let used_up = async || {
        for _ in 0..4 {
            apply(&map);
            settle().await;
        }
        assert_eq!(applied_within(600).await, 0, "used up");
    };

    requires("0-req-a");
    used_up().await;
    // One was shown.
    assert!(set_background(
        Background::None,
        GENERATION.load(Ordering::SeqCst)
    ));
    apply(&map);
    settle().await;
    assert_eq!(applied_within(61).await, 1, "after one that worked");

    used_up().await;
    requires("0-req-b");
    apply(&map);
    settle().await;
    assert_eq!(applied_within(61).await, 1, "another image");

    used_up().await;
    forget_tenant();
    requires("0-req-b");
    apply(&map);
    settle().await;
    assert_eq!(applied_within(61).await, 1, "after signing out");
    assert!(server.requests().is_empty());
}

/// Loads that a newer choice has replaced fail too: they take none of the
/// tries, and the newest one's first try is a minute later (TASK-1308).
#[tokio::test(start_paused = true)]
async fn a_replaced_loads_failure_takes_no_try() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in_with(teams_cli::config::Config::default());
    test_roots::set_ecs(Some(Some(ecs_doc(json!({}), json!({})))));
    *TENANT.lock().unwrap() = Some(vec![tenant_entry("0-req-c", true)]);
    let map = settings_map(json!({"videoBackground": "none"}));
    test_roots::set_settings(Some(map.clone()));
    // (Applied three times before the first load gets to run.)
    for _ in 0..3 {
        apply(&map);
    }
    settle().await;
    assert_eq!(background_state("tenant:0-req-c"), "failed");
    assert_eq!(applied_within(59).await, 0);
    assert_eq!(applied_within(2).await, 1);
}

/// A choice and a loaded picture take turns: neither gets in between the
/// other's look at which choice is the newest and what it then sets, so a
/// picture that is ready as another is chosen stays out (TASK-1308).
#[test]
fn a_loaded_picture_never_goes_over_a_newer_choice() {
    let _held = test_roots::held();
    let older = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let applying = APPLYING.lock().unwrap();
    let load = std::thread::spawn(move || set_background(Background::Loading, older));
    let choice = std::thread::spawn(|| apply(&settings_map(json!({"videoBackground": "none"}))));
    // (Without the turn each is done long before this.)
    std::thread::sleep(Duration::from_millis(300));
    let waited = (!load.is_finished(), !choice.is_finished());
    let newest = GENERATION.load(Ordering::SeqCst);
    // Another choice, made while both wait.
    GENERATION.fetch_add(1, Ordering::SeqCst);
    drop(applying);
    let shown = load.join().unwrap();
    choice.join().unwrap();
    assert_eq!(waited, (true, true), "the picture's turn, the choice's");
    assert_eq!(newest, older, "the choice hasn't begun");
    assert!(!shown, "an older picture");
    assert!(matches!(ost_vfx::current().background, Background::None));
}

/// An organization background's id loses its one `tenant:`; what is left
/// has to be an object's id, or nothing is fetched (TASK-1308).
#[tokio::test]
async fn an_id_with_a_second_prefix_is_no_organization_background() {
    let (_held, _scratch) = own_folders().await;
    let server = MockServer::start();
    server.sign_in();
    let twice = TenantEntry {
        id: format!("{TENANT_PREFIX}{TENANT_PREFIX}0-a"),
        ..tenant_entry("0-a", false)
    };
    let refused = download_tenant(&twice).await.unwrap_err();
    assert_eq!(refused.to_string(), "Not an organization background");
    assert!(server.requests().is_empty());
}
