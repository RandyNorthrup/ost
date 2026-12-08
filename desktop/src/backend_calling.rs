//! The Calling domain (docs/desktop-backend.md), first part: your devices
//! and media (cameras and their controls, microphones and speakers, the
//! audio test, ringer, noise suppression, music mode, spatial audio), video
//! backgrounds and filters, avatars, and voice and face recognition.
//! QML: `callBackend` (Main.qml).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// The pre-join's "Test mic and speaker" (audio_test_tone /
        /// audio_test_monitor): {tone: "" | "loading" | "playing" |
        /// "error", monitor: "" | "starting" | "ready" | "error"}.
        #[qproperty(QString, audio_test_json)]
        /// Settings ▸ Recognition: {loaded, voice, voiceRecording, face,
        /// faceCapture, passiveVoice, error, busy}.
        #[qproperty(QString, recognition_json)]
        /// An incoming call is ringing here (the ringer plays).
        #[qproperty(bool, ringer_on)]
        /// "", "ringing", "connecting", "connected" or "ended".
        #[qproperty(QString, call_state)]
        #[qproperty(QString, call_peer)]
        #[qproperty(QString, call_peer_id)]
        #[qproperty(bool, call_video_offered)]
        /// The current call can carry our video, and whether the camera is on.
        #[qproperty(bool, call_can_video)]
        #[qproperty(bool, call_camera_on)]
        /// The call is a Teams meeting (joined from its link).
        #[qproperty(bool, call_meeting)]
        /// The meeting's participants: [{id, name, role, active, server_muted, muted, …}].
        #[qproperty(QString, call_roster_json)]
        /// Whose camera shows where in a meeting: {mri: frame key}.
        #[qproperty(QString, call_video_json)]
        /// The meeting's dominant speaker (the media processor's history).
        #[qproperty(QString, call_speaker_mri)]
        /// Who is speaking now (Teams' voice-level outline): [mri].
        #[qproperty(QString, call_speaking_json)]
        /// Sign language mode: who is actively signing now (their data
        /// channel events, and ours as we send them): [mri].
        #[qproperty(QString, call_signing_json)]
        /// The meeting has muted us.
        #[qproperty(bool, call_muted_by_meeting)]
        /// You're talking with the mic off (Teams' DeviceSpeakWhileMuted:
        /// two of the last three seconds loud while muted).
        #[qproperty(bool, call_speaking_while_muted)]
        /// Who is in the open chat's call while we aren't: [{id, name}].
        #[qproperty(QString, chat_live_roster_json)]
        /// Bumped when the meeting mutes us while we're talking (Teams'
        /// "You've been muted" alert).
        #[qproperty(i32, call_muted_remotely)]
        /// Teams' network strength for the call: "Good", "Poor" or "Bad".
        #[qproperty(QString, call_network_strength)]
        /// The meeting is locked (Teams' Lock the meeting).
        #[qproperty(bool, call_meeting_locked)]
        /// The call is a scheduled meeting joined from its link (not a
        /// chat's group call or Meet now).
        #[qproperty(bool, call_scheduled)]
        /// The call is a channel's Meet now: a meeting, ad hoc (Teams shows
        /// it a meeting's controls but Notes).
        #[qproperty(bool, call_adhoc_meeting)]
        /// The meeting is a Meet now (its meetingType MeetNow): Teams'
        /// ad hoc meeting, so its stage asks you to invite people and it
        /// opens with the invite dialog (or People) on landing.
        #[qproperty(bool, call_meet_now)]
        /// The call is a group call, not a meeting: a 1:1 call someone was
        /// invited into (Teams' People pane then says "Currently in this
        /// call" and lists "People added to the chat").
        #[qproperty(bool, call_group)]
        /// People invited into the call from the People pane who are still
        /// being rung: [{id, name}] (Teams' "Calling...").
        #[qproperty(QString, call_invites_json)]
        /// Held in a meeting's lobby (call_state "lobby"): someone is in
        /// the meeting, so Teams says they'll let you in shortly.
        #[qproperty(bool, call_lobby_presenter)]
        /// What attendees may not do (bits: mic 1, camera 2, chat 4).
        #[qproperty(i32, call_attendee_restrictions)]
        /// The call is Teams' test call (Settings > Devices > Make a test
        /// call): the Echo bot's group call.
        #[qproperty(bool, call_test)]
        /// The computer's sound is shared (Include sound).
        #[qproperty(bool, call_share_sound)]
        /// Presenting (presenting.rs): our presenter mode, Add background,
        /// Optimize, and give / take control's state.
        #[qproperty(QString, call_presenting_json)]
        /// Content-sharing sessions (content_share.rs): Whiteboard,
        /// PowerPoint Live, Excel Live, Annotate — ours and others'.
        #[qproperty(QString, call_content_json)]
        /// The test call's report once it ends (Teams' Post EchoBot
        /// Calling Screen): [{kind, title, problems}] for Microphone,
        /// Speaker, Camera and Network; empty while it runs.
        #[qproperty(QString, call_test_report)]
        /// Teams' bar shows its AI indicator in this meeting.
        #[qproperty(bool, call_ai_indicator)]
        /// AI is available in the meeting (copilotMode Enabled).
        #[qproperty(bool, call_ai_available)]
        /// The meeting's Copilot runs without a saved transcript (Allow
        /// Copilot "Only during the meeting": copilotMode "Enabled").
        #[qproperty(bool, call_copilot_only)]
        /// Copilot runs in the meeting (the recorder's `copilot`
        /// processing mode is active).
        #[qproperty(bool, call_copilot_running)]
        /// The meeting's Facilitator is enabled.
        #[qproperty(bool, call_ai_facilitator)]
        /// Facilitator may speak (More ▸ Facilitator ▸ Enable voice).
        #[qproperty(bool, call_ai_facilitator_voice)]
        /// Everyone can present in the meeting (Teams then shows the
        /// meeting timer).
        #[qproperty(bool, call_everyone_presents)]
        /// The meeting's transcript (or Copilot's) runs: AI is on.
        #[qproperty(bool, call_ai_on)]
        /// Teams' recording indicator: "Transcribing", "Recording",
        /// "RecordingAndTranscribing" or "" (nothing runs).
        #[qproperty(QString, call_recording_state)]
        /// Its tooltip ("Transcription started by …").
        #[qproperty(QString, call_recording_tip)]
        /// What the call recorder waits to start once the meeting goes
        /// live (an auto-recorded event's green room): "RecordingAndTranscript",
        /// "Recording", "Transcript" or "".
        #[qproperty(QString, call_recording_waiting)]
        /// Teams' recording notice: {key, title, text (HTML)} while a
        /// recording or transcript runs ("" otherwise); a new key shows it
        /// again (another start).
        #[qproperty(QString, call_recording_notice)]
        /// The meeting needs our agreement to be recorded and we haven't
        /// given it (Teams' consentRequiredAndNotGiven): the mic, camera
        /// and sharing stay off until we agree.
        #[qproperty(bool, call_recording_consent_required)]
        /// The meeting asks participants to agree to recording (Teams asks
        /// whoever starts it "First we'll need everyone to agree").
        #[qproperty(bool, call_recording_consent_enabled)]
        /// Teams' Meeting info pane: {title, hours, schedule, location,
        /// body (HTML), canCopy}, or "" before it's loaded.
        #[qproperty(QString, call_meeting_info_json)]
        /// Teams' phone audio for the meeting: {available, dialIn,
        /// dialOut, dial: {toll, tollFree, conferenceText, localNumbersUrl,
        /// tollAria, …} or null, state: "" | "connecting" | "connected" |
        /// "failed", number (as shown), error (Teams' message)}.
        #[qproperty(QString, call_phone_json)]
        /// Teams' Interpreter in the meeting (calling::ai_interpreter):
        /// {available, on, forAll, groups: [{id, label}], myGroup,
        /// myLanguage, language, voice, balance, interpreter (sources in
        /// our group), busy, error}.
        #[qproperty(QString, call_interpreter_json)]
        /// A town hall or webinar (calling::live_event): {townHall,
        /// webinar, staging, phase, seq, attendeeView, qna, reactions,
        /// busy ("" | "starting" | "ending"), failed ("" | "start" | "end")},
        /// or "" for other calls.
        #[qproperty(QString, call_event_json)]
        /// Watching a town hall as its attendee (calling::live_stream):
        /// {lobby (the event hasn't started), url (OST's loopback address
        /// for the stream, "" until offered), player (Teams' player type)},
        /// or "" when the call isn't a stream.
        #[qproperty(QString, call_stream_json)]
        /// The pre-join window's Phone audio for the meeting being joined:
        /// {checked (Teams' "Checking for dial-in info…" until true),
        /// available}.
        #[qproperty(QString, prejoin_phone_json)]
        /// The call this account is in on another device that every window's
        /// banner offers ("You're in <title> on another device. Want to join
        /// on this one?"): api::active_calls::UserCall as JSON ({id, thread,
        /// message, participants, organizer, tenant, joined}), "" for none.
        #[qproperty(QString, other_device_call_json)]
        /// The pre-join window's town hall facts once its call is preheated
        /// ({joinAs: "Organizer" | "Presenter"}, "" otherwise): Teams'
        /// split Join now ("Join as Organizer" / "Preview as Attendee") for
        /// a town hall's organizers and presenters.
        #[qproperty(QString, prejoin_event_json)]
        /// The meeting the pre-join's preheated call joined, from its
        /// details ({title, start, end}; "" until known): what Teams'
        /// pre-join shows for a meeting opened from a link.
        #[qproperty(QString, prejoin_info_json)]
        /// The meeting's notes link the call shares (its
        /// collabResources.notes meeting state), "" until someone made them.
        #[qproperty(QString, call_notes_url)]
        /// Why the service ended the last call when Teams shows a screen
        /// for it: "deniedFromLobby", "notAdmittedForLongTime", "removed"
        /// or "".
        #[qproperty(QString, call_end_reason)]
        /// The meeting's options as Teams' Controls menu reads them:
        /// {options: [...] (name, type, values, currentValue, isDisabled),
        /// error} or "" before they load.
        #[qproperty(QString, call_controls_json)]
        /// Settings ▸ Privacy ▸ Diagnostic data viewer: {enabled,
        /// connectionString, state, connectedAt, events} (api::ddv).
        #[qproperty(QString, ddv_json)]
        /// Voice isolation: {profile (a voice profile is loaded), on, mode
        /// ("Pns" or "Auto"), ready (its model loaded: until then calls get
        /// standard noise suppression)}.
        #[qproperty(QString, voice_isolation_json)]
        /// Teams' Transcript pane: [{id, kind (speech, started,
        /// stopped), userId, name, text, atMs}], oldest first.
        #[qproperty(QString, call_transcript_json)]
        /// Live captions: [{id, userId, name, text, rawText?, isFinal,
        /// atMs}], newest last (partials replaced as they're refined).
        #[qproperty(QString, call_captions_json)]
        /// You turned live captions on (the caption window shows).
        #[qproperty(bool, call_captions_on)]
        /// Call health's values: {values: {data-tid: {value, enabled}}}
        /// (call_health_refresh fills it).
        #[qproperty(QString, call_health_json)]
        /// The meeting timer (More ▸ Timer): {adhoc: Teams' timer object
        /// (remainingDuration as of lastEditMs), lastEditMs, totalMs,
        /// skewMs, sequence, live (it came in a live update), facilitator}.
        #[qproperty(QString, call_timer_json)]
        /// Real-time text is on in this call (Language and speech ▸ Turn
        /// on RTT for this call, or someone's words arrived): the captions
        /// window shows with its typing box.
        #[qproperty(bool, call_rtt_on)]
        /// You turned RTT on (its card says "enabled by you").
        #[qproperty(bool, call_rtt_initiator)]
        /// The privacy statement RTT's card links (the tenant's, else
        /// Microsoft's).
        #[qproperty(QString, call_privacy_url)]
        /// The meeting's spoken language for its captions ("en-us").
        #[qproperty(QString, call_captions_language)]
        /// Teams' calling accessibility settings (the callAccessibility
        /// user property): {startCaptionsAutomatically,
        /// profanityFilterEnabled, …}.
        #[qproperty(QString, call_accessibility_json)]
        /// More ▸ Settings ▸ Mute notifications: no message notifications
        /// for the rest of this call (calls and meetings still ring).
        #[qproperty(bool, call_notifications_muted)]
        /// More ▸ Settings ▸ Don't show chat bubbles (for this call).
        #[qproperty(bool, call_chat_bubbles_suppressed)]
        /// Bumped when the meeting is locked or unlocked while we're in it
        /// (Teams' "This meeting is locked." / "unlocked." notice).
        #[qproperty(i32, call_lock_notices)]
        /// Who presents their screen in the meeting (empty: nobody).
        #[qproperty(QString, call_share_mri)]
        /// Who waits in the meeting's lobby: [{id, name}].
        #[qproperty(QString, call_lobby_json)]
        /// The meeting's chat thread (for the call window's Chat pane).
        #[qproperty(QString, call_thread_id)]
        #[qproperty(bool, call_muted)]
        #[qproperty(bool, call_held)]
        #[qproperty(bool, call_held_by_peer)]
        /// A second call ringing while we're in a call (Teams' call waiting
        /// toast): {"name", "id", "video"}, or empty.
        #[qproperty(QString, call_waiting_json)]
        /// The frame a 1:1 call shows the other person's camera from: empty
        /// for "remote" (peer to peer), a receive slot's once the call runs
        /// on Teams' mixer (after a hold, TASK-0504).
        #[qproperty(QString, call_remote_frame)]
        /// The call is end-to-end encrypted (Teams' E2EE 1:1 call).
        #[qproperty(bool, call_e2ee)]
        /// Teams' end-to-end encryption verification numbers for the call
        /// (five 4-digit groups, space-separated; empty when not E2EE).
        #[qproperty(QString, call_e2ee_numbers)]
        /// The pickup code of the call you just parked ("" when none).
        #[qproperty(QString, call_park_code)]
        /// The next "connected" is the same call carried on (a transfer,
        /// merge or park retrieve replaced it without closing the window),
        /// so the call clock keeps running instead of restarting.
        #[qproperty(bool, call_continues)]
        /// The call is Teams' voicemail greeting call (Record a greeting):
        /// titled Voicemail, no Chat, People, hold, transfer or park.
        #[qproperty(bool, call_voicemail)]
        /// The call is Teams' test call to your intelligent call delegation
        /// (titled "Test call with your Call Delegation"; Mic, More, Leave).
        #[qproperty(bool, call_attendant_test)]
        /// Teams' isCallParkAvailable for you (park policy and Enterprise
        /// Voice), read as a call connects.
        #[qproperty(bool, call_can_park)]
        /// The consult call ({state, mri, name}: calling, connected,
        /// transferring, merging), or "".
        #[qproperty(QString, call_consult_json)]
        #[qproperty(bool, call_can_dtmf)]
        /// We can share our screen in this call, and whether we are.
        #[qproperty(bool, call_can_share)]
        #[qproperty(bool, call_sharing)]
        #[qproperty(bool, call_hand_raised)]
        #[qproperty(QString, call_options_url)]
        #[qproperty(QString, call_chat_url)]
        /// The meeting's link to share (Teams' Share invite), once joined.
        #[qproperty(QString, call_invite_url)]
        #[qproperty(bool, call_has_audio)]
        /// Room mode: the stage layout the call window shows ("gallery",
        /// "speaker", "focus") and whether content is on its stage, for a
        /// room remote (Teams Rooms' RemoteControllerCallState).
        #[qproperty(QString, room_remote_layout)]
        /// The Room Remote pane (Control Room System) as JSON: {view
        /// ("loading", "remote", "error", "left"), error, roomName, caps,
        /// state}.
        #[qproperty(QString, room_remote_json)]
        #[qproperty(bool, room_remote_content)]
        /// The 1:1 header's call button is Video call (the last call placed
        /// from it was one; Teams' mruChatHeaderCallOption).
        #[qproperty(bool, header_call_video)]
        /// The call's chat members, with presence (People pane: "People
        /// added to the chat").
        #[qproperty(QString, call_chat_members_json)]
        /// The meeting's lobby chat thread (Teams' organizers messaging
        /// people in the lobby), once opened; "" otherwise.
        #[qproperty(QString, call_lobby_thread)]
        /// The breakout rooms this meeting assigns us: [{name, open,
        /// join_url, auto_move, move_jitter_ms}] ("" before any).
        #[qproperty(QString, call_breakout_json)]
        /// The meeting's breakout rooms as their organizer manages them:
        /// {rooms: [{name, thread, join_url, open, participants: [{mri,
        /// role}]}], settings: {allow_select, room_duration, allow_return,
        /// auto_move}, loaded} ("" before any).
        #[qproperty(QString, call_breakout_rooms_json)]
        /// A meeting chat's Breakout Rooms tab (before the meeting): the
        /// same as call_breakout_rooms_json, with its `thread`, `busy`
        /// and `error`.
        #[qproperty(QString, meeting_breakout_json)]
        /// The meeting's rooms from the call (its organizer's view):
        /// [{name, thread, join_url, open, invitees, auto_move,
        /// allow_return}] ("" before any).
        #[qproperty(QString, call_breakout_all_json)]
        /// The breakout room this call is: {closed, allow_return,
        /// main_join_url, move_jitter_ms} ("" in a main meeting).
        #[qproperty(QString, call_breakout_room_json)]
        /// The main meeting on hold while you're in one of its breakout
        /// rooms as its organizer: {title, url, since} ("" when none).
        #[qproperty(QString, call_held_meeting_json)]
        type CallBackend = super::CallRust;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        /// A track of the recorder's music library, cached; music_ready
        /// (url, local file URL or "") follows.
        #[qinvokable]
        fn fetch_music(self: Pin<&mut CallBackend>, url: &QString);
        /// Teams' background catalog ([{id, name, animated, thumb}]) as
        /// loaded; when it isn't yet, loading starts and
        /// video_backgrounds_ready follows.
        #[qinvokable]
        fn video_backgrounds(self: Pin<&mut CallBackend>) -> QString;
        /// Your own backgrounds ([{id, thumb (file URL)}], oldest first).
        #[qinvokable]
        fn video_uploads(self: Pin<&mut CallBackend>) -> QString;
        /// Teams' Add new: keep the picture at `url` (a decoded file URL or
        /// a path) as one of your backgrounds, on a worker (decoding and
        /// scaling a large picture takes a while); `eventsReply(tag, …)`
        /// answers {id} or {error: Teams' message}.
        #[qinvokable]
        fn add_video_background(self: Pin<&mut CallBackend>, url: &QString, tag: &QString);
        /// Remove one of your backgrounds.
        #[qinvokable]
        fn remove_video_background(self: Pin<&mut CallBackend>, id: &QString) -> bool;
        /// Teams' Filters from its Custom Filters app: {url, filters: [{id,
        /// name, category, thumb}]}, empty until loaded (video_filters_ready
        /// follows the first call).
        #[qinvokable]
        fn video_filters(self: Pin<&mut CallBackend>) -> QString;
        /// The filter app is ready (or stopped): camera frames go to it.
        #[qinvokable]
        fn set_video_filter_active(self: Pin<&mut CallBackend>, on: bool);
        /// Where the filter app's page gets camera frames (a localhost
        /// WebSocket with a secret path), for its page of `origin` (the
        /// only one the server takes).
        #[qinvokable]
        fn video_filter_socket(self: Pin<&mut CallBackend>, origin: &QString) -> QString;
        /// Microsoft's Avatars app (Teams' avatarAppId) from its definition:
        /// {appId, url (videoAppContentUrl), studio (the Avatar builder
        /// tab's address), name}, empty until loaded (avatars_app_ready
        /// follows the first call).
        #[qinvokable]
        fn avatars_app(self: Pin<&mut CallBackend>) -> QString;
        /// Where the Avatars app's host page asks for and hands back
        /// frames (a localhost WebSocket with a secret path).
        #[qinvokable]
        fn avatar_socket(self: Pin<&mut CallBackend>) -> QString;
        /// Your avatar is the camera (Teams' avatar mode with an avatar
        /// applied) or not; a camera that is on switches over.
        #[qinvokable]
        fn set_avatar_camera(self: Pin<&mut CallBackend>, on: bool);
        #[qinvokable]
        fn avatar_camera(self: &CallBackend) -> bool;
        /// Muted: the avatar's lip sync rests.
        #[qinvokable]
        fn set_avatar_muted(self: Pin<&mut CallBackend>, on: bool);
        /// Whether the Avatars app has drawn a frame lately.
        #[qinvokable]
        fn avatar_drawing(self: &CallBackend) -> bool;
        /// Ring (or stop ringing) for an incoming call.
        #[qinvokable]
        fn set_ringer(self: Pin<&mut CallBackend>, on: bool);
        /// Pre-join: show your camera as the "self" preview, or stop.
        /// False when the camera can't be opened.
        #[qinvokable]
        fn set_camera_preview(self: Pin<&mut CallBackend>, on: bool) -> bool;
        /// Whether that preview still runs (false once its camera stopped
        /// by itself: unplugged, or its stream failed).
        #[qinvokable]
        fn camera_preview_running(self: &CallBackend) -> bool;
        /// The cameras: JSON {devices: [{path, name}], current: path (the
        /// chosen camera, else the first), opens: path (the camera that
        /// opens: "" while the chosen one is missing)}.
        #[qinvokable]
        fn video_devices(self: Pin<&mut CallBackend>) -> QString;
        /// Use this camera (a V4L2 path), switching a running call's camera
        /// to it at once.
        #[qinvokable]
        fn set_camera_device(self: Pin<&mut CallBackend>, path: &QString);
        /// Teams' Noise suppression switch (Mic ▾): on or off, kept.
        #[qinvokable]
        fn set_noise_suppression(self: Pin<&mut CallBackend>, on: bool);
        /// Teams' High fidelity music mode ("musicMode") and its "Enable
        /// echo cancellation" ("musicModeEcho"): saved and applied to the
        /// call's audio at once.
        #[qinvokable]
        fn set_music_mode(self: Pin<&mut CallBackend>, on: bool, echo_cancellation: bool);
        /// Teams' Spatial audio (Settings ▸ Devices): whether the speaker
        /// can play it (stereo, not Bluetooth; Teams' isSpatialCapable).
        #[qinvokable]
        fn spatial_audio_capable(self: &CallBackend) -> bool;
        /// The call window's spatial audio state: whether it applies now
        /// (layout, call type, people) and the tiles' centres on the stage
        /// as [{id: mri, x, y}] in percent (Teams'
        /// updateSpatialAudioParticipantsPosition).
        #[qinvokable]
        fn set_spatial_state(self: Pin<&mut CallBackend>, valid: bool, positions: &QString);
        /// Teams' "Automatically adjust camera controls" as the camera is
        /// set now: "true", "false", or "" (it has no automatic controls).
        #[qinvokable]
        fn camera_auto_controls(self: &CallBackend, path: &QString) -> QString;
        /// Put the camera's automatic controls on or off (kept on this
        /// device as Teams' automaticCameraSettingsSelected).
        #[qinvokable]
        fn set_camera_auto_controls(self: Pin<&mut CallBackend>, path: &QString, on: bool) -> bool;
        /// The camera's own controls (OST's camera settings), as JSON.
        #[qinvokable]
        fn camera_controls_json(self: &CallBackend, path: &QString) -> QString;
        #[qinvokable]
        fn set_camera_control(self: &CallBackend, path: &QString, id: i64, value: i64) -> bool;
        #[qinvokable]
        fn reset_camera_controls(self: &CallBackend, path: &QString);
        /// Microphones and speakers: {"inputs": [...], "outputs": [...]}.
        #[qinvokable]
        fn audio_devices(self: Pin<&mut CallBackend>) -> QString;
        /// The call's speaker volume, 0-100 (Teams' in-call slider).
        #[qinvokable]
        fn speaker_volume(self: Pin<&mut CallBackend>) -> i32;
        #[qinvokable]
        fn set_speaker_volume(self: Pin<&mut CallBackend>, volume: i32);
        /// The microphone's current level, 0-100 (Teams' in-call meter).
        #[qinvokable]
        fn mic_level(self: Pin<&mut CallBackend>) -> i32;
        /// "Test mic and speaker"'s speaker step: loop Teams' test sound on
        /// the chosen speaker (fetched from Teams' CDN once), or stop it.
        #[qinvokable]
        fn audio_test_tone(self: Pin<&mut CallBackend>, on: bool);
        /// Its microphone step: play back what you say once you pause, or
        /// stop.
        #[qinvokable]
        fn audio_test_monitor(self: Pin<&mut CallBackend>, on: bool);
        /// The pre-join's microphone flyout: keep the microphone open for
        /// its level meter (nothing played), or let it go.
        #[qinvokable]
        fn audio_test_meter(self: Pin<&mut CallBackend>, on: bool);
        /// Settings ▸ Recognition: your profiles and consent, into
        /// recognition_json.
        #[qinvokable]
        fn load_recognition(self: Pin<&mut CallBackend>);
        /// Recognition's voice "Start voice capture" (on) and "Opt out" (off).
        #[qinvokable]
        fn recognition_passive_voice(self: Pin<&mut CallBackend>, on: bool);
        /// Recognition's face "Opt out": remove the face profile.
        #[qinvokable]
        fn recognition_remove_face(self: Pin<&mut CallBackend>);
        /// Recognition's voice "Opt out" with a profile made by hand: remove
        /// the voice profile.
        #[qinvokable]
        fn recognition_remove_voice(self: Pin<&mut CallBackend>);
        /// Recognition's Export ("voice" or "face"): the zip into Downloads.
        #[qinvokable]
        fn recognition_export(self: Pin<&mut CallBackend>, kind: &QString);
        /// The face capture's photo (a JPEG file) for `pose`: signed and,
        /// when accepted, stored as your face profile; the outcome comes
        /// as face_capture_result ("Success" or Teams' reason).
        #[qinvokable]
        fn face_capture_submit(self: Pin<&mut CallBackend>, path: &QString, pose: &QString);
        /// The face capture was cancelled: drop its photos.
        #[qinvokable]
        fn face_capture_cancel(self: Pin<&mut CallBackend>);
        /// Start recording your voice (16 kHz mono) from `mic` ("" for the
        /// call microphone). Whether it started.
        #[qinvokable]
        fn voice_capture_start(self: Pin<&mut CallBackend>, mic: &QString) -> bool;
        /// End the recording: signed and, when accepted, stored as your
        /// voice profile; the outcome comes as voice_capture_result
        /// ("COMPLETE" or Teams' error code).
        #[qinvokable]
        fn voice_capture_end(self: Pin<&mut CallBackend>);
        /// Drop the recording.
        #[qinvokable]
        fn voice_capture_cancel(self: Pin<&mut CallBackend>);
        /// Enroll from a 16 kHz mono WAV file instead of the microphone
        /// (the Recognition harness).
        #[qinvokable]
        fn voice_capture_file(self: Pin<&mut CallBackend>, path: &QString);
        /// A fetch_music finished.
        #[qsignal]
        fn music_ready(self: Pin<&mut CallBackend>, url: QString, path: QString);
        /// Teams' background catalog loaded (video_backgrounds).
        #[qsignal]
        fn video_backgrounds_ready(self: Pin<&mut CallBackend>);
        /// The Custom Filters app's definition loaded (video_filters).
        #[qsignal]
        fn video_filters_ready(self: Pin<&mut CallBackend>);
        /// The Avatars app's definition loaded (avatars_app).
        #[qsignal]
        fn avatars_app_ready(self: Pin<&mut CallBackend>);
        #[qsignal]
        fn face_capture_result(self: Pin<&mut CallBackend>, result: QString);
        #[qsignal]
        fn voice_capture_result(self: Pin<&mut CallBackend>, result: QString);

    }

    impl cxx_qt::Threading for CallBackend {}
    impl cxx_qt::Constructor<()> for CallBackend {}
}

