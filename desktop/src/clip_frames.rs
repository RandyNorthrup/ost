//! `ClipFrames`: records a video clip from what the recorder's picture
//! shows (src/clipframes.cpp), as Teams' recorder records its canvas. A
//! QML item placed inside the picture item it records.
//!
//! The clip's sound comes from one microphone only: the one picked in the
//! recorder, else OST_MIC_DEVICE's, else the one chosen in Settings >
//! Devices (the system default only when nothing names one). With the
//! microphone off no microphone is opened and the clip's sound is silence.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtQuick/QQuickItem>);
        type QQuickItem;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QQuickItem]
        /// The microphone the clip records from ("" when none is open).
        #[qproperty(QString, mic_name)]
        type ClipFrames = super::ClipFramesRust;
    }

    unsafe extern "RustQt" {
        /// Get ready to record the parent item at `width` x `height` with
        /// microphone `mic_id` (a name `backend.audioDevices()` lists; ""
        /// for the one chosen for this device) if `mic_on`, else silence
        /// (no microphone is opened). The microphone opens now, so the
        /// clip's first moments have sound.
        #[qinvokable]
        fn prepare(
            self: Pin<&mut ClipFrames>,
            mic_id: &QString,
            mic_on: bool,
            width: i32,
            height: i32,
        ) -> bool;
        /// Start recording to `path` (a local file), after prepare.
        #[qinvokable]
        fn start(self: Pin<&mut ClipFrames>, path: &QString) -> bool;
        #[qinvokable]
        fn pause(self: Pin<&mut ClipFrames>);
        #[qinvokable]
        fn resume(self: Pin<&mut ClipFrames>);
        /// Stop; `stopped` follows once the file is complete.
        #[qinvokable]
        fn stop(self: Pin<&mut ClipFrames>);
        /// Let the finished (or abandoned) recording go.
        #[qinvokable]
        fn release(self: Pin<&mut ClipFrames>);

        /// The time recorded so far (paused time excluded).
        #[qsignal]
        fn recorded(self: Pin<&mut ClipFrames>, ms: i64);
        /// The recording is complete in `path`.
        #[qsignal]
        fn stopped(self: Pin<&mut ClipFrames>, path: QString);
        #[qsignal]
        fn failed(self: Pin<&mut ClipFrames>, message: QString);
    }

    impl cxx_qt::Constructor<()> for ClipFrames {}
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::collections::{HashMap, VecDeque};
use std::ffi::{CStr, CString};
use std::sync::{Arc, LazyLock, Mutex};
use teams_cli::calling::audio::{ChosenMicCapture, MicChoice};

#[derive(Default)]
pub struct ClipFramesRust {
    mic_name: QString,
    /// Where its open microphone is kept in CLIP_MICS.
    mic_key: Option<usize>,
}

/// The clip's sound: mono 16-bit at this rate.
const CLIP_AUDIO_RATE: u32 = 48_000;
/// The microphone's samples kept for the encoder at most (half a second);
/// older ones go.
const CLIP_AUDIO_KEEP: usize = CLIP_AUDIO_RATE as usize / 2;

/// A clip's open microphone and the samples it gave that the encoder
/// hasn't taken.
struct ClipMic {
    _capture: ChosenMicCapture,
    samples: Arc<Mutex<VecDeque<i16>>>,
}

/// The open microphones, by the ClipFrames item recording with them.
static CLIP_MICS: LazyLock<Mutex<HashMap<usize, ClipMic>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn clip_mics() -> std::sync::MutexGuard<'static, HashMap<usize, ClipMic>> {
    CLIP_MICS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The microphones a clip may record from, in order: the one `picked` in
/// the recorder, then OST_MIC_DEVICE's (`env`: this instance's
/// microphone, as calls use it, since the settings file is shared between
/// instances), else the one chosen in Settings > Devices (`settings`).
/// The system default is a choice only when neither names a device.
fn mic_candidates(picked: &str, env: Option<&str>, settings: Option<&str>) -> Vec<MicChoice> {
    let named = |v: Option<&str>| {
        v.map(str::trim)
            .filter(|v| !v.is_empty() && *v != "default")
            .map(str::to_string)
    };
    let mut list = Vec::new();
    if let Some(p) = named(Some(picked)) {
        list.push(MicChoice::Named(p));
    }
    match named(env).or_else(|| named(settings)) {
        Some(n) => {
            if !list.contains(&MicChoice::Named(n.clone())) {
                list.push(MicChoice::Named(n));
            }
        }
        None => list.push(MicChoice::SystemDefault),
    }
    list
}

