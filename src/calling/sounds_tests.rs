// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;
use std::sync::mpsc;

/// A sound server without sound: speakers by name, and what each of them,
/// or the default (""), was given.
#[derive(Clone, Default)]
struct Room(Arc<Mutex<RoomState>>);

#[derive(Default)]
struct RoomState {
    /// It answers (else no stream opens and no speaker is known).
    up: bool,
    speakers: Vec<&'static str>,
    /// The streams opened, by the speaker's name.
    opened: Vec<String>,
    /// The loud samples each speaker played.
    heard: std::collections::HashMap<String, usize>,
    /// Bumped to end every stream, as a server that goes does.
    era: u32,
    /// Streams open now.
    open: usize,
    /// How long opening one takes.
    slow: Duration,
    /// Opening one waits while this is set.
    gate: bool,
    /// Streams asked for, open yet or not.
    asked: usize,
}

/// A speaker's own clock, taking samples until it is dropped.
struct Playing {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Playing {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Server for Room {
    type Stream = Playing;

    fn there(&self, name: &str) -> bool {
        let r = self.0.lock().unwrap();
        r.up && r.speakers.contains(&name)
    }

    fn open(&self, name: Option<&str>, feed: &Arc<Feed>) -> Option<Playing> {
        let slow = {
            let mut r = self.0.lock().unwrap();
            r.asked += 1;
            r.slow
        };
        std::thread::sleep(slow);
        assert!(until(|| !self.0.lock().unwrap().gate), "never let through");
        let name = name.unwrap_or_default().to_string();
        let era = {
            let mut r = self.0.lock().unwrap();
            if !r.up {
                return None;
            }
            r.opened.push(name.clone());
            r.open += 1;
            r.era
        };
        let stop = Arc::new(AtomicBool::new(false));
        let (room, feed, stopped) = (self.clone(), feed.clone(), stop.clone());
        // 10 ms at a time, the first as it opens.
        let block = move |room: &Room, feed: &Feed| {
            let mut out = [[0i16; 2]; 480];
            feed.take(&mut out, RATE);
            let loud = out.iter().filter(|s| s[0] != 0).count();
            let mut r = room.0.lock().unwrap();
            *r.heard.entry(name.clone()).or_default() += loud;
        };
        block(&room, &feed);
        let thread = std::thread::spawn(move || {
            while !stopped.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(10));
                if room.0.lock().unwrap().era != era {
                    feed.lose();
                    break;
                }
                block(&room, &feed);
            }
            room.0.lock().unwrap().open -= 1;
        });
        Some(Playing {
            stop,
            thread: Some(thread),
        })
    }
}

