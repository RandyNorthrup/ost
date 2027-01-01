// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Files picked on an event's page (TASK-1456), against an Outlook that
//! keeps its event's attachments: they're on it only once it is saved, a
//! save that fails leaves it as it was, and what was there before stays.

use std::sync::{Arc, Mutex};

use super::net_tests::{TempFile, outlook, owa_request};
use super::*;
use crate::api::calendar::{MeetingForm, send_event_update_with};
use crate::api::client::TeamsClient;
use crate::test_support::{MockServer, Reply, signed_in_web_config};

const OWA: &str = "https://outlook.office.com/owa/service.svc";
const GRAPH: &str = "https://graph.microsoft.com/v1.0";

/// What Outlook does with a request about a file of this name.
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    /// Attaching is refused.
    Refused,
    /// It is attached, and the answer is lost.
    AnswerLost,
    /// It is attached, and the service never answers.
    Silent,
    /// It is attached, and the answer doesn't name it.
    NoId,
    /// It can't be taken off.
    Stays,
    /// It is taken off, and that answer is lost.
    OffAnswerLost,
}

/// The event at Outlook.
#[derive(Default)]
struct Event {
    /// Its attachments: (id, name).
    files: Vec<(String, String)>,
    made: usize,
    faults: Vec<(&'static str, Fault)>,
    /// Its updates fail.
    update_fails: bool,
    /// Its updates are taken, and their answer is lost.
    update_unanswered: bool,
    /// Its attachments can't be read.
    unreadable: bool,
    /// What reached it, in order, with the event's id.
    log: Vec<String>,
}

impl Event {
    fn has(&self, name: &str, fault: Fault) -> bool {
        self.faults.contains(&(name, fault))
    }
}

/// An Outlook with the event EV1, holding an "old.txt", and its files' log.
fn event() -> (MockServer, TeamsClient, Arc<Mutex<Event>>) {
    let server = outlook();
    let client = server.sign_in_with(signed_in_web_config());
    let event = Arc::new(Mutex::new(Event {
        files: vec![("old-1".into(), "old.txt".into())],
        ..Default::default()
    }));
    let graph = |kind: &str, master: &str| {
        json!({ "subject": "Plan", "isAllDay": false, "showAs": "busy", "type": kind, "seriesMasterId": master,
                "start": { "dateTime": "2027-01-12T18:00:00.0000000", "timeZone": "UTC" },
                "end": { "dateTime": "2027-01-12T18:30:00.0000000", "timeZone": "UTC" },
                "location": { "displayName": "" }, "attendees": [] })
    };
    for (id, e) in [
        ("EV1", graph("singleInstance", "")),
        ("OCC1", graph("occurrence", "MASTER1=")),
        ("MASTER1=", graph("seriesMaster", "")),
    ] {
        server.json("GET", &format!("{GRAPH}/me/events/{id}?"), 200, e);
    }
    let ok =
        || json!({ "Body": { "ResponseMessages": { "Items": [{ "ResponseCode": "NoError" }] } } });
    let no = |code: &str| json!({ "Body": { "ResponseMessages": { "Items": [{ "ResponseCode": code }] } } });

    let e = event.clone();
    server.on(
        "POST",
        &format!("{OWA}/CreateAttachmentFromLocalFile"),
        move |r| {
            let mut e = e.lock().unwrap();
            let b = owa_request(r);
            let name = b["Body"]["Attachments"][0]["Name"]
                .as_str()
                .unwrap()
                .to_string();
            let on = b["Body"]["ParentItemId"]["Id"].as_str().unwrap();
            e.log.push(format!("attach {name} to {on}"));
            if e.has(&name, Fault::Refused) {
                return Reply::json(200, no("ErrorAttachmentSizeLimitExceeded"));
            }
            e.made += 1;
            let id = format!("new-{}", e.made);
            e.files.push((id.clone(), name.clone()));
            if e.has(&name, Fault::Silent) {
                drop(e);
                std::thread::sleep(std::time::Duration::from_secs(8));
                return Reply::status(504);
            }
            if e.has(&name, Fault::AnswerLost) {
                return Reply::status(504);
            }
            let id = if e.has(&name, Fault::NoId) { "" } else { id.as_str() };
            Reply::json(
                200,
                json!({ "Body": { "ResponseMessages": { "Items": [{ "ResponseCode": "NoError",
                    "Attachments": [{ "AttachmentId": { "Id": id }, "Name": name, "Size": 3 }] }] } } }),
            )
        },
    );
    let e = event.clone();
    server.on(
        "POST",
        &format!("{OWA}?action=DeleteAttachment"),
        move |r| {
            let mut e = e.lock().unwrap();
            let b = owa_request(r);
            let id = b["Body"]["AttachmentIds"][0]["Id"]
                .as_str()
                .unwrap()
                .to_string();
            e.log.push(format!("take off {id}"));
            let Some(i) = e.files.iter().position(|f| f.0 == id) else {
                return Reply::json(200, no("ErrorItemNotFound"));
            };
            let name = e.files[i].1.clone();
            if e.has(&name, Fault::Stays) {
                return Reply::status(503);
            }
            e.files.remove(i);
            if e.has(&name, Fault::OffAnswerLost) {
                return Reply::status(504);
            }
            Reply::json(200, ok())
        },
    );
    let e = event.clone();
    server.on(
        "POST",
        &format!("{OWA}?action=GetCalendarEvent"),
        move |_| {
            let e = e.lock().unwrap();
            if e.unreadable {
                return Reply::status(503);
            }
            let files: Vec<Value> = e
                .files
                .iter()
                .map(|(id, name)| json!({ "AttachmentId": { "Id": id }, "Name": name, "Size": 3 }))
                .collect();
            Reply::json(
                200,
                json!({ "Body": { "Items": [{ "Attachments": files }] } }),
            )
        },
    );
    let e = event.clone();
    server.on(
        "POST",
        &format!("{OWA}?action=UpdateCalendarEvent"),
        move |r| {
            let mut e = e.lock().unwrap();
            let on = owa_request(r)["Body"]["EventId"]["Id"]
                .as_str()
                .unwrap()
                .to_string();
            let names: Vec<&str> = e.files.iter().map(|f| f.1.as_str()).collect();
            let line = format!("update {on} with {}", names.join(" "));
            e.log.push(line);
            if e.update_fails {
                return Reply::json(200, no("ErrorIrresolvableConflict"));
            }
            if e.update_unanswered {
                return Reply::status(504);
            }
            Reply::json(200, ok())
        },
    );
    (server, client, event)
}

fn form() -> MeetingForm {
    MeetingForm {
        subject: "Plan 2".into(),
        start: "2027-01-12T10:00:00-08:00".into(),
        end: "2027-01-12T10:30:00-08:00".into(),
        time_zone: "PacificSt".into(),
        ..Default::default()
    }
}

async fn picked(files: &[&TempFile]) -> Vec<PickedFile> {
    let mut out = Vec::new();
    for f in files {
        out.push(picked_file(&f.path).await.unwrap());
    }
    out
}

/// The names on the event.
fn on_it(event: &Mutex<Event>) -> Vec<String> {
    event
        .lock()
        .unwrap()
        .files
        .iter()
        .map(|f| f.1.clone())
        .collect()
}

fn log(event: &Mutex<Event>) -> Vec<String> {
    event.lock().unwrap().log.clone()
}

fn trouble(r: Result<()>) -> FileTrouble {
    r.unwrap_err().downcast::<FileTrouble>().unwrap()
}

fn left(t: &FileTrouble) -> Vec<(&str, &str)> {
    t.left
        .iter()
        .map(|f| (f["id"].as_str().unwrap(), f["name"].as_str().unwrap()))
        .collect()
}

#[tokio::test]
async fn picked_files_go_onto_the_event_right_before_its_update() {
    let (_server, client, event) = event();
    let (a, b) = (TempFile::new("a.txt", b"aaa"), TempFile::new("b.pdf", b"b"));
    let files = picked(&[&a, &b]).await;
    assert_eq!(files[1].name, "b.pdf");
    assert_eq!(
        (files[1].size, files[1].content_type.as_str()),
        (1, "application/pdf")
    );
    // Picked, and nothing is asked of Outlook.
    assert!(log(&event).is_empty());
    send_event_update_with(&client, "EV1", &form(), &files)
        .await
        .unwrap();
    let id = ews_id("EV1");
    assert_eq!(
        log(&event),
        [
            format!("attach a.txt to {id}"),
            format!("attach b.pdf to {id}"),
            format!("update {id} with old.txt a.txt b.pdf"),
        ]
    );
}

#[tokio::test]
async fn a_series_files_go_onto_the_event_its_update_goes_to() {
    let (_server, client, event) = event();
    let a = TempFile::new("a.txt", b"aaa");
    let files = picked(&[&a]).await;
    let mut f = form();
    f.scope = "series".into();
    send_event_update_with(&client, "OCC1", &f, &files)
        .await
        .unwrap();
    let id = ews_id("MASTER1=");
    assert_eq!(
        log(&event),
        [
            format!("attach a.txt to {id}"),
            format!("update {id} with old.txt a.txt"),
        ]
    );
}

#[tokio::test]
async fn a_file_gone_or_changed_stops_the_save_with_nothing_written() {
    let (_server, client, event) = event();
    let a = TempFile::new("a.txt", b"aaa");
    for case in ["gone", "longer", "same size", "a folder"] {
        let b = TempFile::new("b.pdf", b"bbb");
        // (The good one first: nothing of it is written either.)
        let files = picked(&[&a, &b]).await;
        match case {
            "gone" => std::fs::remove_file(&b.path).unwrap(),
            "longer" => std::fs::write(&b.path, b"bbbb").unwrap(),
            "same size" => {
                std::fs::write(&b.path, b"ccc").unwrap();
                let f = std::fs::File::options().write(true).open(&b.path).unwrap();
                f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5))
                    .unwrap();
            }
            _ => {
                std::fs::remove_file(&b.path).unwrap();
                std::fs::create_dir(&b.path).unwrap();
            }
        }
        let t = trouble(send_event_update_with(&client, "EV1", &form(), &files).await);
        let why = if ["gone", "a folder"].contains(&case) {
            FileWhy::Gone
        } else {
            FileWhy::Changed
        };
        assert_eq!((t.why, t.name.as_str()), (why, "b.pdf"), "{case}");
        assert!(t.left.is_empty(), "{case}");
        assert!(log(&event).is_empty(), "{case}: {:?}", log(&event));
    }
}