/// With the microphone on, open the first of `candidates` that opens,
/// with `open`; with it off, nothing (`open` isn't called).
fn open_clip_mic<T>(
    mic_on: bool,
    candidates: impl FnOnce() -> Vec<MicChoice>,
    open: impl FnMut(&MicChoice) -> Option<T>,
) -> Option<T> {
    if !mic_on {
        return None;
    }
    candidates().iter().find_map(open)
}

/// The clip's microphone for `picked` (see `mic_candidates`) if `mic_on`.
fn open_mic(mic_on: bool, picked: &str) -> Option<(ClipMic, String)> {
    let candidates = || {
        let env = std::env::var("OST_MIC_DEVICE").ok();
        let settings = crate::backend::load_settings();
        let chosen = settings.get("micDevice").and_then(|v| v.as_str());
        mic_candidates(picked, env.as_deref(), chosen)
    };
    open_clip_mic(mic_on, candidates, |choice| {
        let samples = Arc::new(Mutex::new(VecDeque::new()));
        let sink = samples.clone();
        let capture = ChosenMicCapture::open(choice, CLIP_AUDIO_RATE, move |block| {
            let mut q = sink.lock().unwrap_or_else(|e| e.into_inner());
            q.extend(block.iter().copied());
            let over = q.len().saturating_sub(CLIP_AUDIO_KEEP);
            q.drain(..over);
        })?;
        let name = capture.name().to_string();
        Some((
            ClipMic {
                _capture: capture,
                samples,
            },
            name,
        ))
    })
}

