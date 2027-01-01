// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! OST's own sounds, a ring and a notification's, on the speaker chosen by
//! its name (TASK-1332).
//!
//! The name is looked up at the sound server each time a sound starts, on a
//! connection of the sound's own. So a sound server that was started again
//! (an update, a crash) gives the chosen speaker as before, and one plugged
//! in since is found. A ring goes on over both: its stream lost, or its
//! speaker gone or back, it is opened again.
//!
//! Nothing here keeps the caller waiting. A [`Voice`] plays one sound at a
//! time on a thread of its own, however long the server takes to answer.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The rate of a [`Clip`]'s samples.
pub const RATE: u32 = 48_000;

/// A decoded sound: 16-bit stereo at [`RATE`].
pub type Clip = Vec<[i16; 2]>;

// (Shorter in the tests, where nothing real has to open.)
/// A sound that plays once and isn't heard within this says nothing any
/// more: it is dropped (TASK-1211).
const LATE: Duration = Duration::from_millis(if cfg!(test) { 1000 } else { 2000 });
/// How often a sound that goes on looks which speaker its name gives now.
const LOOK: Duration = Duration::from_millis(if cfg!(test) { 200 } else { 2000 });
/// The pause before a speaker that didn't open is tried again.
const AGAIN: Duration = Duration::from_millis(if cfg!(test) { 50 } else { 500 });
/// A stream that takes no samples for this long is a lost one.
const STALLED: Duration = Duration::from_millis(1500);
/// What the server still holds when the last sample was taken.
const TAIL: Duration = Duration::from_millis(300);
/// How often a playing sound is looked after.
const TICK: Duration = Duration::from_millis(100);

/// Which speaker a sound goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Speaker {
    /// The system's default, also when it changes.
    Default,
    /// The one with this name, the default while there is none.
    Named(String),
    /// The one with this name only: silent while there is none.
    Only(String),
}

impl Speaker {
    fn name(&self) -> Option<&str> {
        match self {
            Speaker::Default => None,
            Speaker::Named(n) | Speaker::Only(n) => Some(n),
        }
    }
}

/// A sound to play.
pub struct Sound {
    pub clip: Clip,
    pub speaker: Speaker,
    /// Again and again until it is stopped (a ring), else once.
    pub looped: bool,
}

/// What a stream takes its samples from.
pub struct Feed {
    clip: Clip,
    looped: bool,
    /// When the sound was asked for.
    asked: Instant,
    at: Mutex<At>,
    /// The stream is gone (its server ended, its speaker was unplugged).
    lost: AtomicBool,
}

struct At {
    /// The next sample's place in the clip, between two of them at another
    /// rate than the clip's.
    place: f64,
    /// When samples were last taken.
    taken: Option<Instant>,
    /// Played to its end, or dropped as too late.
    over: bool,
}

impl Feed {
    fn new(sound: Sound, asked: Instant) -> Self {
        Self {
            clip: sound.clip,
            looped: sound.looped,
            asked,
            at: Mutex::new(At {
                place: 0.0,
                taken: None,
                over: false,
            }),
            lost: AtomicBool::new(false),
        }
    }

    fn at(&self) -> MutexGuard<'_, At> {
        self.at.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The next samples, at `rate` Hz; silence once it is over.
    pub(super) fn take(&self, out: &mut [[i16; 2]], rate: u32) {
        let step = f64::from(RATE) / f64::from(rate.max(1));
        let len = self.clip.len();
        let mut at = self.at();
        if at.taken.is_none() && !self.looped && self.asked.elapsed() > LATE {
            at.over = true;
        }
        at.taken = Some(Instant::now());
        for sample in out {
            if at.place >= len as f64 {
                if self.looped && len > 0 {
                    at.place %= len as f64;
                } else {
                    at.over = true;
                }
            }
            if at.over {
                *sample = [0, 0];
                continue;
            }
            let i = at.place as usize;
            let part = at.place - i as f64;
            // (The sample after the last: the first of the next round.)
            let next = match self.clip.get(i + 1) {
                Some(s) => *s,
                None if self.looped => self.clip[0],
                None => [0, 0],
            };
            for (s, (a, b)) in sample.iter_mut().zip(self.clip[i].iter().zip(next)) {
                *s = (f64::from(*a) + part * (f64::from(b) - f64::from(*a))).round() as i16;
            }
            at.place += step;
        }
    }

    pub(super) fn lose(&self) {
        self.lost.store(true, Ordering::SeqCst);
    }

    fn began(&self) -> bool {
        self.at().taken.is_some()
    }

    /// Nothing was taken since `since`, for longer than a stream may stand
    /// still.
    fn stalled(&self, since: Instant) -> bool {
        let last = self.at().taken.map_or(since, |t| t.max(since));
        last.elapsed() > STALLED
    }
}

/// The sound server, as a sound needs it (a stand-in in the tests).
pub trait Server: Send + Sync + 'static {
    /// An open stream; dropped, it ends.
    type Stream;
    /// Whether a speaker with this name is there now.
    fn there(&self, name: &str) -> bool;
    /// A stream to the speaker named, or to the default; it takes from `feed`.
    fn open(&self, name: Option<&str>, feed: &Arc<Feed>) -> Option<Self::Stream>;
}

