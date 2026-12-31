// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Saving the calling settings against the engine's test server, which
//! keeps them as Teams' services do.

#![cfg_attr(ost_coverage, coverage(off))]

use super::*;
use teams_cli::test_support::{ME_OID, MockServer, Reply};

const MT: &str = "https://teams.microsoft.com/api/mt/amer/beta";

fn settings_url(name: &str) -> String {
    format!("{MT}/usersettings/8:orgid:{ME_OID}/{name}")
}

/// The service: `now` has the forwarding settings ("voice"), the voice
/// admin settings ("admin") and the booking page ("page").
struct Service {
    server: MockServer,
    client: TeamsClient,
    now: Arc<Mutex<Value>>,
    saves: Arc<Saves>,
}

fn service(now: &Value) -> Service {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    let now = Arc::new(Mutex::new(now.clone()));
    let writes = [
        ("POST", settings_url("callredirectionsettings"), "/voice"),
        (
            "POST",
            settings_url("ringtonesettings"),
            "/admin/ringtoneSettings",
        ),
        (
            "POST",
            settings_url("voicemailsettings"),
            "/admin/electedSettings",
        ),
        (
            "PUT",
            format!("{MT}/usersettings/personalAttendantSettings"),
            "/admin/personalAttendantSettings",
        ),
    ];
    for (method, url, at) in writes {
        let now = now.clone();
        server.on(method, &url, move |req| {
            *now.lock().unwrap().pointer_mut(at).unwrap() = req.json();
            Reply::json(200, json!({}))
        });
    }
    let page = now.clone();
    server.on("PUT", &format!("{MT}/personalbookings"), move |req| {
        let (new, mut now) = (req.json(), page.lock().unwrap());
        now["page"]["defaultDuration"] = new["defaultDuration"].clone();
        let policy = &mut now["page"]["bookingsSchedulingPolicy"];
        for k in policy.as_object().unwrap().clone().keys() {
            policy[k] = new[k].clone();
        }
        Reply::json(200, json!({}))
    });
    let service = Service {
        server,
        client,
        now,
        saves: Default::default(),
    };
    service.reads();
    service
}

impl Service {
    /// The reads answer with `now`.
    fn reads(&self) {
        self.reads_of(self.now.clone());
    }

    /// The reads answer with `now`, whatever is saved.
    fn reads_of(&self, now: Arc<Mutex<Value>>) {
        self.answer_reads(move || {
            let now = now.lock().unwrap();
            [
                Reply::json(200, json!({ "callRedirectionSettings": now["voice"] })),
                Reply::json(
                    200,
                    json!({ "voiceAdminSettings": { "value": now["admin"] } }),
                ),
                Reply::json(200, now["page"].clone()),
            ]
        });
    }

    /// The reads of the forwarding settings, the voice admin settings and
    /// the booking page answer as `replies` says.
    fn answer_reads(&self, replies: impl Fn() -> [Reply; 3] + Send + Sync + 'static) {
        let replies = Arc::new(replies);
        let reads = [
            ("GET", settings_url("voicesettings")),
            ("POST", format!("{MT}/users/useraggregatesettings")),
            ("GET", format!("{MT}/personalbookings")),
        ];
        for (i, (method, url)) in reads.into_iter().enumerate() {
            let replies = replies.clone();
            self.server.on(method, &url, move |_| replies()[i].clone());
        }
    }

    /// A change as clicked with `shown` in Settings.
    fn change(&self, shown: &Value, name: &str, value: &Value) -> Change {
        Change::new(&self.saves, "mt", name, value, &shown.to_string()).unwrap()
    }

    fn now(&self) -> Value {
        self.now.lock().unwrap().clone()
    }

    /// The names of the settings written, in order.
    fn written(&self) -> Vec<String> {
        (self.server.requests_to(MT).iter())
            .filter(|r| r.method != "GET" && !r.path().ends_with("/useraggregatesettings"))
            .map(|r| r.path().rsplit('/').next().unwrap().to_string())
            .collect()
    }
}

