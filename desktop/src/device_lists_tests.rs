// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//! The kept device list (device_lists.rs) with a stand-in for the sound
//! server's query, which each test holds and lets go.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

use teams_cli::calling::pw_defaults::DeviceGroup;

use super::*;

/// Only so that a broken list fails a test instead of hanging it: nothing
/// waits this long otherwise.
const HANG: Duration = Duration::from_secs(20);

/// The sound server: a question is noted as `asked`, then held until the
/// test sends its answer.
struct Server {
    kept: Arc<Kept<&'static str>>,
    answers: Sender<Option<&'static str>>,
    asked: Receiver<()>,
    questions: Arc<AtomicUsize>,
    query: Option<Box<dyn FnMut() -> Option<&'static str> + Send>>,
    /// What the kept list was as each answer was announced.
    announced: (Sender<Option<&'static str>>, Receiver<Option<&'static str>>),
}

impl Server {
    fn new() -> Self {
        let (answers, held) = mpsc::channel();
        let (note, asked) = mpsc::channel();
        let questions = Arc::new(AtomicUsize::new(0));
        let count = questions.clone();
        Self {
            // (A pause only another ask ends: no clock in these tests.)
            kept: Arc::new(Kept::new(Duration::MAX)),
            answers,
            asked,
            questions,
            query: Some(Box::new(move || {
                count.fetch_add(1, Ordering::SeqCst);
                let _ = note.send(());
                held.recv().ok().flatten()
            })),
            announced: mpsc::channel(),
        }
    }

    /// Ask with the held query (the first call), or with one that counts and
    /// answers at once (every later one: it must not run while the first
    /// does).
    fn ask(&mut self) {
        let count = self.questions.clone();
        let query = self.query.take().unwrap_or_else(|| {
            Box::new(move || {
                count.fetch_add(1, Ordering::SeqCst);
                Some("a second question's answer")
            })
        });
        let (kept, announce) = (self.kept.clone(), self.announced.0.clone());
        self.kept.ask(
            query,
            Some(Box::new(move || {
                let _ = announce.send(kept.last());
            })),
        );
    }

    fn wait_asked(&self) {
        self.asked.recv_timeout(HANG).expect("the query runs");
    }

    fn announced(&self) -> Option<&'static str> {
        self.announced.1.recv_timeout(HANG).expect("an answer")
    }
}

#[test]
fn a_caller_is_answered_while_the_query_is_held() {
    let mut server = Server::new();
    let (returned, back) = mpsc::channel();
    let kept = server.kept.clone();
    let query = server.query.take().unwrap();
    let announce = server.announced.0.clone();
    std::thread::spawn(move || {
        let known = kept.clone();
        kept.ask(
            query,
            Some(Box::new(move || {
                let _ = announce.send(known.last());
            })),
        );
        let _ = returned.send(kept.last());
    });
    server.wait_asked();
    assert_eq!(
        back.recv_timeout(HANG),
        Ok(None),
        "the caller goes on, with nothing known, while the server is silent"
    );
    server.answers.send(Some("headset")).unwrap();
    assert_eq!(server.announced(), Some("headset"));
}

#[test]
fn ten_callers_make_one_query() {
    let mut server = Server::new();
    for _ in 0..10 {
        server.ask();
    }
    server.wait_asked();
    server.answers.send(Some("headset")).unwrap();
    assert_eq!(server.announced(), Some("headset"));
    assert_eq!(server.questions.load(Ordering::SeqCst), 1);
    // Answered: the next caller asks anew.
    server.ask();
    assert_eq!(server.announced(), Some("a second question's answer"));
    assert_eq!(server.questions.load(Ordering::SeqCst), 2);
}

/// OST's start asks for nobody in particular: a view that opens before the
/// answer is told all the same.
#[test]
fn a_view_that_asks_during_the_starts_question_is_told() {
    let mut server = Server::new();
    server.kept.ask(server.query.take().unwrap(), None);
    server.wait_asked();
    server.ask();
    server.answers.send(Some("headset")).unwrap();
    assert_eq!(server.announced(), Some("headset"));
    assert_eq!(server.questions.load(Ordering::SeqCst), 1);
}

