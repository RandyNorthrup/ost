// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! OST's own sounds, a ring and a notification's (TASK-1332): Qt decodes
//! the file (src/sounddecode.cpp), the engine plays it on the speaker of
//! that name (teams_cli::calling::sounds).

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use cxx_qt_lib::QString;
use teams_cli::calling::sounds::{RATE, Sound, Speaker, Voice};

/// Each plays one sound at a time: a ring, the secondary ringer's, and a
/// notification's can sound together.
static VOICES: LazyLock<Mutex<HashMap<String, Arc<Voice>>>> = LazyLock::new(Mutex::default);

unsafe extern "C" {
    /// src/sounddecode.cpp: answers with `ost_sound_decoded`, once, on a
    /// thread of its own.
    fn ost_sound_decode(url: *const QString, rate: i32, asked: *mut core::ffi::c_void);
}

/// A sound waiting for its samples. (Made on the GUI thread, taken over on
/// the decoder's.)
struct Asked {
    voice: Arc<Voice>,
    turn: u64,
    speaker: Speaker,
    looped: bool,
    ended: Box<dyn FnOnce() + Send>,
}
const _: () = {
    const fn send<T: Send>() {}
    send::<Asked>();
};

fn voice(name: &str) -> Arc<Voice> {
    VOICES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(name.to_string())
        .or_default()
        .clone()
}

/// The speaker for `name` as the settings keep it ("" and "default" are the
/// system's); `only`: no other when it isn't there.
fn speaker(name: &str, only: bool) -> Speaker {
    match name {
        "" | "default" => Speaker::Default,
        n if only => Speaker::Only(n.to_string()),
        n => Speaker::Named(n.to_string()),
    }
}

/// Play the sound at `url` on `voice_name`, in place of what that voice
/// played; its number, which `ended` is about. On the GUI thread; nothing
/// is waited for, and the file is decoded on another (a ring's took up to
/// 30 ms there).
pub fn play(
    voice_name: &str,
    url: &QString,
    speaker_name: &str,
    looped: bool,
    only: bool,
    ended: impl FnOnce(u64) + Send + 'static,
) -> u64 {
    let voice = voice(voice_name);
    let turn = voice.ask();
    let asked = Box::new(Asked {
        voice,
        turn,
        speaker: speaker(speaker_name, only),
        looped,
        ended: Box::new(move || ended(turn)),
    });
    // SAFETY: `url` lives through the call, which copies it; `asked` comes
    // back to ost_sound_decoded exactly once, which takes it over again, and
    // may do so on another thread (`Asked` is Send, checked below).
    unsafe { ost_sound_decode(url, RATE as i32, Box::into_raw(asked).cast()) };
    turn
}

pub fn stop(voice_name: &str) {
    voice(voice_name).stop();
}

/// The samples of a sound asked for in [`play`], from src/sounddecode.cpp.
///
/// # Safety
/// `asked` is the pointer `play` handed over, given back once; `samples`
/// holds `count` values (or `count` is 0).
#[unsafe(no_mangle)]
unsafe extern "C" fn ost_sound_decoded(
    asked: *mut core::ffi::c_void,
    samples: *const i16,
    count: usize,
) {
    crate::ffi::guard("ost_sound_decoded", (), || {
        if asked.is_null() {
            return;
        }
        // SAFETY: this function's contract.
        let asked = unsafe { Box::from_raw(asked.cast::<Asked>()) };
        if samples.is_null() || count == 0 {
            (asked.ended)();
            return;
        }
        // SAFETY: this function's contract.
        let samples = unsafe { std::slice::from_raw_parts(samples, count) };
        let sound = Sound {
            clip: samples.as_chunks::<2>().0.to_vec(),
            speaker: asked.speaker,
            looped: asked.looped,
        };
        asked.voice.play(asked.turn, sound, asked.ended);
    })
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_settings_words_for_a_speaker() {
        assert_eq!(speaker("", false), Speaker::Default);
        assert_eq!(speaker("default", true), Speaker::Default);
        assert_eq!(speaker("Dock", false), Speaker::Named("Dock".into()));
        assert_eq!(speaker("Dock", true), Speaker::Only("Dock".into()));
    }
}