/// The settings as Settings read them once: every one differs from
/// [`elsewhere`].
fn before() -> Value {
    json!({
        "voice": {
            "callForwardingSettings": { "isEnabled": false, "forwardingType": "Simultaneous", "target": null, "delaySeconds": 0 },
            "unansweredCallSettings": { "isEnabled": true, "targetType": "Voicemail", "target": null, "delaySeconds": 20, "safeForward": false },
            "callGroupDetails": { "callOrder": "simultaneous", "delaySeconds": 0, "targets": ["8:orgid:a"] },
            "favoriteTargets": { "targets": [] },
        },
        "admin": {
            "ringtoneSettings": { "assignments": { "ringToneAssignments": [tone("Regular", "Bubbles")] } },
            "electedSettings": voicemail("en-US", "RegularVoicemail"),
            "personalAttendantSettings": attendant("en-US", &json!({})),
        },
        "page": page("PT1H", json!([])),
    })
}

/// The same after another device changed something in each.
fn elsewhere() -> Value {
    let mut now = before();
    now["voice"]["callForwardingSettings"] = json!({ "isEnabled": true, "forwardingType": "Simultaneous", "targetType": "SingleTarget", "target": "8:orgid:b", "delaySeconds": 10 });
    now["voice"]["callGroupDetails"]["targets"] = json!(["8:orgid:a", "8:orgid:phone"]);
    now["voice"]["favoriteTargets"]["targets"] = json!(["8:orgid:b"]);
    now["admin"] = json!({
        "ringtoneSettings": { "assignments": { "ringToneAssignments": [tone("Regular", "Bubbles"), tone("Delegate", "Chime")] } },
        "electedSettings": voicemail("de-DE", "PromptOnly"),
        "personalAttendantSettings": attendant("fr-FR", &json!({ "customInstructions": "Be brief" })),
    });
    now["page"] = page(
        "PT24H",
        json!([{ "bookableHours": [hours("Monday", 600), hours("Friday", 480)] }]),
    );
    now
}

fn tone(kind: &str, name: &str) -> Value {
    json!({ "type": kind, "value": name, "associatedEntityId": "" })
}

fn voicemail(language: &str, rule: &str) -> Value {
    json!({
        "vmEnabled": true, "vmUseOof": false, "vmUseAutoRepliesForOof": false, "vmUseCalForOof": false,
        "vmCallAnswerRule": rule, "vmAudioLang": language, "vmTransferTarget": null,
        "vmDefaultGreetingPromptOverwrite": null, "vmDefaultOofGreetingPromptOverwrite": null,
    })
}

fn attendant(language: &str, custom: &Value) -> Value {
    json!({
        "id": "personalAttendantSettingsId", "isEnabled": true, "defaultLanguage": language,
        "enableScreeningNotification": false, "calleeName": with_custom(&Value::Null, custom),
        "bookingServiceId": "service", "bookingCode": "code",
    })
}

fn page(lead: &str, windows: Value) -> Value {
    json!({
        "title": "Personal Attendant Followup", "webUrl": "https://example.test/book", "isPrivate": true,
        "defaultDuration": "PT30M", "serviceId": "service", "bookingUrlCodes": { "code": {} },
        "bookingsSchedulingPolicy": {
            "minimumLeadTime": lead, "maximumAdvance": "P60D",
            "hasCustomServiceWindows": windows != json!([]), "bookingServiceWindows": windows,
        },
    })
}

fn hours(day: &str, start: u32) -> Value {
    json!({ "day": day, "timeSlots": [{ "start": start, "end": 1020 }] })
}

/// settings_json with the service's settings read.
fn shown(now: &Value) -> Value {
    json!({
        "props": {},
        "mt": {
            "voice": {
                "callRedirectionSettings": now["voice"],
                "ringtoneSettings": now["admin"]["ringtoneSettings"],
            },
            "vm": now["admin"]["electedSettings"],
            "attendant": now["admin"]["personalAttendantSettings"],
            "bookings": cd::bookings_details(&now["page"]),
            "callingPolicy": { "allowVoicemail": "UserOverride" },
        },
        "loaded": true,
    })
}