#[tokio::test]
async fn a_file_outlook_refuses_takes_the_others_off_and_nothing_is_sent() {
    let (_server, client, event) = event();
    event.lock().unwrap().faults = vec![("b.pdf", Fault::Refused)];
    let (a, b) = (TempFile::new("a.txt", b"aaa"), TempFile::new("b.pdf", b"b"));
    let files = picked(&[&a, &b]).await;
    let t = trouble(send_event_update_with(&client, "EV1", &form(), &files).await);
    assert_eq!((t.why, t.name.as_str()), (FileWhy::Refused, "b.pdf"));
    assert!(t.left.is_empty());
    assert_eq!(on_it(&event), ["old.txt"]);
    assert!(!log(&event).iter().any(|l| l.starts_with("update")));
}

/// The page waits for the save: an upload without an end would hold it.
#[tokio::test]
async fn an_upload_nobody_answers_ends_by_itself() {
    let (_server, client, event) = event();
    event.lock().unwrap().faults = vec![("b.pdf", Fault::Silent)];
    let b = TempFile::new("b.pdf", b"b");
    let files = picked(&[&b]).await;
    let began = std::time::Instant::now();
    let t = trouble(send_event_update_with(&client, "EV1", &form(), &files).await);
    assert!(began.elapsed().as_secs() < 7, "{:?}", began.elapsed());
    assert_eq!((t.why, t.name.as_str()), (FileWhy::Refused, "b.pdf"));
    assert!(t.left.is_empty());
    assert_eq!(on_it(&event), ["old.txt"]);
    assert!(!log(&event).iter().any(|l| l.starts_with("update")));
}