use super::*;

domain::domain_slot!(CALL, qobject::CallBackend);

// Plain accessors for code outside the domain (Qt thread).
pub(crate) fn call_state() -> QString {
    CALL.with(|o| o.call_state().clone()).unwrap_or_default()
}
pub(crate) fn set_call_state(v: QString) {
    CALL.with(|o| o.set_call_state(v));
}
pub(crate) fn call_peer() -> QString {
    CALL.with(|o| o.call_peer().clone()).unwrap_or_default()
}
pub(crate) fn set_call_peer(v: QString) {
    CALL.with(|o| o.set_call_peer(v));
}
pub(crate) fn call_peer_id() -> QString {
    CALL.with(|o| o.call_peer_id().clone()).unwrap_or_default()
}
pub(crate) fn set_call_peer_id(v: QString) {
    CALL.with(|o| o.set_call_peer_id(v));
}
pub(crate) fn set_call_video_offered(v: bool) {
    CALL.with(|o| o.set_call_video_offered(v));
}
pub(crate) fn call_can_video() -> bool {
    CALL.with(|o| o.call_can_video().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_can_video(v: bool) {
    CALL.with(|o| o.set_call_can_video(v));
}
pub(crate) fn call_camera_on() -> bool {
    CALL.with(|o| o.call_camera_on().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_camera_on(v: bool) {
    CALL.with(|o| o.set_call_camera_on(v));
}
pub(crate) fn call_meeting() -> bool {
    CALL.with(|o| o.call_meeting().clone()).unwrap_or_default()
}
pub(crate) fn set_call_meeting(v: bool) {
    CALL.with(|o| o.set_call_meeting(v));
}
pub(crate) fn set_call_roster_json(v: QString) {
    CALL.with(|o| o.set_call_roster_json(v));
}
pub(crate) fn call_video_json() -> QString {
    CALL.with(|o| o.call_video_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_video_json(v: QString) {
    CALL.with(|o| o.set_call_video_json(v));
}
pub(crate) fn call_speaker_mri() -> QString {
    CALL.with(|o| o.call_speaker_mri().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_speaker_mri(v: QString) {
    CALL.with(|o| o.set_call_speaker_mri(v));
}
pub(crate) fn call_speaking_json() -> QString {
    CALL.with(|o| o.call_speaking_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_speaking_json(v: QString) {
    CALL.with(|o| o.set_call_speaking_json(v));
}
pub(crate) fn set_call_signing_json(v: QString) {
    CALL.with(|o| o.set_call_signing_json(v));
}
pub(crate) fn call_muted_by_meeting() -> bool {
    CALL.with(|o| o.call_muted_by_meeting().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_muted_by_meeting(v: bool) {
    CALL.with(|o| o.set_call_muted_by_meeting(v));
}
pub(crate) fn set_call_speaking_while_muted(v: bool) {
    CALL.with(|o| o.set_call_speaking_while_muted(v));
}
pub(crate) fn set_chat_live_roster_json(v: QString) {
    CALL.with(|o| o.set_chat_live_roster_json(v));
}
pub(crate) fn call_muted_remotely() -> i32 {
    CALL.with(|o| o.call_muted_remotely().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_muted_remotely(v: i32) {
    CALL.with(|o| o.set_call_muted_remotely(v));
}
pub(crate) fn call_network_strength() -> QString {
    CALL.with(|o| o.call_network_strength().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_network_strength(v: QString) {
    CALL.with(|o| o.set_call_network_strength(v));
}
pub(crate) fn call_meeting_locked() -> bool {
    CALL.with(|o| o.call_meeting_locked().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_meeting_locked(v: bool) {
    CALL.with(|o| o.set_call_meeting_locked(v));
}
pub(crate) fn call_scheduled() -> bool {
    CALL.with(|o| o.call_scheduled().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_scheduled(v: bool) {
    CALL.with(|o| o.set_call_scheduled(v));
}
pub(crate) fn call_adhoc_meeting() -> bool {
    CALL.with(|o| o.call_adhoc_meeting().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_adhoc_meeting(v: bool) {
    CALL.with(|o| o.set_call_adhoc_meeting(v));
}
pub(crate) fn call_meet_now() -> bool {
    CALL.with(|o| o.call_meet_now().clone()).unwrap_or_default()
}
pub(crate) fn set_call_meet_now(v: bool) {
    CALL.with(|o| o.set_call_meet_now(v));
}
pub(crate) fn call_group() -> bool {
    CALL.with(|o| o.call_group().clone()).unwrap_or_default()
}
pub(crate) fn set_call_group(v: bool) {
    CALL.with(|o| o.set_call_group(v));
}
pub(crate) fn call_invites_json() -> QString {
    CALL.with(|o| o.call_invites_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_invites_json(v: QString) {
    CALL.with(|o| o.set_call_invites_json(v));
}
pub(crate) fn set_call_lobby_presenter(v: bool) {
    CALL.with(|o| o.set_call_lobby_presenter(v));
}
pub(crate) fn call_attendee_restrictions() -> i32 {
    CALL.with(|o| o.call_attendee_restrictions().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_attendee_restrictions(v: i32) {
    CALL.with(|o| o.set_call_attendee_restrictions(v));
}
pub(crate) fn call_test() -> bool {
    CALL.with(|o| o.call_test().clone()).unwrap_or_default()
}
pub(crate) fn set_call_test(v: bool) {
    CALL.with(|o| o.set_call_test(v));
}
pub(crate) fn set_call_share_sound(v: bool) {
    CALL.with(|o| o.set_call_share_sound(v));
}
pub(crate) fn call_presenting_json() -> QString {
    CALL.with(|o| o.call_presenting_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_presenting_json(v: QString) {
    CALL.with(|o| o.set_call_presenting_json(v));
}
pub(crate) fn call_content_json() -> QString {
    CALL.with(|o| o.call_content_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_content_json(v: QString) {
    CALL.with(|o| o.set_call_content_json(v));
}
pub(crate) fn call_test_report() -> QString {
    CALL.with(|o| o.call_test_report().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_test_report(v: QString) {
    CALL.with(|o| o.set_call_test_report(v));
}
pub(crate) fn set_call_ai_indicator(v: bool) {
    CALL.with(|o| o.set_call_ai_indicator(v));
}
pub(crate) fn call_ai_available() -> bool {
    CALL.with(|o| o.call_ai_available().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_ai_available(v: bool) {
    CALL.with(|o| o.set_call_ai_available(v));
}
pub(crate) fn call_copilot_only() -> bool {
    CALL.with(|o| o.call_copilot_only().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_copilot_only(v: bool) {
    CALL.with(|o| o.set_call_copilot_only(v));
}
pub(crate) fn call_copilot_running() -> bool {
    CALL.with(|o| o.call_copilot_running().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_copilot_running(v: bool) {
    CALL.with(|o| o.set_call_copilot_running(v));
}
pub(crate) fn call_ai_facilitator() -> bool {
    CALL.with(|o| o.call_ai_facilitator().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_ai_facilitator(v: bool) {
    CALL.with(|o| o.set_call_ai_facilitator(v));
}
pub(crate) fn call_ai_facilitator_voice() -> bool {
    CALL.with(|o| o.call_ai_facilitator_voice().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_ai_facilitator_voice(v: bool) {
    CALL.with(|o| o.set_call_ai_facilitator_voice(v));
}
pub(crate) fn call_everyone_presents() -> bool {
    CALL.with(|o| o.call_everyone_presents().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_everyone_presents(v: bool) {
    CALL.with(|o| o.set_call_everyone_presents(v));
}
pub(crate) fn call_ai_on() -> bool {
    CALL.with(|o| o.call_ai_on().clone()).unwrap_or_default()
}
pub(crate) fn set_call_ai_on(v: bool) {
    CALL.with(|o| o.set_call_ai_on(v));
}
pub(crate) fn call_recording_state() -> QString {
    CALL.with(|o| o.call_recording_state().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_recording_state(v: QString) {
    CALL.with(|o| o.set_call_recording_state(v));
}
pub(crate) fn call_recording_tip() -> QString {
    CALL.with(|o| o.call_recording_tip().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_recording_tip(v: QString) {
    CALL.with(|o| o.set_call_recording_tip(v));
}
pub(crate) fn call_recording_waiting() -> QString {
    CALL.with(|o| o.call_recording_waiting().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_recording_waiting(v: QString) {
    CALL.with(|o| o.set_call_recording_waiting(v));
}
pub(crate) fn call_recording_notice() -> QString {
    CALL.with(|o| o.call_recording_notice().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_recording_notice(v: QString) {
    CALL.with(|o| o.set_call_recording_notice(v));
}
pub(crate) fn call_recording_consent_required() -> bool {
    CALL.with(|o| o.call_recording_consent_required().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_recording_consent_required(v: bool) {
    CALL.with(|o| o.set_call_recording_consent_required(v));
}
pub(crate) fn call_recording_consent_enabled() -> bool {
    CALL.with(|o| o.call_recording_consent_enabled().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_recording_consent_enabled(v: bool) {
    CALL.with(|o| o.set_call_recording_consent_enabled(v));
}
pub(crate) fn set_call_meeting_info_json(v: QString) {
    CALL.with(|o| o.set_call_meeting_info_json(v));
}
pub(crate) fn call_phone_json() -> QString {
    CALL.with(|o| o.call_phone_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_phone_json(v: QString) {
    CALL.with(|o| o.set_call_phone_json(v));
}
pub(crate) fn set_call_interpreter_json(v: QString) {
    CALL.with(|o| o.set_call_interpreter_json(v));
}
pub(crate) fn set_call_event_json(v: QString) {
    CALL.with(|o| o.set_call_event_json(v));
}
pub(crate) fn call_stream_json() -> QString {
    CALL.with(|o| o.call_stream_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_stream_json(v: QString) {
    CALL.with(|o| o.set_call_stream_json(v));
}
pub(crate) fn set_prejoin_phone_json(v: QString) {
    CALL.with(|o| o.set_prejoin_phone_json(v));
}
pub(crate) fn other_device_call_json() -> QString {
    CALL.with(|o| o.other_device_call_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_other_device_call_json(v: QString) {
    CALL.with(|o| o.set_other_device_call_json(v));
}
pub(crate) fn set_prejoin_event_json(v: QString) {
    CALL.with(|o| o.set_prejoin_event_json(v));
}
pub(crate) fn set_prejoin_info_json(v: QString) {
    CALL.with(|o| o.set_prejoin_info_json(v));
}
pub(crate) fn set_call_notes_url(v: QString) {
    CALL.with(|o| o.set_call_notes_url(v));
}
pub(crate) fn set_call_end_reason(v: QString) {
    CALL.with(|o| o.set_call_end_reason(v));
}
pub(crate) fn set_call_controls_json(v: QString) {
    CALL.with(|o| o.set_call_controls_json(v));
}
pub(crate) fn set_ddv_json(v: QString) {
    CALL.with(|o| o.set_ddv_json(v));
}
pub(crate) fn set_voice_isolation_json(v: QString) {
    CALL.with(|o| o.set_voice_isolation_json(v));
}
pub(crate) fn call_transcript_json() -> QString {
    CALL.with(|o| o.call_transcript_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_transcript_json(v: QString) {
    CALL.with(|o| o.set_call_transcript_json(v));
}
pub(crate) fn call_captions_json() -> QString {
    CALL.with(|o| o.call_captions_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_captions_json(v: QString) {
    CALL.with(|o| o.set_call_captions_json(v));
}
pub(crate) fn call_captions_on() -> bool {
    CALL.with(|o| o.call_captions_on().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_captions_on(v: bool) {
    CALL.with(|o| o.set_call_captions_on(v));
}
pub(crate) fn call_health_json() -> QString {
    CALL.with(|o| o.call_health_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_health_json(v: QString) {
    CALL.with(|o| o.set_call_health_json(v));
}
pub(crate) fn call_timer_json() -> QString {
    CALL.with(|o| o.call_timer_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_timer_json(v: QString) {
    CALL.with(|o| o.set_call_timer_json(v));
}
pub(crate) fn call_rtt_on() -> bool {
    CALL.with(|o| o.call_rtt_on().clone()).unwrap_or_default()
}
pub(crate) fn set_call_rtt_on(v: bool) {
    CALL.with(|o| o.set_call_rtt_on(v));
}
pub(crate) fn set_call_rtt_initiator(v: bool) {
    CALL.with(|o| o.set_call_rtt_initiator(v));
}
pub(crate) fn call_privacy_url() -> QString {
    CALL.with(|o| o.call_privacy_url().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_privacy_url(v: QString) {
    CALL.with(|o| o.set_call_privacy_url(v));
}
pub(crate) fn call_captions_language() -> QString {
    CALL.with(|o| o.call_captions_language().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_captions_language(v: QString) {
    CALL.with(|o| o.set_call_captions_language(v));
}
pub(crate) fn set_call_accessibility_json(v: QString) {
    CALL.with(|o| o.set_call_accessibility_json(v));
}
pub(crate) fn call_notifications_muted() -> bool {
    CALL.with(|o| o.call_notifications_muted().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_notifications_muted(v: bool) {
    CALL.with(|o| o.set_call_notifications_muted(v));
}
pub(crate) fn call_chat_bubbles_suppressed() -> bool {
    CALL.with(|o| o.call_chat_bubbles_suppressed().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_chat_bubbles_suppressed(v: bool) {
    CALL.with(|o| o.set_call_chat_bubbles_suppressed(v));
}
pub(crate) fn call_lock_notices() -> i32 {
    CALL.with(|o| o.call_lock_notices().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_lock_notices(v: i32) {
    CALL.with(|o| o.set_call_lock_notices(v));
}
pub(crate) fn call_share_mri() -> QString {
    CALL.with(|o| o.call_share_mri().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_share_mri(v: QString) {
    CALL.with(|o| o.set_call_share_mri(v));
}
pub(crate) fn call_lobby_json() -> QString {
    CALL.with(|o| o.call_lobby_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_lobby_json(v: QString) {
    CALL.with(|o| o.set_call_lobby_json(v));
}
pub(crate) fn call_thread_id() -> QString {
    CALL.with(|o| o.call_thread_id().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_thread_id(v: QString) {
    CALL.with(|o| o.set_call_thread_id(v));
}
pub(crate) fn call_muted() -> bool {
    CALL.with(|o| o.call_muted().clone()).unwrap_or_default()
}
pub(crate) fn set_call_muted(v: bool) {
    CALL.with(|o| o.set_call_muted(v));
}
pub(crate) fn call_held() -> bool {
    CALL.with(|o| o.call_held().clone()).unwrap_or_default()
}
pub(crate) fn set_call_held(v: bool) {
    CALL.with(|o| o.set_call_held(v));
}
pub(crate) fn call_held_by_peer() -> bool {
    CALL.with(|o| o.call_held_by_peer().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_held_by_peer(v: bool) {
    CALL.with(|o| o.set_call_held_by_peer(v));
}
pub(crate) fn set_call_waiting_json(v: QString) {
    CALL.with(|o| o.set_call_waiting_json(v));
}
pub(crate) fn call_remote_frame() -> QString {
    CALL.with(|o| o.call_remote_frame().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_remote_frame(v: QString) {
    CALL.with(|o| o.set_call_remote_frame(v));
}
pub(crate) fn set_call_e2ee(v: bool) {
    CALL.with(|o| o.set_call_e2ee(v));
}
pub(crate) fn set_call_e2ee_numbers(v: QString) {
    CALL.with(|o| o.set_call_e2ee_numbers(v));
}
pub(crate) fn set_call_park_code(v: QString) {
    CALL.with(|o| o.set_call_park_code(v));
}
pub(crate) fn set_call_continues(v: bool) {
    CALL.with(|o| o.set_call_continues(v));
}
pub(crate) fn set_call_voicemail(v: bool) {
    CALL.with(|o| o.set_call_voicemail(v));
}
pub(crate) fn set_call_attendant_test(v: bool) {
    CALL.with(|o| o.set_call_attendant_test(v));
}
pub(crate) fn set_call_can_park(v: bool) {
    CALL.with(|o| o.set_call_can_park(v));
}
pub(crate) fn set_call_consult_json(v: QString) {
    CALL.with(|o| o.set_call_consult_json(v));
}
pub(crate) fn call_can_dtmf() -> bool {
    CALL.with(|o| o.call_can_dtmf().clone()).unwrap_or_default()
}
pub(crate) fn set_call_can_dtmf(v: bool) {
    CALL.with(|o| o.set_call_can_dtmf(v));
}
pub(crate) fn call_can_share() -> bool {
    CALL.with(|o| o.call_can_share().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_can_share(v: bool) {
    CALL.with(|o| o.set_call_can_share(v));
}
pub(crate) fn call_sharing() -> bool {
    CALL.with(|o| o.call_sharing().clone()).unwrap_or_default()
}
pub(crate) fn set_call_sharing(v: bool) {
    CALL.with(|o| o.set_call_sharing(v));
}
pub(crate) fn call_hand_raised() -> bool {
    CALL.with(|o| o.call_hand_raised().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_hand_raised(v: bool) {
    CALL.with(|o| o.set_call_hand_raised(v));
}
pub(crate) fn set_call_options_url(v: QString) {
    CALL.with(|o| o.set_call_options_url(v));
}
pub(crate) fn set_call_chat_url(v: QString) {
    CALL.with(|o| o.set_call_chat_url(v));
}
pub(crate) fn call_invite_url() -> QString {
    CALL.with(|o| o.call_invite_url().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_invite_url(v: QString) {
    CALL.with(|o| o.set_call_invite_url(v));
}
pub(crate) fn call_has_audio() -> bool {
    CALL.with(|o| o.call_has_audio().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_has_audio(v: bool) {
    CALL.with(|o| o.set_call_has_audio(v));
}
pub(crate) fn room_remote_layout() -> QString {
    CALL.with(|o| o.room_remote_layout().clone())
        .unwrap_or_default()
}
pub(crate) fn set_room_remote_json(v: QString) {
    CALL.with(|o| o.set_room_remote_json(v));
}
pub(crate) fn room_remote_content() -> bool {
    CALL.with(|o| o.room_remote_content().clone())
        .unwrap_or_default()
}
pub(crate) fn header_call_video() -> bool {
    CALL.with(|o| o.header_call_video().clone())
        .unwrap_or_default()
}
pub(crate) fn set_header_call_video(v: bool) {
    CALL.with(|o| o.set_header_call_video(v));
}
pub(crate) fn set_call_chat_members_json(v: QString) {
    CALL.with(|o| o.set_call_chat_members_json(v));
}
pub(crate) fn call_lobby_thread() -> QString {
    CALL.with(|o| o.call_lobby_thread().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_lobby_thread(v: QString) {
    CALL.with(|o| o.set_call_lobby_thread(v));
}
pub(crate) fn call_breakout_json() -> QString {
    CALL.with(|o| o.call_breakout_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_breakout_json(v: QString) {
    CALL.with(|o| o.set_call_breakout_json(v));
}
pub(crate) fn set_call_breakout_rooms_json(v: QString) {
    CALL.with(|o| o.set_call_breakout_rooms_json(v));
}
pub(crate) fn meeting_breakout_json() -> QString {
    CALL.with(|o| o.meeting_breakout_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_meeting_breakout_json(v: QString) {
    CALL.with(|o| o.set_meeting_breakout_json(v));
}
pub(crate) fn set_call_breakout_all_json(v: QString) {
    CALL.with(|o| o.set_call_breakout_all_json(v));
}
pub(crate) fn call_breakout_room_json() -> QString {
    CALL.with(|o| o.call_breakout_room_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_breakout_room_json(v: QString) {
    CALL.with(|o| o.set_call_breakout_room_json(v));
}
pub(crate) fn call_held_meeting_json() -> QString {
    CALL.with(|o| o.call_held_meeting_json().clone())
        .unwrap_or_default()
}
pub(crate) fn set_call_held_meeting_json(v: QString) {
    CALL.with(|o| o.set_call_held_meeting_json(v));
}

#[derive(Default)]
pub struct CallRust {
    audio_test_json: QString,
    recognition_json: QString,
    ringer_on: bool,
    call_state: QString,
    call_peer: QString,
    call_peer_id: QString,
    call_video_offered: bool,
    call_meeting: bool,
    call_can_video: bool,
    call_camera_on: bool,
    call_roster_json: QString,
    call_video_json: QString,
    call_speaker_mri: QString,
    call_speaking_json: QString,
    call_signing_json: QString,
    call_muted_by_meeting: bool,
    chat_live_roster_json: QString,
    call_muted_remotely: i32,
    call_meeting_locked: bool,
    call_network_strength: QString,
    call_scheduled: bool,
    call_adhoc_meeting: bool,
    call_group: bool,
    call_invites_json: QString,
    call_lobby_presenter: bool,
    call_attendee_restrictions: i32,
    call_speaking_while_muted: bool,
    call_test: bool,
    call_share_sound: bool,
    call_presenting_json: QString,
    call_content_json: QString,
    call_test_report: QString,
    call_ai_indicator: bool,
    call_ai_available: bool,
    call_copilot_only: bool,
    call_copilot_running: bool,
    call_ai_facilitator: bool,
    call_ai_facilitator_voice: bool,
    /// The meeting is a Meet now (Facilitator's agenda timer is off there).
    call_meet_now: bool,
    call_everyone_presents: bool,
    call_ai_on: bool,
    call_recording_state: QString,
    call_recording_tip: QString,
    call_recording_waiting: QString,
    call_recording_notice: QString,
    call_recording_consent_required: bool,
    call_recording_consent_enabled: bool,
    call_meeting_info_json: QString,
    call_phone_json: QString,
    call_interpreter_json: QString,
    call_event_json: QString,
    call_stream_json: QString,
    prejoin_phone_json: QString,
    prejoin_event_json: QString,
    prejoin_info_json: QString,
    other_device_call_json: QString,
    call_notes_url: QString,
    call_end_reason: QString,
    call_controls_json: QString,
    ddv_json: QString,
    voice_isolation_json: QString,
    call_transcript_json: QString,
    call_captions_json: QString,
    call_captions_on: bool,
    call_timer_json: QString,
    call_health_json: QString,
    call_rtt_on: bool,
    call_rtt_initiator: bool,
    call_privacy_url: QString,
    call_captions_language: QString,
    call_accessibility_json: QString,
    call_notifications_muted: bool,
    call_chat_bubbles_suppressed: bool,
    call_lock_notices: i32,
    call_share_mri: QString,
    call_lobby_json: QString,
    call_thread_id: QString,
    call_muted: bool,
    call_held: bool,
    call_held_by_peer: bool,
    call_waiting_json: QString,
    call_remote_frame: QString,
    call_e2ee: bool,
    call_e2ee_numbers: QString,
    call_park_code: QString,
    call_continues: bool,
    call_voicemail: bool,
    call_attendant_test: bool,
    call_can_park: bool,
    call_consult_json: QString,
    call_can_dtmf: bool,
    call_can_share: bool,
    call_sharing: bool,
    call_hand_raised: bool,
    call_options_url: QString,
    call_chat_url: QString,
    call_invite_url: QString,
    call_has_audio: bool,
    room_remote_layout: QString,
    room_remote_content: bool,
    room_remote_json: QString,
    header_call_video: bool,
    call_chat_members_json: QString,
    call_lobby_thread: QString,
    call_breakout_json: QString,
    call_breakout_rooms_json: QString,
    meeting_breakout_json: QString,
    call_breakout_all_json: QString,
    call_breakout_room_json: QString,
    call_held_meeting_json: QString,
}

impl Drop for CallRust {
    fn drop(&mut self) {
        CALL.unregister();
    }
}

impl cxx_qt::Constructor<()> for qobject::CallBackend {
    type BaseArguments = ();
    type InitializeArguments = ();
    type NewArguments = ();

    fn route_arguments(_: ()) -> ((), (), ()) {
        ((), (), ())
    }

    fn new(_: ()) -> CallRust {
        CallRust::default()
    }

    fn initialize(self: Pin<&mut Self>, _: ()) {
        CALL.register(self);
    }
}

impl qobject::CallBackend {
    pub fn video_backgrounds(self: Pin<&mut Self>) -> QString {
        let list = crate::video_effects::catalog();
        if list.is_empty() {
            static LOADING: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            if !LOADING.swap(true, std::sync::atomic::Ordering::SeqCst) {
                let qt = self.qt_thread();
                runtime().spawn(async move {
                    crate::video_effects::load_catalog().await;
                    LOADING.store(false, std::sync::atomic::Ordering::SeqCst);
                    let _ = qt.queue(|this| this.video_backgrounds_ready());
                });
            }
        }
        let json: Vec<serde_json::Value> = list.iter().map(|e| e.json()).collect();
        QString::from(serde_json::Value::Array(json).to_string().as_str())
    }

    pub fn video_filters(self: Pin<&mut Self>) -> QString {
        static CACHE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
        static LOADING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        static FAILED: AppLoadBackoff = AppLoadBackoff::new();
        // The filters are an app (Custom Filters): none, and its page never
        // loads (nor gets camera frames), while the organization's policy
        // blocks it, saved filter choices included.
        if !teams_cli::policy::current().app_allowed(crate::video_effects::FILTERS_APP, false) {
            return QString::from("{}");
        }
        if let Some(json) = CACHE.lock().unwrap().clone() {
            return QString::from(json.as_str());
        }
        if !FAILED.may_retry() {
            return QString::from("{}");
        }
        if !LOADING.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let qt = self.qt_thread();
            runtime().spawn(async move {
                let result = async {
                    let client = TeamsClient::new().await?;
                    teams_cli::api::app_details::definition(&client, crate::video_effects::FILTERS_APP).await
                }
                .await;
                match result {
                    Ok(def) => {
                        let (url, list) = crate::video_effects::parse_filters(&def);
                        let filters: Vec<serde_json::Value> = list
                            .iter()
                            .map(|f| serde_json::json!({ "id": f.id, "name": f.name, "category": f.category, "thumb": f.thumb }))
                            .collect();
                        *CACHE.lock().unwrap() = Some(serde_json::json!({ "url": url, "filters": filters }).to_string());
                    }
                    Err(e) => {
                        FAILED.note_failure();
                        tracing::warn!("filters app: {}", short_error(&e));
                        // Ask again once the wait is over (the page asks on "ready").
                        let later = qt.clone();
                        runtime().spawn(async move {
                            tokio::time::sleep(AppLoadBackoff::WAIT).await;
                            let _ = later.queue(|this| this.video_filters_ready());
                        });
                    }
                }
                LOADING.store(false, std::sync::atomic::Ordering::SeqCst);
                let _ = qt.queue(|this| this.video_filters_ready());
            });
        }
        QString::from("{}")
    }

    pub fn set_video_filter_active(self: Pin<&mut Self>, on: bool) {
        ost_vfx::filter::set_active(on);
    }

    pub fn avatars_app(self: Pin<&mut Self>) -> QString {
        static CACHE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
        static LOADING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        static FAILED: AppLoadBackoff = AppLoadBackoff::new();
        // Avatars aren't on any plan of Teams for personal use; nor are
        // they there while the organization's policy blocks the app.
        if teams_cli::calling::consumer::is_personal()
            || !teams_cli::policy::current().app_allowed(crate::avatars::AVATARS_APP, false)
        {
            return QString::from("{}");
        }
        if let Some(json) = CACHE.lock().unwrap().clone() {
            return QString::from(json.as_str());
        }
        // (a failure is answered by "ready" too, and the page asks again:
        // not straight away, or a personal account's refused token loops)
        if !FAILED.may_retry() {
            return QString::from("{}");
        }
        if !LOADING.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let qt = self.qt_thread();
            runtime().spawn(async move {
                let result = async {
                    let client = TeamsClient::new().await?;
                    teams_cli::api::app_details::definition(&client, crate::avatars::AVATARS_APP)
                        .await
                }
                .await;
                match result {
                    Ok(def) => {
                        *CACHE.lock().unwrap() = Some(crate::avatars::app_info(&def).to_string())
                    }
                    Err(e) => {
                        FAILED.note_failure();
                        tracing::warn!("Avatars app: {}", short_error(&e));
                        // Ask again once the wait is over (the page asks on "ready").
                        let later = qt.clone();
                        runtime().spawn(async move {
                            tokio::time::sleep(AppLoadBackoff::WAIT).await;
                            let _ = later.queue(|this| this.avatars_app_ready());
                        });
                    }
                }
                LOADING.store(false, std::sync::atomic::Ordering::SeqCst);
                let _ = qt.queue(|this| this.avatars_app_ready());
            });
        }
        QString::from("{}")
    }

    pub fn avatar_socket(self: Pin<&mut Self>) -> QString {
        QString::from(crate::avatars::socket().as_str())
    }

    pub fn set_avatar_camera(self: Pin<&mut Self>, on: bool) {
        if ost_vfx::avatar::active() == on {
            return;
        }
        ost_vfx::avatar::set_active(on);
        tracing::info!(on, "avatar camera");
        if !*self.call_camera_on() {
            return;
        }
        // The camera is on: the avatar (or your camera) takes its place,
        // the line unchanged, as choosing another camera does.
        let device = camera_device();
        runtime().spawn(async move {
            let mut guard = call_slot().lock().await;
            let Some(mut call) = MediaCall::of(&mut guard) else {
                return;
            };
            let switched = either!(&mut call, c => c.set_camera(false, None))
                .and_then(|()| either!(&mut call, c => c.set_camera(true, device.clone())));
            if let Err(e) = switched {
                tracing::info!("switching to the avatar: {}", short_error(&e));
            }
        });
    }

    pub fn avatar_camera(&self) -> bool {
        ost_vfx::avatar::active()
    }

    pub fn set_avatar_muted(self: Pin<&mut Self>, on: bool) {
        ost_vfx::avatar::set_muted(on);
    }

    pub fn avatar_drawing(&self) -> bool {
        ost_vfx::avatar::drawing()
    }

    pub fn video_filter_socket(self: Pin<&mut Self>, origin: &QString) -> QString {
        QString::from(crate::video_effects::filter_socket_for(&origin.to_string()).as_str())
    }

    pub fn video_uploads(self: Pin<&mut Self>) -> QString {
        let list: Vec<serde_json::Value> = crate::video_effects::uploads()
            .iter()
            .map(|u| serde_json::json!({ "id": u.id, "thumb": format!("file://{}", u.thumb.display()) }))
            .collect();
        QString::from(serde_json::Value::Array(list).to_string().as_str())
    }

    pub fn add_video_background(self: Pin<&mut Self>, url: &QString, tag: &QString) {
        let path = crate::link_gate::file_url_to_path(&url.to_string());
        let tag = tag.to_string();
        let qt = self.qt_thread();
        // Off the GUI thread (review H-4): Qt decodes, scales and encodes
        // the picture (QImage is fine on a worker).
        runtime().spawn_blocking(move || {
            let out = match crate::video_effects::add_upload(&path) {
                Ok(id) => serde_json::json!({ "id": id }),
                Err(e) => {
                    tracing::warn!("adding a background: {e:?}");
                    serde_json::json!({ "error": e.message() })
                }
            };
            let _ = qt.queue(move |_| {
                with_core(|b| {
                    b.events_reply(
                        QString::from(tag.as_str()),
                        QString::from(out.to_string().as_str()),
                    )
                });
            });
        });
    }

    pub fn remove_video_background(self: Pin<&mut Self>, id: &QString) -> bool {
        crate::video_effects::remove_upload(&id.to_string())
    }

    pub fn fetch_music(self: Pin<&mut Self>, url: &QString) {
        let url = url.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let name = url.rsplit('/').next().unwrap_or_default().to_string();
                // A file name, never `.` or `..` (a path step).
                anyhow::ensure!(
                    name.chars().any(|c| c != '.')
                        && name
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-'),
                    "Bad track name"
                );
                let base = std::env::var_os("XDG_CACHE_HOME")
                    .map(std::path::PathBuf::from)
                    .or_else(|| {
                        std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))
                    })
                    .context("No cache directory")?;
                let path = base.join("ost").join("music").join(&name);
                if !path.exists() {
                    let bytes = api::video_clips::fetch_music(&url).await?;
                    std::fs::create_dir_all(path.parent().unwrap())?;
                    std::fs::write(&path, bytes)?;
                }
                anyhow::Ok(format!("file://{}", path.display()))
            }
            .await;
            let path = result.unwrap_or_else(|e| {
                tracing::warn!("music: {}", short_error(&e));
                String::new()
            });
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .music_ready(QString::from(url.as_str()), QString::from(path.as_str()))
            });
        });
    }

    pub fn video_devices(self: Pin<&mut Self>) -> QString {
        // (The list is being shown: a node only opening it tells about
        // may be asked, once.)
        let devices = teams_cli::calling::camera::cameras_shown();
        // A V4L2 path saved before PipeWire offered that camera is it.
        let chosen = camera_device();
        let listed = chosen
            .as_deref()
            .and_then(|c| teams_cli::calling::camera::find(&devices, c));
        let current = listed
            .or_else(|| devices.first())
            .map(|c| c.id.clone())
            .unwrap_or_default();
        // The camera that opens (the preview, its controls): the chosen
        // one while it is there, none while it is missing (never another
        // in its place), the first when none is chosen.
        let opens = match chosen {
            Some(_) => listed.map(|c| c.id.clone()).unwrap_or_default(),
            None => current.clone(),
        };
        let list: Vec<serde_json::Value> = devices
            .iter()
            .map(|c| serde_json::json!({ "path": c.id, "name": c.name }))
            .collect();
        QString::from(
            serde_json::json!({ "devices": list, "current": current, "opens": opens })
                .to_string()
                .as_str(),
        )
    }

    pub fn set_camera_device(self: Pin<&mut Self>, path: &QString) {
        let path = path.to_string();
        settings::set_setting(
            &QString::from("cameraDevice"),
            &QString::from(path.as_str()),
        );
        if !*self.call_camera_on() {
            return;
        }
        // The camera is on: capture from the new one, the line unchanged.
        runtime().spawn(async move {
            let mut guard = call_slot().lock().await;
            let Some(mut call) = MediaCall::of(&mut guard) else {
                return;
            };
            let switched = either!(&mut call, c => c.set_camera(false, None))
                .and_then(|()| either!(&mut call, c => c.set_camera(true, Some(path.clone()))));
            if let Err(e) = switched {
                tracing::info!("switching camera: {}", short_error(&e));
            } else {
                tracing::info!(path, "camera switched");
            }
        });
    }

    pub fn camera_preview_running(&self) -> bool {
        CAMERA_PREVIEW
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|p| p.running())
    }

    pub fn set_camera_preview(self: Pin<&mut Self>, on: bool) -> bool {
        let mut p = CAMERA_PREVIEW
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // (Dropping it closes the camera before this goes on.)
        if p.take().is_some() {
            tracing::info!("camera preview stopped");
        }
        if !on {
            return true;
        }
        match teams_cli::calling::webrtc_video::CameraPreview::start(camera_device()) {
            Ok(preview) => {
                *p = Some(preview);
                true
            }
            Err(e) => {
                tracing::info!("camera preview: {}", short_error(&e));
                false
            }
        }
    }

    pub fn set_ringer(self: Pin<&mut Self>, on: bool) {
        // Main.qml's ringer plays Teams' ringtone (Settings ▸ Calls ▸ Choose
        // a ringtone for you) while this is on.
        if self.rust().ringer_on != on {
            tracing::info!(on, "ringing");
            self.set_ringer_on(on);
        }
    }

    pub fn set_noise_suppression(self: Pin<&mut Self>, on: bool) {
        settings::set_setting(
            &QString::from("noiseSuppression"),
            &QString::from(if on { "on" } else { "off" }),
        );
        teams_cli::calling::apm::set_noise_level(if on {
            teams_cli::calling::apm::NoiseLevel::High
        } else {
            teams_cli::calling::apm::NoiseLevel::Off
        });
        with_core(|b| b.apply_voice_isolation());
    }

    pub fn spatial_audio_capable(&self) -> bool {
        spatial_capable()
    }

    pub fn set_spatial_state(self: Pin<&mut Self>, valid: bool, positions: &QString) {
        let list: Vec<serde_json::Value> =
            serde_json::from_str(&positions.to_string()).unwrap_or_default();
        let placed: Vec<(u32, f32, f32)> = core_get(|b| {
            list.iter()
                .filter_map(|p| {
                    let id = p.get("id")?.as_str()?;
                    let source = b.rust().roster.iter().find(|r| r.id == id)?.audio_source?;
                    let num = |k: &str| p.get(k).and_then(|v| v.as_f64()).map(|v| v as f32);
                    Some((u32::try_from(source).ok()?, num("x")?, num("y")?))
                })
                .collect()
        });
        let capable = spatial_capable();
        teams_cli::calling::spatial::set_capable(capable);
        let valid = valid && capable;
        let was = teams_cli::calling::spatial::active();
        teams_cli::calling::spatial::set_valid(valid);
        teams_cli::calling::spatial::set_positions(&placed);
        let now = teams_cli::calling::spatial::active();
        if was != now || placed.len() != list.len() {
            tracing::info!(
                on = now,
                valid,
                placed = placed.len(),
                tiles = list.len(),
                "spatial audio"
            );
        }
        tracing::debug!(?placed, "spatial audio positions");
    }

    pub fn camera_auto_controls(&self, path: &QString) -> QString {
        match teams_cli::calling::camera_controls::auto_state(&path.to_string()) {
            Ok(Some(true)) => QString::from("true"),
            Ok(Some(false)) => QString::from("false"),
            _ => QString::default(),
        }
    }

    pub fn set_camera_auto_controls(self: Pin<&mut Self>, path: &QString, on: bool) -> bool {
        settings::set_setting(
            &QString::from("autoCameraControls"),
            &QString::from(if on { "true" } else { "false" }),
        );
        teams_cli::calling::camera_controls::set_preferred_auto(Some(on));
        match teams_cli::calling::camera_controls::set_auto(&path.to_string(), on) {
            Ok(_) => true,
            Err(e) => {
                tracing::info!("camera automatic controls: {}", short_error(&e));
                false
            }
        }
    }

    pub fn camera_controls_json(&self, path: &QString) -> QString {
        match teams_cli::calling::camera_controls::controls(&path.to_string()) {
            Ok(list) => QString::from(serde_json::to_string(&list).unwrap_or_default().as_str()),
            Err(e) => {
                tracing::info!("camera controls: {}", short_error(&e));
                QString::from("[]")
            }
        }
    }

    pub fn set_camera_control(&self, path: &QString, id: i64, value: i64) -> bool {
        let Ok(id) = u32::try_from(id) else {
            return false;
        };
        match teams_cli::calling::camera_controls::set(&path.to_string(), id, value) {
            Ok(()) => true,
            Err(e) => {
                tracing::info!("camera control: {}", short_error(&e));
                false
            }
        }
    }

    pub fn reset_camera_controls(&self, path: &QString) {
        if let Err(e) = teams_cli::calling::camera_controls::reset(&path.to_string()) {
            tracing::info!("camera controls reset: {}", short_error(&e));
        }
    }

    pub fn set_music_mode(self: Pin<&mut Self>, on: bool, echo_cancellation: bool) {
        let v = |b: bool| QString::from(if b { "on" } else { "off" });
        settings::set_setting(&QString::from("musicMode"), &v(on));
        settings::set_setting(&QString::from("musicModeEcho"), &v(echo_cancellation));
        tracing::info!(on, echo_cancellation, "music mode");
        teams_cli::calling::apm::set_music_mode(on, echo_cancellation);
    }

    pub fn audio_devices(self: Pin<&mut Self>) -> QString {
        let (inputs, outputs) = teams_cli::calling::audio::list_devices();
        let (default_input, default_output) = teams_cli::calling::audio::default_devices();
        // Teams' audio devices (the Calls app's menu): cards whose
        // microphone and speaker are both listed.
        let groups: Vec<_> = teams_cli::calling::pw_defaults::device_groups()
            .into_iter()
            .filter(|g| inputs.contains(&g.mic) && outputs.contains(&g.speaker))
            .collect();
        // The microphones with their unique ids (names can repeat): the
        // clip recorder's Mic menu.
        let input_ids: Vec<_> = teams_cli::calling::audio::list_input_endpoints()
            .into_iter()
            .map(|(id, name)| json!({ "id": id, "name": name }))
            .collect();
        QString::from(
            json!({ "inputs": inputs, "outputs": outputs, "defaultInput": default_input, "defaultOutput": default_output, "groups": groups, "inputDevices": input_ids })
                .to_string()
                .as_str(),
        )
    }

    pub fn speaker_volume(self: Pin<&mut Self>) -> i32 {
        teams_cli::calling::audio::speaker_volume() as i32
    }

    pub fn set_speaker_volume(self: Pin<&mut Self>, volume: i32) {
        teams_cli::calling::audio::set_speaker_volume(volume.clamp(0, 100) as u32);
    }

    pub fn mic_level(self: Pin<&mut Self>) -> i32 {
        teams_cli::calling::audio::mic_level() as i32
    }

    pub(super) fn set_audio_test_state(mut self: Pin<&mut Self>, key: &str, value: &str) {
        let mut v: serde_json::Value =
            serde_json::from_str(&self.rust().audio_test_json.to_string()).unwrap_or(json!({}));
        if !v.is_object() {
            v = json!({});
        }
        v[key] = json!(value);
        self.as_mut()
            .set_audio_test_json(QString::from(v.to_string().as_str()));
    }

    pub fn audio_test_tone(mut self: Pin<&mut Self>, on: bool) {
        use teams_cli::calling::audio_test;
        let (generation, sound) = {
            let mut t = audio_test().lock().unwrap_or_else(|e| e.into_inner());
            t.tone = None;
            t.generation += 1;
            (t.generation, t.sound.clone())
        };
        if !on {
            self.set_audio_test_state("tone", "");
            return;
        }
        if let Some(sound) = sound {
            let running = audio_test::play_loop(sound);
            let ok = running.is_some();
            audio_test().lock().unwrap_or_else(|e| e.into_inner()).tone = running;
            self.set_audio_test_state("tone", if ok { "playing" } else { "error" });
            return;
        }
        self.as_mut().set_audio_test_state("tone", "loading");
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let fetched = async {
                let bytes = reqwest::get(audio_test::TONE_URL)
                    .await?
                    .error_for_status()?
                    .bytes()
                    .await?;
                audio_test::parse_wav(&bytes)
                    .ok_or_else(|| anyhow::anyhow!("the test sound isn't 16-bit 48 kHz PCM"))
            }
            .await;
            let state = match fetched {
                Ok(pcm) => {
                    let sound = std::sync::Arc::new(pcm);
                    let mut t = audio_test().lock().unwrap_or_else(|e| e.into_inner());
                    t.sound = Some(sound.clone());
                    if t.generation != generation {
                        return;
                    }
                    t.tone = audio_test::play_loop(sound);
                    if t.tone.is_some() { "playing" } else { "error" }
                }
                Err(e) => {
                    tracing::warn!("test sound: {}", short_error(&e));
                    "error"
                }
            };
            let _ = qt.queue(move |this| this.set_audio_test_state("tone", state));
        });
    }

    pub fn audio_test_monitor(mut self: Pin<&mut Self>, on: bool) {
        use teams_cli::calling::audio_test;
        let generation = {
            let mut t = audio_test().lock().unwrap_or_else(|e| e.into_inner());
            t.monitor = None;
            t.monitor_generation += 1;
            t.monitor_generation
        };
        if !on {
            self.set_audio_test_state("monitor", "");
            return;
        }
        self.as_mut().set_audio_test_state("monitor", "starting");
        let qt = self.qt_thread();
        // Opening the devices takes a moment: off the UI thread.
        std::thread::spawn(move || {
            let ready = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let running = audio_test::monitor(ready);
            let ok = running.is_some();
            {
                let mut t = audio_test().lock().unwrap_or_else(|e| e.into_inner());
                // Stopped (or restarted) meanwhile: this one closes again.
                if t.monitor_generation != generation {
                    return;
                }
                t.monitor = running;
            }
            let _ = qt.queue(move |this| {
                this.set_audio_test_state("monitor", if ok { "ready" } else { "error" })
            });
        });
    }

    pub fn audio_test_meter(self: Pin<&mut Self>, on: bool) {
        let generation = {
            let mut t = audio_test().lock().unwrap_or_else(|e| e.into_inner());
            t.meter = None;
            t.meter_generation += 1;
            t.meter_generation
        };
        if !on {
            return;
        }
        std::thread::spawn(move || {
            let running = teams_cli::calling::audio_test::meter();
            let mut t = audio_test().lock().unwrap_or_else(|e| e.into_inner());
            // Closed (or reopened) meanwhile: this one lets go again.
            if t.meter_generation == generation {
                t.meter = running;
            }
        });
    }

    pub fn load_recognition(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let bio = api::biometric::Biometric::new(&client).await?;
                let status = bio.status().await?;
                let passive = api::biometric::passive(&client).await.unwrap_or_default();
                anyhow::Ok(json!({
                    "loaded": true,
                    "voice": status.voice, "voiceRecording": status.voice_recording,
                    "face": status.face, "faceCapture": status.face_capture,
                    "passiveVoice": passive.voice,
                }))
            }
            .await;
            let v = result.unwrap_or_else(|e| {
                tracing::warn!("recognition status: {}", short_error(&e));
                json!({ "loaded": true, "error": short_error(&e) })
            });
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .set_recognition_json(QString::from(v.to_string().as_str()))
            });
        });
    }

    pub fn recognition_passive_voice(self: Pin<&mut Self>, on: bool) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let bio = api::biometric::Biometric::new(&client).await?;
                bio.set_passive_voice(&client, on).await
            }
            .await;
            if let Err(e) = &result {
                tracing::warn!("passive voice enrollment: {}", short_error(e));
            }
            let _ = qt.queue(move |mut this| this.as_mut().load_recognition());
        });
    }

    pub fn recognition_remove_face(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::biometric::Biometric::new(&client)
                    .await?
                    .remove_face()
                    .await
            }
            .await;
            if let Err(e) = &result {
                tracing::warn!("removing the face profile: {}", short_error(e));
            }
            let _ = qt.queue(move |mut this| this.as_mut().load_recognition());
        });
    }

    pub fn recognition_remove_voice(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::biometric::Biometric::new(&client)
                    .await?
                    .remove_voice()
                    .await
            }
            .await;
            if let Err(e) = &result {
                tracing::warn!("removing the voice profile: {}", short_error(e));
            }
            let _ = qt.queue(move |mut this| this.as_mut().load_recognition());
        });
    }

    pub fn recognition_export(self: Pin<&mut Self>, kind: &QString) {
        let kind = kind.to_string();
        if kind != "voice" && kind != "face" {
            return;
        }
        let Some(dir) = download_dir() else { return };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let zip = api::biometric::Biometric::new(&client)
                    .await?
                    .export(&kind)
                    .await?;
                let path = dir.join(format!("{kind}_profile.zip"));
                // Your voice or face profile: readable by you alone (0600,
                // written whole; never through a link left at its name).
                teams_cli::private_fs::write_private(&path, &zip)?;
                api::downloads::record(&path);
                anyhow::Ok(path)
            }
            .await;
            let text = match result {
                Ok(p) => tr("Downloaded %1").replace(
                    "%1",
                    p.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
                ),
                Err(e) => {
                    tracing::warn!("biometric export: {}", short_error(&e));
                    tr("Something went wrong. Please try again.")
                }
            };
            let _ = qt.queue(move |_| core_status(QString::from(text.as_str())));
        });
    }

    pub fn face_capture_submit(self: Pin<&mut Self>, path: &QString, pose: &QString) {
        // The camera's own photos only (the test harness hands its own).
        let path = if cfg!(feature = "test-harness") {
            crate::link_gate::file_url_to_path_string(&path.to_string())
        } else {
            match file_inside(&path.to_string(), capture_dir()) {
                Some(p) => p.display().to_string(),
                None => {
                    tracing::warn!("face capture: not one of the camera's photos");
                    return;
                }
            }
        };
        let pose = match pose.to_string().as_str() {
            "Left" => api::biometric::HeadPose::Left,
            "Right" => api::biometric::HeadPose::Right,
            _ => api::biometric::HeadPose::Center,
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let jpeg = std::fs::read(&path)?;
                // The camera's photos are ours to delete once read.
                if file_inside(&path, capture_dir()).is_some() {
                    let _ = std::fs::remove_file(&path);
                }
                let client = TeamsClient::new().await?;
                let bio = api::biometric::Biometric::new(&client).await?;
                let token = bio.cognition_token("face").await?;
                let oid = client.object_id().unwrap_or_default();
                if pose == api::biometric::HeadPose::Center {
                    face_session().lock().unwrap().clear();
                }
                // Left and Right are signed against the centre photo's
                // signature version.
                let version = face_session()
                    .lock()
                    .unwrap()
                    .first()
                    .and_then(|(_, s)| s["Version"].as_str().map(str::to_string));
                let outcome = api::biometric::face_signature(
                    client.http(),
                    &token,
                    &jpeg,
                    pose,
                    &oid,
                    version.as_deref(),
                )
                .await?;
                let code = match outcome {
                    api::biometric::FaceOutcome::Signed(sig) => {
                        face_session().lock().unwrap().push((jpeg, sig));
                        "Success".to_string()
                    }
                    api::biometric::FaceOutcome::Refused(reason) => reason,
                };
                tracing::info!(?pose, code, "face photo");
                // Teams (ECS enableCenterOnlyFaceEnrollment) needs only the
                // centre photo: a refused side photo moves on, and the
                // profile is stored after the right one with what was
                // accepted.
                if pose == api::biometric::HeadPose::Center {
                    return Ok::<_, anyhow::Error>(code);
                }
                if pose == api::biometric::HeadPose::Right {
                    let photos = face_session().lock().unwrap().clone();
                    if photos.is_empty() {
                        return Ok("UnspecifiedFailure".to_string());
                    }
                    bio.store_face(&photos).await?;
                    face_session().lock().unwrap().clear();
                }
                Ok("Success".to_string())
            }
            .await;
            let code = result.unwrap_or_else(|e| {
                tracing::warn!("face capture: {}", short_error(&e));
                "UnspecifiedFailure".to_string()
            });
            let right = pose == api::biometric::HeadPose::Right;
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .face_capture_result(QString::from(code.as_str()));
                if right {
                    this.as_mut().load_recognition();
                }
            });
        });
    }

    pub fn face_capture_cancel(self: Pin<&mut Self>) {
        face_session().lock().unwrap().clear();
    }

    pub fn voice_capture_start(self: Pin<&mut Self>, mic: &QString) -> bool {
        let mic = mic.to_string();
        let mut slot = voice_capture().lock().unwrap();
        if slot.is_some() {
            return true;
        }
        let previous = teams_cli::calling::audio::preferred_devices();
        if !mic.is_empty() && Some(&mic) != previous.0.as_ref() {
            teams_cli::calling::audio::set_preferred_devices(Some(mic), previous.1.clone());
        }
        let Some((capture, frames)) = teams_cli::calling::audio::AudioCapture::start_at(16000)
        else {
            teams_cli::calling::audio::set_preferred_devices(previous.0, previous.1);
            return false;
        };
        let samples = std::sync::Arc::new(std::sync::Mutex::new(Vec::<i16>::new()));
        let sink = samples.clone();
        std::thread::spawn(move || {
            while let Ok(f) = frames.recv() {
                if let Ok(mut s) = sink.lock() {
                    s.extend_from_slice(&f);
                }
            }
        });
        *slot = Some(VoiceCapture {
            _capture: capture,
            samples,
            previous,
        });
        true
    }

    pub fn voice_capture_end(self: Pin<&mut Self>) {
        let Some(cap) = voice_capture().lock().unwrap().take() else {
            return;
        };
        let VoiceCapture {
            _capture,
            samples,
            previous,
        } = cap;
        drop(_capture);
        teams_cli::calling::audio::set_preferred_devices(previous.0, previous.1);
        let pcm = samples.lock().map(|s| s.clone()).unwrap_or_default();
        self.enroll_voice(api::biometric::wav_16k(&pcm));
    }

    pub fn voice_capture_cancel(self: Pin<&mut Self>) {
        if let Some(VoiceCapture {
            _capture, previous, ..
        }) = voice_capture().lock().unwrap().take()
        {
            drop(_capture);
            teams_cli::calling::audio::set_preferred_devices(previous.0, previous.1);
        }
    }

    pub fn voice_capture_file(self: Pin<&mut Self>, path: &QString) {
        match std::fs::read(crate::link_gate::file_url_to_path(&path.to_string())) {
            Ok(wav) => self.enroll_voice(wav),
            Err(e) => tracing::warn!("voice capture file: {e}"),
        }
    }

    /// Sign a recording and store it as the voice profile (Teams' CTS path;
    /// NotEnoughWords above 25% errors is HighErrorRate, ECS'
    /// enrollmentErrorThresholdInPercentage).
    pub(super) fn enroll_voice(self: Pin<&mut Self>, wav: Vec<u8>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let locale = "en-us";
            let result = async {
                if wav.len() <= 44 {
                    return Ok::<_, anyhow::Error>("NoWords".to_string());
                }
                let client = TeamsClient::new().await?;
                let bio = api::biometric::Biometric::new(&client).await?;
                let token = bio.cognition_token("voice").await?;
                let threshold = api::ecs::setting(
                    "biometricEnrollment",
                    "enrollmentErrorThresholdInPercentage",
                )
                .and_then(|v| v.as_f64())
                .unwrap_or(25.0);
                match api::biometric::voice_signature(
                    &token,
                    locale,
                    &wav,
                    api::biometric::VOICE_TEXT,
                    threshold,
                )
                .await
                {
                    Ok(api::biometric::VoiceOutcome::Signed(sig)) => {
                        match bio.store_voice(locale, &wav, &sig).await {
                            Ok(()) => Ok("COMPLETE".to_string()),
                            Err(e) => Ok(short_error(&e)),
                        }
                    }
                    Ok(api::biometric::VoiceOutcome::Refused(code)) => Ok(code),
                    Err(e) => {
                        tracing::warn!("voice signature: {}", short_error(&e));
                        Ok("CTSConnectionError".to_string())
                    }
                }
            }
            .await;
            let code = result.unwrap_or_else(|e| {
                tracing::warn!("voice capture: {}", short_error(&e));
                "CTSConnectionError".to_string()
            });
            tracing::info!(code, "voice capture");
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .voice_capture_result(QString::from(code.as_str()));
                this.as_mut().load_recognition();
            });
        });
    }
}