/// A change of each, with where it lands and as what.
fn changes() -> Vec<(&'static str, Value, &'static str, Value)> {
    let greeting = with_custom(
        &Value::Null,
        &json!({ "customInstructions": "Be brief", "customGreeting": "Hello" }),
    );
    let week = json!([hours("Monday", 540), hours("Friday", 900)]);
    vec![
        (
            "forwarding",
            json!({ "op": "unansweredDelay", "seconds": 30 }),
            "/voice/unansweredCallSettings/delaySeconds",
            json!(30),
        ),
        (
            "callGroup",
            json!({ "op": "add", "member": "8:orgid:here" }),
            "/voice/callGroupDetails/targets",
            json!(["8:orgid:a", "8:orgid:phone", "8:orgid:here"]),
        ),
        (
            "ringtone",
            json!("Beep"),
            "/admin/ringtoneSettings/assignments/ringToneAssignments/0/value",
            json!("Beep"),
        ),
        (
            "voicemail",
            json!({ "vmUseOof": true }),
            "/admin/electedSettings/vmUseOof",
            json!(true),
        ),
        (
            "attendant",
            json!({ "enableScreeningNotification": true }),
            "/admin/personalAttendantSettings/enableScreeningNotification",
            json!(true),
        ),
        (
            "attendant",
            json!({ "custom": { "customGreeting": "Hello" } }),
            "/admin/personalAttendantSettings/calleeName",
            json!(greeting),
        ),
        (
            "bookings",
            json!({ "defaultDuration": "PT45M" }),
            "/page/defaultDuration",
            json!("PT45M"),
        ),
        (
            "bookings",
            json!({ "hasCustomServiceWindows": true, "hours": week, "day": "Friday" }),
            "/page/bookingsSchedulingPolicy/bookingServiceWindows/0/bookableHours/1",
            hours("Friday", 900),
        ),
    ]
}

/// Every change lands in what the service has, not in what Settings read
/// before another device changed the rest, and Settings gets it all.
#[tokio::test]
async fn a_change_keeps_what_another_device_changed() {
    for (name, value, at, new) in changes() {
        let s = service(&elsewhere());
        let change = s.change(&shown(&before()), name, &value);
        let whole = change.whole;
        let saved = change.save(&s.client).await.unwrap();
        let mut want = elsewhere();
        *want.pointer_mut(at).unwrap() = new;
        assert_eq!(s.now(), want, "{name} {value}");
        assert_eq!(Some(&saved), whole.shown(&shown(&want)), "{name} {value}");
        assert_eq!(s.written().len(), 1, "{name} {value}");
    }
}

/// Made before Settings has loaded, a change keeps the saved ones too.
#[tokio::test]
async fn a_change_before_the_load_writes_no_defaults() {
    for (name, value, at, new) in changes() {
        let s = service(&elsewhere());
        s.change(&Value::Null, name, &value)
            .save(&s.client)
            .await
            .unwrap();
        let mut want = elsewhere();
        *want.pointer_mut(at).unwrap() = new;
        assert_eq!(s.now(), want, "{name} {value}");
    }
}

/// A read that fails, or answers without the settings, writes nothing; the
/// change isn't saved, and the next one goes.
#[tokio::test]
async fn without_a_read_nothing_is_written() {
    let none = |v: Value| {
        json!({
            "callRedirectionSettings": v,
            "voiceAdminSettings": { "value": {
                "ringtoneSettings": v, "electedSettings": v, "personalAttendantSettings": v,
            } },
        })
    };
    let answers = [
        Reply::status(500),
        Reply::text(200, "<html>Sign in</html>"),
        Reply::json(200, json!([])),
        Reply::json(200, json!({})),
        Reply::json(200, json!({ "voiceAdminSettings": { "value": null } })),
        Reply::json(200, none(json!({}))),
        Reply::json(200, none(Value::Null)),
    ];
    let s = service(&elsewhere());
    for answer in answers {
        let said = format!(
            "{} {}",
            answer.status,
            String::from_utf8_lossy(&answer.body)
        );
        s.answer_reads(move || [answer.clone(), answer.clone(), answer.clone()]);
        for (name, value, ..) in changes() {
            for shown in [shown(&before()), Value::Null] {
                // (Nothing loaded: the booking page isn't there to change.)
                let saved = s.change(&shown, name, &value).save(&s.client).await;
                assert!(saved.is_err(), "{name} {said}: {saved:?}");
            }
        }
        assert_eq!(s.written(), [""; 0], "{said}");
    }
    let first = s.change(&shown(&before()), "voicemail", &json!({ "vmUseOof": true }));
    let next = s.change(
        &shown(&before()),
        "voicemail",
        &json!({ "vmEnabled": false }),
    );
    assert!(first.save(&s.client).await.is_err());
    s.reads();
    next.save(&s.client).await.unwrap();
    let now = s.now()["admin"]["electedSettings"].clone();
    assert_eq!(
        (&now["vmUseOof"], &now["vmEnabled"]),
        (&json!(false), &json!(false))
    );
}