/// Drop the samples the microphone gave so far (before recording starts,
/// and while it was paused).
fn clear_samples(key: usize) {
    if let Some(m) = clip_mics().get(&key) {
        m.samples.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

impl cxx_qt::Constructor<()> for qobject::ClipFrames {
    type BaseArguments = ();
    type InitializeArguments = ();
    type NewArguments = ();

    fn route_arguments(_: ()) -> ((), (), ()) {
        ((), (), ())
    }

    fn new(_: ()) -> ClipFramesRust {
        ClipFramesRust::default()
    }
}

unsafe extern "C" {
    fn ost_clip_frames_prepare(
        helper: *mut core::ffi::c_void,
        audio_rate: i32,
        width: i32,
        height: i32,
    ) -> bool;
    fn ost_clip_frames_start(
        helper: *mut core::ffi::c_void,
        path: *const core::ffi::c_char,
    ) -> bool;
    fn ost_clip_frames_pause(helper: *mut core::ffi::c_void);
    fn ost_clip_frames_resume(helper: *mut core::ffi::c_void);
    fn ost_clip_frames_stop(helper: *mut core::ffi::c_void);
    fn ost_clip_frames_release(helper: *mut core::ffi::c_void);
}

fn helper(item: Pin<&mut qobject::ClipFrames>) -> *mut core::ffi::c_void {
    // SAFETY: only the pointer is taken; C++ treats it as the QQuickItem.
    unsafe { item.get_unchecked_mut() as *mut qobject::ClipFrames as *mut core::ffi::c_void }
}

fn c(s: &QString) -> CString {
    CString::new(s.to_string().replace('\0', "")).unwrap_or_default()
}

impl qobject::ClipFrames {
    pub fn prepare(
        mut self: Pin<&mut Self>,
        mic_id: &QString,
        mic_on: bool,
        width: i32,
        height: i32,
    ) -> bool {
        self.as_mut().close_mic();
        let ok = unsafe {
            ost_clip_frames_prepare(helper(self.as_mut()), CLIP_AUDIO_RATE as i32, width, height)
        };
        if !ok {
            return false;
        }
        let key = helper(self.as_mut()) as usize;
        match open_mic(mic_on, &mic_id.to_string()) {
            Some((mic, name)) => {
                clip_mics().insert(key, mic);
                self.as_mut().rust_mut().mic_key = Some(key);
                self.set_mic_name(QString::from(name.as_str()));
            }
            None if mic_on => {
                tracing::warn!("The clip's microphone isn't there; recording silence")
            }
            None => {}
        }
        true
    }
    pub fn start(mut self: Pin<&mut Self>, path: &QString) -> bool {
        let p = c(path);
        clear_samples(helper(self.as_mut()) as usize);
        unsafe { ost_clip_frames_start(helper(self), p.as_ptr()) }
    }
    pub fn pause(self: Pin<&mut Self>) {
        unsafe { ost_clip_frames_pause(helper(self)) }
    }
    pub fn resume(mut self: Pin<&mut Self>) {
        clear_samples(helper(self.as_mut()) as usize);
        unsafe { ost_clip_frames_resume(helper(self)) }
    }
    pub fn stop(mut self: Pin<&mut Self>) {
        unsafe { ost_clip_frames_stop(helper(self.as_mut())) }
        // The rest of the sound went in on stop: the microphone closes.
        self.close_mic();
    }
    pub fn release(mut self: Pin<&mut Self>) {
        self.as_mut().close_mic();
        unsafe { ost_clip_frames_release(helper(self)) }
    }
    fn close_mic(mut self: Pin<&mut Self>) {
        let key = helper(self.as_mut()) as usize;
        clip_mics().remove(&key);
        self.as_mut().rust_mut().mic_key = None;
        if !self.mic_name().is_empty() {
            self.set_mic_name(QString::default());
        }
    }
}

/// SAFETY: called by src/clipframes.cpp on the GUI thread with `out`
/// room for `max` samples.
#[unsafe(no_mangle)]
extern "C" fn ost_clip_frames_take_audio(
    helper: *mut core::ffi::c_void,
    out: *mut i16,
    max: i64,
) -> i64 {
    let mics = clip_mics();
    let Some(mic) = mics.get(&(helper as usize)) else {
        return -1;
    };
    if out.is_null() || max <= 0 {
        return 0;
    }
    let mut q = mic.samples.lock().unwrap_or_else(|e| e.into_inner());
    let n = q.len().min(max as usize);
    let dst = unsafe { std::slice::from_raw_parts_mut(out, n) };
    for (d, s) in dst.iter_mut().zip(q.drain(..n)) {
        *d = s;
    }
    n as i64
}

/// SAFETY (all three): called by src/clipframes.cpp on the GUI thread with
/// the item passed to ost_clip_frames_start, which stays alive until it
/// calls release (QML does so when the recorder goes).
unsafe fn item<'a>(helper: *mut core::ffi::c_void) -> Pin<&'a mut qobject::ClipFrames> {
    unsafe { Pin::new_unchecked(&mut *(helper as *mut qobject::ClipFrames)) }
}

#[unsafe(no_mangle)]
extern "C" fn ost_clip_frames_recorded(helper: *mut core::ffi::c_void, ms: i64) {
    if !helper.is_null() {
        unsafe { item(helper) }.recorded(ms);
    }
}

#[unsafe(no_mangle)]
extern "C" fn ost_clip_frames_stopped(
    helper: *mut core::ffi::c_void,
    path: *const core::ffi::c_char,
) {
    if helper.is_null() || path.is_null() {
        return;
    }
    let p = unsafe { CStr::from_ptr(path) }
        .to_string_lossy()
        .to_string();
    unsafe { item(helper) }.stopped(QString::from(p.as_str()));
}

#[unsafe(no_mangle)]
extern "C" fn ost_clip_frames_failed(
    helper: *mut core::ffi::c_void,
    message: *const core::ffi::c_char,
) {
    if helper.is_null() || message.is_null() {
        return;
    }
    let m = unsafe { CStr::from_ptr(message) }
        .to_string_lossy()
        .to_string();
    unsafe { item(helper) }.failed(QString::from(m.as_str()));
}

impl Drop for ClipFramesRust {
    fn drop(&mut self) {
        // A recorder that goes without release closes its microphone.
        if let Some(key) = self.mic_key.take() {
            clip_mics().remove(&key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn named(n: &str) -> MicChoice {
        MicChoice::Named(n.to_string())
    }

    #[test]
    fn picked_microphone_comes_first() {
        assert_eq!(
            mic_candidates("ost_vmic", Some("ost_env_mic"), Some("Built-in Audio")),
            vec![named("ost_vmic"), named("ost_env_mic")]
        );
        assert_eq!(
            mic_candidates("ost_vmic", None, Some("Built-in Audio")),
            vec![named("ost_vmic"), named("Built-in Audio")]
        );
        assert_eq!(
            mic_candidates("ost_vmic", None, None),
            vec![named("ost_vmic"), MicChoice::SystemDefault]
        );
        // The same device isn't tried twice.
        assert_eq!(
            mic_candidates("ost_vmic", Some("ost_vmic"), None),
            vec![named("ost_vmic")]
        );
    }

    #[test]
    fn instance_microphone_wins_over_shared_settings() {
        // OST_MIC_DEVICE pins this instance's microphone: the settings file
        // other instances share (which may name the laptop's own) is not
        // tried, and neither is the system default.
        assert_eq!(
            mic_candidates("", Some("ost_env_mic"), Some("Built-in Audio")),
            vec![named("ost_env_mic")]
        );
        assert_eq!(
            mic_candidates("", Some("ost_env_mic"), None),
            vec![named("ost_env_mic")]
        );
    }

    #[test]
    fn settings_microphone_without_a_pick() {
        assert_eq!(
            mic_candidates("", None, Some("USB Headset")),
            vec![named("USB Headset")]
        );
        assert_eq!(
            mic_candidates("", Some(""), Some("USB Headset")),
            vec![named("USB Headset")]
        );
    }

    #[test]
    fn system_default_only_when_nothing_names_a_microphone() {
        assert_eq!(
            mic_candidates("", None, None),
            vec![MicChoice::SystemDefault]
        );
        assert_eq!(
            mic_candidates("", None, Some("default")),
            vec![MicChoice::SystemDefault]
        );
        assert_eq!(
            mic_candidates(" ", Some(""), Some("")),
            vec![MicChoice::SystemDefault]
        );
    }

    #[test]
    fn microphone_off_opens_nothing() {
        let tried = RefCell::new(Vec::new());
        let opened: Option<MicChoice> = open_clip_mic(
            false,
            || panic!("no microphone is looked up with the microphone off"),
            |c| {
                tried.borrow_mut().push(c.clone());
                Some(c.clone())
            },
        );
        assert_eq!(opened, None);
        assert!(tried.borrow().is_empty());
    }

    #[test]
    fn chosen_microphone_is_the_one_opened() {
        // Every device opens: the first choice is used and nothing else is
        // opened.
        let tried = RefCell::new(Vec::new());
        let opened = open_clip_mic(
            true,
            || mic_candidates("ost_vmic", Some("ost_env_mic"), Some("Built-in Audio")),
            |c| {
                tried.borrow_mut().push(c.clone());
                Some(c.clone())
            },
        );
        assert_eq!(opened, Some(named("ost_vmic")));
        assert_eq!(*tried.borrow(), vec![named("ost_vmic")]);
    }

    #[test]
    fn missing_microphone_falls_back_only_to_chosen_ones() {
        // The recorder's pick is gone: the instance's microphone is used.
        let tried = RefCell::new(Vec::new());
        let opened = open_clip_mic(
            true,
            || mic_candidates("gone", Some("ost_env_mic"), Some("Built-in Audio")),
            |c| {
                tried.borrow_mut().push(c.clone());
                (*c != named("gone")).then(|| c.clone())
            },
        );
        assert_eq!(opened, Some(named("ost_env_mic")));
        // Every chosen device is gone: nothing opens (silence), and neither
        // the settings' device nor the system default is tried.
        tried.borrow_mut().clear();
        let opened: Option<MicChoice> = open_clip_mic(
            true,
            || mic_candidates("gone", Some("also_gone"), Some("Built-in Audio")),
            |c| {
                tried.borrow_mut().push(c.clone());
                None
            },
        );
        assert_eq!(opened, None);
        assert_eq!(*tried.borrow(), vec![named("gone"), named("also_gone")]);
    }

    #[test]
    fn recorder_never_opens_a_qt_microphone() {
        // The clip's sound goes in as buffers; a QAudioInput (which opens
        // the system's microphone even when muted) must not come back.
        let src = include_str!("clipframes.cpp");
        let code: String = src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code.contains("QAudioInput"),
            "clipframes.cpp uses QAudioInput"
        );
        assert!(
            !code.contains("QMediaDevices"),
            "clipframes.cpp picks Qt devices"
        );
        assert!(code.contains("setAudioBufferInput"));
    }

    #[test]
    fn taking_audio_without_a_microphone_means_silence() {
        let mut buf = [7i16; 4];
        let key = 0x7e57_0001usize;
        assert_eq!(
            ost_clip_frames_take_audio(key as *mut core::ffi::c_void, buf.as_mut_ptr(), 4),
            -1
        );
        assert_eq!(buf, [7; 4]);
    }
}