/// One sound at a time: a new one takes the place of the one before.
pub struct Voice<S: Server = super::audio::Speakers> {
    shared: Arc<Shared<S>>,
}

struct Shared<S> {
    server: S,
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    /// The turn that may play; 0 is none.
    turn: u64,
    asked: Option<Instant>,
    next: Option<(Sound, Ended)>,
    /// The sound that plays, silenced at once when its turn is over.
    playing: Option<Arc<Feed>>,
    /// Its thread runs.
    working: bool,
}

type Ended = Box<dyn FnOnce() + Send>;

/// Turns are told apart over all voices.
static TURNS: AtomicU64 = AtomicU64::new(0);

impl Voice {
    pub fn new() -> Self {
        Self::on(super::audio::Speakers)
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: Server> Voice<S> {
    fn on(server: S) -> Self {
        Self {
            shared: Arc::new(Shared {
                server,
                state: Mutex::default(),
                changed: Condvar::new(),
            }),
        }
    }

    /// Take the voice for a sound asked for now: the one before is silent
    /// from here on, and the turn given back is what [`play`](Self::play)
    /// needs, once the sound is decoded.
    pub fn ask(&self) -> u64 {
        let turn = TURNS.fetch_add(1, Ordering::SeqCst) + 1;
        self.shared.give(turn);
        turn
    }

    /// Play `sound`, unless the voice was stopped or taken since `turn` was
    /// given. `ended` is called when it has come to its end or was dropped,
    /// not when it is stopped or another takes its place.
    pub fn play(&self, turn: u64, sound: Sound, ended: impl FnOnce() + Send + 'static) {
        let mut state = self.shared.state();
        if state.turn != turn {
            return;
        }
        state.next = Some((sound, Box::new(ended)));
        self.shared.changed.notify_all();
        if !state.working {
            state.working = true;
            let shared = self.shared.clone();
            std::thread::spawn(move || shared.work());
        }
    }

    pub fn stop(&self) {
        self.shared.give(0);
    }
}

impl<S: Server> Shared<S> {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The voice is `turn`'s now, asked for at this moment.
    fn give(&self, turn: u64) {
        let mut state = self.state();
        state.turn = turn;
        state.asked = Some(Instant::now());
        state.next = None;
        if let Some(feed) = state.playing.take() {
            feed.at().over = true;
        }
        self.changed.notify_all();
    }

    /// The voice's thread: until there is no sound left for it.
    fn work(&self) {
        loop {
            let (turn, speaker, feed, ended) = {
                let mut state = self.state();
                let Some((sound, ended)) = state.next.take() else {
                    state.playing = None;
                    state.working = false;
                    return;
                };
                let asked = state.asked.unwrap_or_else(Instant::now);
                let speaker = sound.speaker.clone();
                let feed = Arc::new(Feed::new(sound, asked));
                state.playing = Some(feed.clone());
                (state.turn, speaker, feed, ended)
            };
            if self.sound(turn, &speaker, &feed) {
                ended();
            }
        }
    }

    /// Wait, no longer than `turn` may play; whether it still may.
    fn wait(&self, turn: u64, long: Duration) -> bool {
        let state = self.state();
        let (state, _) = self
            .changed
            .wait_timeout_while(state, long, |s| s.turn == turn)
            .unwrap_or_else(|e| e.into_inner());
        state.turn == turn
    }

    /// Play one sound; whether it ended by itself.
    fn sound(&self, turn: u64, speaker: &Speaker, feed: &Arc<Feed>) -> bool {
        while self.wait(turn, Duration::ZERO) {
            if !feed.looped && (feed.began() || feed.asked.elapsed() > LATE) {
                // (Begun and lost: the rest of it isn't played late.)
                tracing::info!(began = feed.began(), "sound: dropped");
                return true;
            }
            let there = speaker.name().is_some_and(|n| self.server.there(n));
            let name = speaker.name().filter(|_| there);
            if name.is_none() && matches!(speaker, Speaker::Only(_)) {
                self.wait(turn, LOOK);
                continue;
            }
            feed.lost.store(false, Ordering::SeqCst);
            let Some(stream) = self.server.open(name, feed) else {
                self.wait(turn, AGAIN);
                continue;
            };
            let over = self.while_open(turn, feed, speaker, there);
            drop(stream);
            if over {
                return true;
            }
        }
        false
    }

    /// Look after an open stream until it has to go; whether the sound is
    /// over then.
    fn while_open(&self, turn: u64, feed: &Feed, speaker: &Speaker, there: bool) -> bool {
        let since = Instant::now();
        let mut looked = since;
        while self.wait(turn, TICK) {
            if feed.at().over {
                return self.wait(turn, TAIL);
            }
            if feed.lost.load(Ordering::SeqCst) || feed.stalled(since) {
                tracing::info!("sound: its stream is lost");
                return false;
            }
            if let Some(name) = speaker.name().filter(|_| feed.looped)
                && looked.elapsed() >= LOOK
            {
                looked = Instant::now();
                if self.server.there(name) != there {
                    tracing::info!(back = !there, "sound: its speaker came or went");
                    return false;
                }
            }
        }
        false
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "sounds_tests.rs"]
mod tests;