/// The service with none saved yet, and what Settings shows of it.
fn none_saved() -> (Value, Value) {
    let mut none = before();
    none["voice"] = Value::Null;
    none["admin"] = json!({ "ringtoneSettings": null, "electedSettings": null, "personalAttendantSettings": null });
    let mut shown = shown(&none);
    // (As the load has it: api::preferences::voicemail_settings_of.)
    shown["mt"]["vm"] = json!({});
    (none, shown)
}

/// None saved yet, as Settings read it too: the change goes with Teams'
/// defaults.
#[tokio::test]
async fn the_first_change_ever_is_saved() {
    let (none, shown) = none_saved();
    let s = service(&none);
    for name in ["forwarding", "ringtone", "voicemail", "attendant"] {
        let (_, value, ..) = (changes().into_iter()).find(|(n, ..)| *n == name).unwrap();
        s.change(&shown, name, &value)
            .save(&s.client)
            .await
            .unwrap();
    }
    let now = s.now();
    assert_eq!(now["voice"]["unansweredCallSettings"]["delaySeconds"], 30);
    assert_eq!(now["voice"]["callGroupDetails"]["targets"], json!([]));
    let tones = &now["admin"]["ringtoneSettings"]["assignments"]["ringToneAssignments"];
    assert_eq!(*tones, json!([tone("Regular", "Beep")]));
    assert_eq!(now["admin"]["electedSettings"]["vmUseOof"], true);
    let attendant = &now["admin"]["personalAttendantSettings"];
    assert_eq!(attendant["enableScreeningNotification"], true);
}

/// Changes of one of them go in the order they were clicked, each from what
/// the one before left, whichever is run first; another's don't wait.
#[tokio::test]
async fn changes_go_one_after_the_other() {
    let s = service(&before());
    let shown = shown(&before());
    let first = s.change(
        &shown,
        "callGroup",
        &json!({ "op": "add", "member": "8:orgid:b" }),
    );
    let second = s.change(
        &shown,
        "forwarding",
        &json!({ "op": "unansweredDelay", "seconds": 40 }),
    );
    let third = s.change(
        &shown,
        "callGroup",
        &json!({ "op": "remove", "member": "8:orgid:a" }),
    );
    let other = s.change(&shown, "voicemail", &json!({ "vmUseOof": true }));
    other.save(&s.client).await.unwrap();
    let (c, b, a) = tokio::join!(
        third.save(&s.client),
        second.save(&s.client),
        first.save(&s.client),
    );
    let (a, b, c) = (a.unwrap(), b.unwrap(), c.unwrap());
    assert_eq!(
        a["callGroupDetails"]["targets"],
        json!(["8:orgid:a", "8:orgid:b"])
    );
    assert_eq!(a["unansweredCallSettings"]["delaySeconds"], 20);
    assert_eq!(
        b["callGroupDetails"]["targets"],
        a["callGroupDetails"]["targets"]
    );
    assert_eq!(b["unansweredCallSettings"]["delaySeconds"], 40);
    assert_eq!(c["callGroupDetails"]["targets"], json!(["8:orgid:b"]));
    assert_eq!(s.now()["voice"], c);
}

/// A read that doesn't have what was saved here a moment ago yet is made
/// again; one that still doesn't isn't believed.
#[tokio::test]
async fn a_read_behind_our_own_save_undoes_nothing() {
    for behind in [1, 5] {
        let s = service(&before());
        let first = s.change(
            &shown(&before()),
            "forwarding",
            &json!({ "op": "forwardAll" }),
        );
        first.save(&s.client).await.unwrap();
        let (now, reads) = (s.now.clone(), Mutex::new(0));
        s.server
            .on("GET", &settings_url("voicesettings"), move |_| {
                let mut reads = reads.lock().unwrap();
                *reads += 1;
                let old = before()["voice"].clone();
                let voice = if *reads > behind {
                    now.lock().unwrap()["voice"].clone()
                } else {
                    old
                };
                Reply::json(200, json!({ "callRedirectionSettings": voice }))
            });
        let asked = s.server.requests_to(&settings_url("voicesettings")).len();
        let add = json!({ "op": "add", "member": "8:orgid:here" });
        let second = s.change(&shown(&before()), "callGroup", &add);
        second.save(&s.client).await.unwrap();
        let voice = s.now()["voice"].clone();
        assert_eq!(
            voice["callForwardingSettings"]["forwardingType"], "Immediate",
            "{behind}"
        );
        assert_eq!(
            voice["callGroupDetails"]["targets"],
            json!(["8:orgid:a", "8:orgid:here"])
        );
        let asked = s.server.requests_to(&settings_url("voicesettings")).len() - asked;
        assert_eq!(asked, if behind == 1 { 2 } else { 3 });
    }
}