#[tokio::test]
async fn an_update_that_fails_takes_its_files_off_and_a_second_try_works() {
    let (_server, client, event) = event();
    event.lock().unwrap().update_fails = true;
    let (a, b) = (TempFile::new("a.txt", b"aaa"), TempFile::new("b.pdf", b"b"));
    let files = picked(&[&a, &b]).await;
    let t = trouble(send_event_update_with(&client, "EV1", &form(), &files).await);
    assert_eq!(t.why, FileWhy::Save);
    assert!(
        t.cause.to_string().contains("ErrorIrresolvableConflict"),
        "{t}"
    );
    assert!(t.left.is_empty());
    assert_eq!(on_it(&event), ["old.txt"]);
    event.lock().unwrap().update_fails = false;
    send_event_update_with(&client, "EV1", &form(), &files)
        .await
        .unwrap();
    assert_eq!(on_it(&event), ["old.txt", "a.txt", "b.pdf"]);
}

/// The update may be at the guests: it isn't called "not saved".
#[tokio::test]
async fn an_update_whose_answer_is_lost_is_not_called_failed() {
    let (_server, client, event) = event();
    event.lock().unwrap().update_unanswered = true;
    let a = TempFile::new("a.txt", b"aaa");
    let files = picked(&[&a]).await;
    let t = trouble(send_event_update_with(&client, "EV1", &form(), &files).await);
    assert_eq!(t.why, FileWhy::Unknown);
    assert!(t.left.is_empty());
    assert_eq!(on_it(&event), ["old.txt"]);
}