impl Room {
    fn with(speakers: &[&'static str]) -> Self {
        let room = Self::default();
        {
            let mut r = room.0.lock().unwrap();
            r.up = true;
            r.speakers = speakers.to_vec();
        }
        room
    }

    fn heard(&self, name: &str) -> usize {
        self.0.lock().unwrap().heard.get(name).copied().unwrap_or(0)
    }

    fn opened(&self) -> Vec<String> {
        self.0.lock().unwrap().opened.clone()
    }

    /// Wait until `name` plays more than it has so far.
    fn plays(&self, name: &str) -> bool {
        let before = self.heard(name);
        until(|| self.heard(name) > before)
    }
}

fn until(done: impl Fn() -> bool) -> bool {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(20) {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

fn sound(ms: usize, speaker: Speaker, looped: bool) -> Sound {
    Sound {
        clip: vec![[1000, -1000]; RATE as usize * ms / 1000],
        speaker,
        looped,
    }
}

fn named(name: &str) -> Speaker {
    Speaker::Named(name.into())
}

/// TASK-1332: the server ends and comes back, the chosen speaker a moment
/// after the default one: a ring is heard on the chosen one again, and so
/// is the next notification.
#[test]
fn a_ring_is_back_on_its_speaker_after_the_server_was_started_again() {
    let room = Room::with(&["Dock", "Monitor"]);
    let ring = Voice::on(room.clone());
    let turn = ring.ask();
    ring.play(turn, sound(50, named("Dock"), true), || {
        panic!("a ring has no end of its own")
    });
    assert!(room.plays("Dock"));
    {
        let mut r = room.0.lock().unwrap();
        r.up = false;
        r.era += 1;
        r.speakers.clear();
    }
    assert!(until(|| room.0.lock().unwrap().open == 0));
    std::thread::sleep(AGAIN * 2);
    room.0.lock().unwrap().up = true;
    assert!(room.plays(""), "the default while the chosen one is away");
    room.0.lock().unwrap().speakers = vec!["Dock", "Monitor"];
    assert!(room.plays("Dock"), "and the chosen one again");
    let (default, dock) = (room.heard(""), room.heard("Dock"));
    assert!(until(|| room.heard("Dock") > dock + 4800));
    assert_eq!(room.heard(""), default, "only there");
    ring.stop();

    let banner = Voice::on(room.clone());
    let (tx, rx) = mpsc::channel();
    let turn = banner.ask();
    let dock = room.heard("Dock");
    banner.play(turn, sound(100, named("Dock"), false), move || {
        let _ = tx.send(());
    });
    assert!(rx.recv_timeout(Duration::from_secs(20)).is_ok(), "it ends");
    assert!(room.heard("Dock") >= dock + 4800, "heard to its end");
    assert_eq!(room.heard("Monitor"), 0);
}

#[test]
fn a_stopped_ring_is_silent_at_once_and_lets_the_speaker_go() {
    let room = Room::with(&["Dock"]);
    let ring = Voice::on(room.clone());
    let turn = ring.ask();
    ring.play(turn, sound(50, named("Dock"), true), || {
        panic!("stopped, not ended")
    });
    assert!(room.plays("Dock"));
    ring.stop();
    let feed_over = room.heard("Dock");
    assert!(until(|| room.0.lock().unwrap().open == 0));
    // (One block may have been on its way.)
    assert!(room.heard("Dock") <= feed_over + 480);
    // The sound asked for before the stop, decoded only now: not played.
    ring.play(turn, sound(50, named("Dock"), true), || {});
    std::thread::sleep(TICK * 2);
    assert_eq!(room.0.lock().unwrap().open, 0);
    assert_eq!(room.opened(), ["Dock"]);
}

/// The call was answered while the sound server took its time.
#[test]
fn a_ring_stopped_while_its_stream_opens_is_never_heard() {
    let room = Room::with(&["Dock"]);
    room.0.lock().unwrap().gate = true;
    let ring = Voice::on(room.clone());
    let turn = ring.ask();
    ring.play(turn, sound(50, named("Dock"), true), || {});
    assert!(until(|| room.0.lock().unwrap().asked == 1));
    ring.stop();
    room.0.lock().unwrap().gate = false;
    assert!(until(|| {
        let r = room.0.lock().unwrap();
        r.opened.len() == 1 && r.open == 0
    }));
    assert_eq!(room.heard("Dock"), 0);
}

#[test]
fn a_new_sound_takes_the_place_of_the_one_before() {
    let room = Room::with(&["Dock", "Monitor"]);
    let voice = Voice::on(room.clone());
    let first = voice.ask();
    voice.play(first, sound(50, named("Dock"), true), || {
        panic!("replaced, not ended")
    });
    assert!(room.plays("Dock"));
    let second = voice.ask();
    assert_ne!(first, second);
    let (tx, rx) = mpsc::channel();
    voice.play(second, sound(50, named("Monitor"), false), move || {
        let _ = tx.send(());
    });
    assert!(rx.recv_timeout(Duration::from_secs(20)).is_ok());
    assert_eq!(room.heard("Monitor"), 2400, "once, whole");
    assert_eq!(room.opened(), ["Dock", "Monitor"]);
}

/// TASK-1211: with a server that stands still nothing is played late, and
/// the caller never waits.
#[test]
fn a_notification_that_cant_be_heard_in_time_is_dropped() {
    let room = Room::with(&["Dock"]);
    room.0.lock().unwrap().up = false;
    let banner = Voice::on(room.clone());
    let (tx, rx) = mpsc::channel();
    let began = Instant::now();
    let turn = banner.ask();
    let done = tx.clone();
    banner.play(turn, sound(50, named("Dock"), false), move || {
        let _ = done.send(());
    });
    assert!(began.elapsed() < LATE, "no wait");
    assert!(rx.recv_timeout(Duration::from_secs(20)).is_ok(), "dropped");
    assert!(began.elapsed() >= LATE);
    room.0.lock().unwrap().up = true;
    std::thread::sleep(AGAIN * 3);
    assert_eq!(room.opened(), Vec::<String>::new());

    // The stream opens only after that time: it plays silence.
    room.0.lock().unwrap().slow = LATE + Duration::from_millis(200);
    let turn = banner.ask();
    banner.play(turn, sound(50, named("Dock"), false), move || {
        let _ = tx.send(());
    });
    assert!(rx.recv_timeout(Duration::from_secs(20)).is_ok());
    assert_eq!(room.opened(), ["Dock"]);
    assert_eq!(room.heard("Dock"), 0);
}

#[test]
fn a_secondary_ringer_is_silent_until_its_speaker_is_there() {
    let room = Room::with(&["Monitor"]);
    let second = Voice::on(room.clone());
    let turn = second.ask();
    let only = Speaker::Only("Dock".into());
    second.play(turn, sound(50, only, true), || {});
    std::thread::sleep(LOOK * 3);
    assert_eq!(room.opened(), Vec::<String>::new(), "never the default");
    room.0.lock().unwrap().speakers.push("Dock");
    assert!(room.plays("Dock"), "it joins in");
    room.0.lock().unwrap().speakers.pop();
    assert!(until(|| room.0.lock().unwrap().open == 0), "unplugged");
    assert_eq!(room.opened(), ["Dock"]);
    second.stop();
}

#[test]
fn samples_come_whole_again_and_again_or_once() {
    let clip: Clip = (1..=5).map(|i| [i * 10, i * -10]).collect();
    let feed = |looped| {
        Feed::new(
            Sound {
                clip: clip.clone(),
                speaker: Speaker::Default,
                looped,
            },
            Instant::now(),
        )
    };
    let left = |f: &Feed, n: usize, rate: u32| -> Vec<i16> {
        let mut out = vec![[7, 7]; n];
        f.take(&mut out, rate);
        assert!(out.iter().all(|s| s[1] == -s[0]));
        out.iter().map(|s| s[0]).collect()
    };
    let ring = feed(true);
    assert_eq!(left(&ring, 3, RATE), [10, 20, 30]);
    assert_eq!(left(&ring, 4, RATE), [40, 50, 10, 20]);
    assert!(!ring.at().over);
    let once = feed(false);
    assert_eq!(left(&once, 7, RATE), [10, 20, 30, 40, 50, 0, 0]);
    assert!(once.at().over);
    // A speaker at twice the rate: the values between them.
    assert_eq!(left(&feed(true), 4, 2 * RATE), [10, 15, 20, 25]);
    // An empty one ends, a ring's too.
    let none = Feed::new(sound(0, Speaker::Default, true), Instant::now());
    assert_eq!(left(&none, 2, RATE), [0, 0]);
    assert!(none.at().over);
}