#[test]
fn a_list_is_due_before_the_first_and_once_it_is_old() {
    let hour = Duration::from_secs(3600);
    let mut server = Server::new();
    assert!(server.kept.is_due(hour), "none yet");
    server.ask();
    server.wait_asked();
    assert!(!server.kept.is_due(Duration::ZERO), "already asked for");
    server.answers.send(Some("headset")).unwrap();
    server.announced();
    assert!(!server.kept.is_due(hour));
    std::thread::sleep(Duration::from_millis(5));
    assert!(server.kept.is_due(Duration::from_millis(1)));
}

#[test]
fn a_failed_query_keeps_the_last_list_and_is_asked_again() {
    let mut server = Server::new();
    server.kept.state().last = Some("built-in");
    server.ask();
    server.wait_asked();
    server.answers.send(None).unwrap();
    // (Asked again by someone, which ends the pause: the second question
    // shows that the first one's failure has been dealt with.)
    server.ask();
    server.wait_asked();
    assert_eq!(server.kept.last(), Some("built-in"));
    server.answers.send(Some("headset")).unwrap();
    assert_eq!(server.announced(), Some("headset"));
    assert_eq!(server.questions.load(Ordering::SeqCst), 2);
}

fn picture() -> DevicePicture {
    DevicePicture {
        inputs: vec![
            ("mic-1".into(), "Test headset".into()),
            ("mic-2".into(), "Test webcam".into()),
        ],
        outputs: vec!["Test headset".into(), "Test monitor".into()],
        default_input: Some("Test webcam".into()),
        default_output: Some("Test monitor".into()),
        groups: vec![
            DeviceGroup {
                id: "50".into(),
                label: "Test headset".into(),
                internal: false,
                mic: "Test headset".into(),
                speaker: "Test headset".into(),
            },
            DeviceGroup {
                id: "60".into(),
                label: "Test webcam".into(),
                internal: false,
                mic: "Test webcam".into(),
                speaker: "Test monitor".into(),
            },
        ],
        spatial: Vec::new(),
    }
}

fn parsed(json: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap()
}

#[test]
fn an_unknown_list_says_so_and_an_empty_one_doesnt() {
    let unknown = parsed(&devices_json(None, |_| true, false));
    assert_eq!(unknown["known"], json!(false));
    let empty = parsed(&devices_json(
        Some(&DevicePicture::default()),
        |_| true,
        true,
    ));
    assert_eq!(
        empty,
        json!({ "known": true, "inputs": [], "outputs": [], "defaultInput": null, "defaultOutput": null,
                "groups": [], "inputDevices": [], "micNamed": true })
    );
}

#[test]
fn a_changed_policy_takes_its_microphones_out_of_a_kept_list() {
    let kept = picture();
    let all = parsed(&devices_json(Some(&kept), |_| true, false));
    assert_eq!(all["inputs"], json!(["Test headset", "Test webcam"]));
    assert_eq!(all["defaultInput"], json!("Test webcam"));
    assert_eq!(all["groups"].as_array().unwrap().len(), 2);
    // The same list, no new query, once the policy allows only the headset.
    let some = parsed(&devices_json(
        Some(&kept),
        |mic| mic == "Test headset",
        false,
    ));
    assert_eq!(some["inputs"], json!(["Test headset"]));
    assert_eq!(
        some["inputDevices"],
        json!([{ "id": "mic-1", "name": "Test headset" }])
    );
    assert_eq!(some["defaultInput"], json!(null));
    assert_eq!(some["groups"].as_array().unwrap().len(), 1);
    assert_eq!(some["groups"][0]["mic"], json!("Test headset"));
    // Speakers aren't the policy's.
    assert_eq!(some["outputs"], all["outputs"]);
    assert_eq!(some["defaultOutput"], json!("Test monitor"));
}