#[tokio::test]
async fn a_file_whose_answer_is_lost_is_found_and_taken_off() {
    for fault in [Fault::AnswerLost, Fault::NoId] {
        let (_server, client, event) = event();
        {
            let mut e = event.lock().unwrap();
            e.faults = vec![("old.txt", fault)];
            e.update_fails = true;
        }
        // (Named as the one that was there before, which stays.)
        let (a, same) = (
            TempFile::new("a.txt", b"aaa"),
            TempFile::new("old.txt", b"o"),
        );
        let files = picked(&[&a, &same]).await;
        let t = trouble(send_event_update_with(&client, "EV1", &form(), &files).await);
        assert!(t.left.is_empty());
        assert_eq!(event.lock().unwrap().made, 2);
        assert_eq!(
            event.lock().unwrap().files,
            [("old-1".to_string(), "old.txt".to_string())]
        );
        assert!(!log(&event).contains(&"take off old-1".to_string()));
    }
}

#[tokio::test]
async fn a_file_that_cannot_be_taken_off_is_named() {
    let (_server, client, event) = event();
    {
        let mut e = event.lock().unwrap();
        e.faults = vec![("a.txt", Fault::Stays), ("c.txt", Fault::OffAnswerLost)];
        e.update_fails = true;
    }
    let (a, b, c) = (
        TempFile::new("a.txt", b"aaa"),
        TempFile::new("b.pdf", b"b"),
        TempFile::new("c.txt", b"c"),
    );
    let files = picked(&[&a, &b, &c]).await;
    let t = trouble(send_event_update_with(&client, "EV1", &form(), &files).await);
    // (c went on the first try, its answer lost: not named.)
    assert_eq!(left(&t), [("new-1", "a.txt")]);
    assert_eq!(on_it(&event), ["old.txt", "a.txt"]);

    // Its answer lost, and the event can't be read: it may be there.
    let (_server, client, event) = self::event();
    {
        let mut e = event.lock().unwrap();
        e.faults = vec![("b.pdf", Fault::AnswerLost)];
        e.unreadable = true;
    }
    let files = picked(&[&a, &b]).await;
    let t = trouble(send_event_update_with(&client, "EV1", &form(), &files).await);
    assert_eq!((t.why, t.name.as_str()), (FileWhy::Refused, "b.pdf"));
    assert_eq!(left(&t), [("", "b.pdf")]);
    assert_eq!(on_it(&event), ["old.txt", "b.pdf"]);
}

#[tokio::test]
async fn an_update_without_files_asks_no_more_than_before() {
    let (_server, client, event) = event();
    send_event_update_with(&client, "EV1", &form(), &[])
        .await
        .unwrap();
    assert_eq!(
        log(&event),
        [format!("update {} with old.txt", ews_id("EV1"))]
    );
    // And its failure is the same plain one.
    event.lock().unwrap().update_fails = true;
    let e = send_event_update_with(&client, "EV1", &form(), &[])
        .await
        .unwrap_err();
    assert!(e.downcast_ref::<FileTrouble>().is_none());
    assert!(e.to_string().contains("ErrorIrresolvableConflict"));
}