/// The first ever saved a moment ago, and the reads still say none is: the
/// next change goes on from the saved one.
#[tokio::test]
async fn the_change_after_the_first_ever_is_saved_too() {
    let (none, at_first) = none_saved();
    let s = service(&none);
    let add = |member: &str| json!({ "op": "add", "member": member });
    let changes = [
        (
            "voicemail",
            json!({ "vmUseOof": true }),
            json!({ "vmEnabled": false }),
        ),
        ("callGroup", add("8:orgid:a"), add("8:orgid:b")),
    ];
    for (name, first, _) in &changes {
        let first = s.change(&at_first, name, first);
        first.save(&s.client).await.unwrap();
    }
    s.reads_of(Arc::new(Mutex::new(none)));
    let shown = shown(&s.now());
    for (name, _, second) in &changes {
        let second = s.change(&shown, name, second).save(&s.client).await;
        assert!(second.is_ok(), "{name}: {second:?}");
    }
    let now = s.now();
    let voicemail = &now["admin"]["electedSettings"];
    assert_eq!(
        (&voicemail["vmUseOof"], &voicemail["vmEnabled"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(
        now["voice"]["callGroupDetails"]["targets"],
        json!(["8:orgid:a", "8:orgid:b"])
    );
}

/// Three changes right after each other, and the third one's read has only
/// the first: as the service has it, not as the change made it, with or
/// without the empty values. All three are saved.
#[tokio::test]
async fn a_read_with_only_the_first_of_two_saves_undoes_nothing() {
    let (none, at_first) = none_saved();
    let add = json!({ "op": "add", "member": "8:orgid:a" });
    let cases = [
        (
            [
                ("voicemail", json!({ "vmUseOof": true })),
                ("voicemail", json!({ "vmAudioLang": "de-DE" })),
                ("voicemail", json!({ "vmEnabled": false })),
            ],
            [
                ("/admin/electedSettings/vmUseOof", json!(true)),
                ("/admin/electedSettings/vmAudioLang", json!("de-DE")),
                ("/admin/electedSettings/vmEnabled", json!(false)),
            ],
        ),
        (
            [
                (
                    "forwarding",
                    json!({ "op": "unansweredDelay", "seconds": 30 }),
                ),
                ("callGroup", add),
                ("callGroup", json!({ "op": "order", "order": "inOrder" })),
            ],
            [
                ("/voice/unansweredCallSettings/delaySeconds", json!(30)),
                ("/voice/callGroupDetails/targets", json!(["8:orgid:a"])),
                ("/voice/callGroupDetails/callOrder", json!("inOrder")),
            ],
        ),
        (
            [
                ("attendant", json!({ "enableScreeningNotification": true })),
                ("attendant", json!({ "defaultLanguage": "fr-FR" })),
                ("attendant", json!({ "isEnabled": false })),
            ],
            [
                (
                    "/admin/personalAttendantSettings/enableScreeningNotification",
                    json!(true),
                ),
                (
                    "/admin/personalAttendantSettings/defaultLanguage",
                    json!("fr-FR"),
                ),
                ("/admin/personalAttendantSettings/isEnabled", json!(false)),
            ],
        ),
    ];
    for ((changes, want), bare) in cases.iter().flat_map(|c| [(c, false), (c, true)]) {
        let s = service(&none);
        s.reads_of(Arc::new(Mutex::new(none.clone())));
        let mut saved: Vec<Value> = Vec::new();
        for (name, value) in changes {
            if saved.len() == 2 {
                let mut first = saved[0].clone();
                if bare {
                    without_empty(&mut first);
                }
                s.reads_of(Arc::new(Mutex::new(first)));
            }
            let change = s.change(&at_first, name, value);
            change.save(&s.client).await.unwrap();
            saved.push(s.now());
        }
        for (at, value) in want {
            assert_eq!(s.now().pointer(at), Some(value), "{at}, bare: {bare}");
        }
    }
}

/// What another device changed right after a save here is a change, not a
/// read behind.
#[tokio::test]
async fn a_change_elsewhere_after_ours_stays() {
    let s = service(&before());
    let first = s.change(&shown(&before()), "voicemail", &json!({ "vmUseOof": true }));
    first.save(&s.client).await.unwrap();
    s.now.lock().unwrap()["admin"]["electedSettings"]["vmAudioLang"] = json!("de-DE");
    let second = s.change(
        &shown(&before()),
        "voicemail",
        &json!({ "vmEnabled": false }),
    );
    second.save(&s.client).await.unwrap();
    let mut want = voicemail("de-DE", "RegularVoicemail");
    want["vmUseOof"] = json!(true);
    want["vmEnabled"] = json!(false);
    assert_eq!(s.now()["admin"]["electedSettings"], want);
}

/// Signed out since the click, before its turn or while the settings are
/// read: nothing is written, with whoever's token. The silent renewal of
/// the same account's sign-in ends nothing.
#[tokio::test]
async fn a_change_ends_with_its_sign_in() {
    let s = service(&elsewhere());
    for (name, value, ..) in changes() {
        let change = s.change(&shown(&elsewhere()), name, &value);
        s.server.sign_out();
        let asked = s.server.requests().len();
        assert!(change.save(&s.client).await.is_err(), "{name}");
        assert_eq!(s.server.requests().len(), asked, "{name}");

        let now = s.now.clone();
        s.answer_reads(move || {
            std::thread::sleep(Duration::from_millis(200));
            let now = now.lock().unwrap();
            [
                Reply::json(200, json!({ "callRedirectionSettings": now["voice"] })),
                Reply::json(
                    200,
                    json!({ "voiceAdminSettings": { "value": now["admin"] } }),
                ),
                Reply::json(200, now["page"].clone()),
            ]
        });
        let change = s.change(&shown(&elsewhere()), name, &value);
        let asked = s.server.requests_to(MT).len();
        let (saved, ()) = tokio::join!(change.save(&s.client), async {
            for _ in 0..5000 {
                if s.server.requests_to(MT).len() > asked {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            s.server.sign_out();
        });
        assert!(saved.is_err(), "{name}");
        assert_eq!(s.server.requests_to(MT).len(), asked + 1, "{name}");
        s.reads();
    }
    assert_eq!(s.written(), [""; 0]);
    let change = s.change(
        &shown(&elsewhere()),
        "voicemail",
        &json!({ "vmUseOof": true }),
    );
    s.server.renew_sign_in();
    change.save(&s.client).await.unwrap();
    assert_eq!(s.now()["admin"]["electedSettings"]["vmUseOof"], true);
}

/// The attendant's first turn-on makes the follow-ups' booking page and
/// saves its ids; the page opened meanwhile, with no ids shown yet, is read
/// once it's there. A page that can't be made leaves the attendant on.
#[tokio::test]
async fn the_first_turn_on_makes_the_booking_page() {
    for made in [true, false] {
        let mut now = before();
        now["admin"]["personalAttendantSettings"] =
            json!({ "isEnabled": false, "defaultLanguage": "fr-FR" });
        let s = service(&now);
        let mut shown = shown(&now);
        shown["mt"]["attendantPolicy"] = json!({ "calendarBookings": "EnabledUserOverride" });
        let details =
            json!({ "bookingUrlDetails": { "serviceId": "service", "bookingCode": "code" } });
        let status = if made { 200 } else { 500 };
        (s.server).json("POST", &format!("{MT}/personalbookings"), status, details);
        let on = s.change(&shown, "attendant", &json!({ "isEnabled": true }));
        let load = s.change(&shown, "bookings", &json!({ "op": "load" }));
        let (page, on) = tokio::join!(load.save(&s.client), on.save(&s.client));
        let on = on.unwrap();
        assert_eq!(
            (&on["isEnabled"], &on["defaultLanguage"]),
            (&json!(true), &json!("fr-FR"))
        );
        assert_eq!(on["enableBookingCalendar"], true);
        assert_eq!(on["bookingServiceId"] == "service", made);
        let saved = &s.now()["admin"]["personalAttendantSettings"];
        assert_eq!(saved["bookingCode"], on["bookingCode"]);
        assert_eq!(page.is_ok_and(|p| p["defaultDuration"] == "PT30M"), made);
    }
}

/// Someone another device added already is there; a full group takes nobody.
#[tokio::test]
async fn the_call_group_takes_nobody_twice() {
    let s = service(&elsewhere());
    let add = |who: &str| json!({ "op": "add", "member": who });
    let there = s.change(&shown(&before()), "callGroup", &add("8:orgid:phone"));
    assert_eq!(there.save(&s.client).await.unwrap(), elsewhere()["voice"]);
    let full: Vec<_> = (0..25).map(|i| format!("8:orgid:{i}")).collect();
    s.now.lock().unwrap()["voice"]["callGroupDetails"]["targets"] = json!(full);
    let one_more = s.change(&shown(&before()), "callGroup", &add("8:orgid:here"));
    assert!(one_more.save(&s.client).await.is_err());
    assert_eq!(s.written(), [""; 0]);
}

/// The group picked was emptied on another device since: nothing is saved,
/// and Settings shows what the service has. (Teams' rule for an empty group
/// would send every call to voicemail.)
#[tokio::test]
async fn calls_are_not_sent_to_a_group_emptied_elsewhere() {
    for op in ["forwardAll", "alsoRing", "unanswered"] {
        let mut now = elsewhere();
        now["voice"]["callGroupDetails"]["targets"] = json!([]);
        let s = service(&now);
        let pick = json!({ "op": op, "targetType": "Group" });
        let picked = s.change(&shown(&before()), "forwarding", &pick);
        assert_eq!(picked.save(&s.client).await.unwrap(), now["voice"], "{op}");
        assert_eq!(s.written(), [""; 0], "{op}");
    }
}

/// Only the settings the service keeps as a whole are saved here.
#[test]
fn which_settings_are_saved_as_a_whole() {
    let new = |kind, name| Change::new(&Default::default(), kind, name, &json!(true), "").is_some();
    for name in [
        "forwarding",
        "callGroup",
        "ringtone",
        "voicemail",
        "attendant",
        "bookings",
    ] {
        assert!(new("mt", name), "{name}");
        assert!(!new("prop", name), "{name}");
    }
    assert!(!new("mt", "delegate"));
    assert!(!new("mt", "allowAutoDndSettings"));
}

/// The greeting and the instructions, as Teams keeps them: an emptied one is
/// left out, and with none left the field is "".
#[test]
fn a_greeting_keeps_the_instructions() {
    let read = |saved: &str| -> Value {
        serde_json::from_slice(&STANDARD.decode(saved).unwrap()).unwrap()
    };
    let one = with_custom(&Value::Null, &json!({ "customGreeting": "Grüezi" }));
    assert_eq!(read(&one), json!({ "customGreeting": "Grüezi" }));
    let more = json!({ "customInstructions": "Be brief", "useCustomInstructions": true });
    let two = with_custom(&json!(one), &more);
    assert_eq!(
        read(&two),
        json!({ "customGreeting": "Grüezi", "customInstructions": "Be brief", "useCustomInstructions": true })
    );
    let less = with_custom(&json!(one), &json!({ "customGreeting": "" }));
    assert_eq!(less, "");
    assert_eq!(
        with_custom(&json!("not Base64"), &json!({ "customGreeting": null })),
        ""
    );
}

/// One day's hours changed; the week as shown where the page has none, and
/// the page's own when custom hours are only turned on.
#[test]
fn one_days_hours() {
    let week = json!([hours("Monday", 540), hours("Tuesday", 540)]);
    let saved = json!([{ "bookableHours": [hours("Monday", 600)], "startDate": "2026-12-01" }]);
    assert_eq!(
        with_hours(&json!([]), &week, &json!("Monday")),
        json!([{ "bookableHours": week }])
    );
    assert_eq!(with_hours(&saved, &week, &Value::Null), saved);
    let tuesday = with_hours(&saved, &week, &json!("Tuesday"));
    let both = json!([hours("Monday", 600), hours("Tuesday", 540)]);
    assert_eq!(
        tuesday,
        json!([{ "bookableHours": both, "startDate": "2026-12-01" }])
    );
}
