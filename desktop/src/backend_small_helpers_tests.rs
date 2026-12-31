// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Small backend helpers: your presence for the header, the policy's
//! refusal of the signed-in account, the system's zone, Edge on the PATH.

use super::*;

#[test]
fn your_presence_goes_to_the_header_as_json() {
    let p = teams_cli::api::presence::UserPresence {
        mri: "8:orgid:me".into(),
        availability: "Busy".into(),
        activity: "InACall".into(),
        note_html: String::new(),
        note_text: String::new(),
        note_pinned: false,
        note_expiry: String::new(),
        forced_until: String::new(),
        work_location: String::new(),
        work_location_source: String::new(),
        work_location_building: String::new(),
        work_location_building_id: String::new(),
        last_active: "2026-12-11T10:00:00Z".into(),
        out_of_office: true,
        focus: false,
    };
    let v: serde_json::Value = serde_json::from_str(&my_presence_json(&p)).unwrap();
    assert_eq!(v["availability"], "Busy");
    assert_eq!(v["activity"], "InACall");
    assert_eq!(v["outOfOffice"], true);
    assert_eq!(v["focus"], false);
    assert_eq!(v["lastActive"], "2026-12-11T10:00:00Z");
}

#[test]
fn a_signed_in_work_account_is_refused_only_by_policy() {
    let server = teams_cli::test_support::MockServer::start();
    let _c = server.sign_in();
    // The default policy lets a work account in.
    assert_eq!(account_policy_refusal(), None);
}

#[test]
fn the_systems_zone_and_edge_are_found_or_not() {
    let tz = system_time_zone();
    assert!(!tz.is_empty() && !tz.starts_with(':'), "{tz}");
    // (Edge isn't on a build box's PATH; when it is, it's one of its names.)
    if let Some(e) = edge_command() {
        assert!(e.starts_with("microsoft-edge"), "{e}");
    }
}

/// TASK-0707: with the chat endpoint kept across runs, a call event tagged
/// by an earlier run's call is dropped before it can touch this run's calls;
/// this run's calls' tagged events and untagged events go on.
#[test]
fn a_call_event_from_an_earlier_run_is_dropped() {
    let _turn = beyond_latest_tests::ACCOUNT_TURN
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let ours = teams_cli::calling::outgoing::new_call_tag();
    assert!(!event_of_another_run(Some(&ours)));
    assert!(event_of_another_run(Some("0123456789ab")));
    assert!(!event_of_another_run(None));
    let json = format!(r#"{{"callAgentPath":"conversation/conversationEnd/","callTag":"{ours}"}}"#);
    assert!(!event_of_another_run(event_call_tag(&json).as_deref()));
    let old = r#"{"callAgentPath":"conversation/conversationEnd/","callTag":"0123456789ab"}"#;
    assert!(event_of_another_run(event_call_tag(old).as_deref()));
}

/// TASK-1220: our hold waits for the re-offer of the share it ended two
/// seconds at most (offline, or a slow answer, never holds up Hold), and
/// not at all once it's answered; the re-offer goes on either way.
#[tokio::test(start_paused = true)]
async fn our_hold_waits_for_the_shares_re_offer_two_seconds_at_most() {
    assert_eq!(HOLD_SHARE_WAIT, std::time::Duration::from_secs(2));
    let answered = std::sync::Arc::new(AtomicBool::new(false));
    let slow = {
        let answered = answered.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            answered.store(true, Ordering::SeqCst);
        })
    };
    let start = tokio::time::Instant::now();
    assert!(outlasts(slow, HOLD_SHARE_WAIT).await);
    assert_eq!(start.elapsed(), HOLD_SHARE_WAIT);
    tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    assert!(answered.load(Ordering::SeqCst), "the re-offer went on");

    let quick = tokio::spawn(tokio::time::sleep(std::time::Duration::from_millis(300)));
    let start = tokio::time::Instant::now();
    assert!(!outlasts(quick, HOLD_SHARE_WAIT).await);
    assert_eq!(start.elapsed(), std::time::Duration::from_millis(300));
}

/// TASK-1220: our hold ends the share's capture in the call slot's lock,
/// before anything is awaited, and the window says so before the
/// re-offer (which may fail) is sent; every hold of ours goes through it
/// before its request.
#[test]
fn our_hold_ends_the_share_locally_before_its_re_offer() {
    let src = include_str!("backend.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let end = body("async fn end_share_for_hold(");
    let pos = |s: &str| end.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(body("\nfn end_share_now(").contains("call.stop_share()"));
    assert!(pos("end_share_now(") < pos("set_call_sharing(false)"));
    assert!(pos("set_call_sharing(false)") < pos("stop_screen_on(queue)"));
    // Only the slot's lock is awaited before it.
    assert_eq!(end[..pos("end_share_now(")].matches(".await").count(), 1);
    assert!(end[..pos("end_share_now(")].contains("call_slot().lock().await"));
    let set = body("async fn set_first_held_in(");
    assert!(set.find("end_share_for_hold(").unwrap() < set.find("media_op(").unwrap());
}

/// TASK-1220: a share still starting when Hold is pressed (its re-offer
/// waits for its answer, so the call isn't sharing yet) ends then and there
/// as a running one does, so its answer finds nothing to start; found by
/// its call's queue: one starting in another call goes on.
#[test]
fn our_hold_ends_a_share_still_starting_in_its_call_only() {
    use teams_cli::calling::screencast::ScreenCapture;
    let starting = |queue: &OpQueue| {
        let (capture, frames, stopped) = ScreenCapture::for_tests();
        let share = PendingShare {
            queue: queue.clone(),
            media: (capture, frames),
        };
        (Some(share), stopped)
    };
    let call = ActiveCall::answered_for_tests(json!({}));
    let queue = call.queue().clone();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    assert!(end_share_now(&mut slot, None).is_none(), "nothing to end");

    let (share, stopped) = starting(&queue);
    slot.share_pending = share;
    assert!(share_waits_on(&slot, &queue));
    // A Hold of another call than the one shown ends nothing here.
    assert!(end_share_now(&mut slot, Some("another call")).is_none());
    assert!(!stopped.load(Ordering::SeqCst));
    let (ended, running) =
        end_share_now(&mut slot, None).expect("a share still starting ends with the hold");
    assert!(ended.same(&queue));
    assert!(!running, "it wasn't sent yet");
    assert!(slot.share_pending.is_none() && !share_waits_on(&slot, &queue));
    assert!(stopped.load(Ordering::SeqCst), "its capture stopped");

    let (share, stopped) = starting(&OpQueue::default());
    slot.share_pending = share;
    assert!(
        end_share_now(&mut slot, None).is_none(),
        "a share starting in another call isn't this one's"
    );
    assert!(slot.share_pending.is_some() && !stopped.load(Ordering::SeqCst));
}

/// TASK-1369: a share still starting ends with its call, however that ends:
/// its capture stops as the slot is let go. It goes on while its call is
/// anywhere in the slot (held for a waiting call, say), and another call's
/// end doesn't touch it.
#[test]
fn a_share_still_starting_ends_with_its_call() {
    use teams_cli::calling::screencast::ScreenCapture;
    let call = ActiveCall::answered_for_tests(json!({}));
    let (capture, frames, stopped) = ScreenCapture::for_tests();
    let mut slot = CallSlot {
        share_pending: Some(PendingShare {
            queue: call.queue().clone(),
            media: (capture, frames),
        }),
        active: Some(call),
        ..Default::default()
    };
    let goes_on = |slot: &mut CallSlot, why: &str| {
        end_share_of_a_gone_call(slot);
        assert!(slot.share_pending.is_some(), "{why}");
        assert!(!stopped.load(Ordering::SeqCst), "{why}");
    };
    goes_on(&mut slot, "its call is shown");
    let call = slot.active.take();
    slot.waiting_held = Some(call_waiting::Held::for_tests(call, None));
    slot.active = Some(ActiveCall::answered_for_tests(json!({})));
    goes_on(&mut slot, "its call is held for another");
    slot.active = None;
    goes_on(&mut slot, "the other call ended");

    // Its own call ends; another one is there already.
    slot.waiting_held = None;
    slot.active = Some(ActiveCall::answered_for_tests(json!({})));
    end_share_of_a_gone_call(&mut slot);
    assert!(slot.share_pending.is_none(), "nothing to share is left");
    assert!(stopped.load(Ordering::SeqCst), "its capture stopped");

    // Every holder of the slot asks as it lets go, before anything else.
    let src = include_str!("backend.rs");
    let at = src.find("impl Drop for CallSlotGuard<'_>").unwrap();
    let body = &src[at..at + src[at..].find("\n}\n").unwrap()];
    let asks = body.find("end_share_of_a_gone_call(&mut self.0)").unwrap();
    assert!(asks < body.find("publish_call_ids(").unwrap());
}

/// A video turned on waits only as long as its call's re-offer does: refused,
/// not sent or let go, or its call gone, nothing of it is left for a later
/// one, and the window doesn't take it for starting any more.
#[test]
fn a_video_turned_on_waits_no_longer_than_its_re_offer() {
    let call = ActiveCall::invited_for_tests(json!({ "links": {} }), None);
    let queue = call.queue().clone();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    slot.camera_starts.offered(&queue, true);
    assert!(slot.camera_starts.with_avatar(&queue));
    end_camera_starts_that_wait_no_more(&mut slot);
    assert!(!slot.camera_starts.any(), "its call waits for no answer");

    slot.camera_starts.offered(&OpQueue::default(), true);
    end_camera_starts_that_wait_no_more(&mut slot);
    assert!(!slot.camera_starts.any(), "its call is gone");
}

/// TASK-1220: a share whose start is still on its way when Hold is pressed
/// (its picker, a token, its turn in the call's queue) isn't offered to the
/// held call, nor started in a held meeting: Resume would send it.
#[test]
fn a_share_is_not_offered_to_a_call_we_hold() {
    let src = include_str!("backend.rs");
    let at = src.find("async fn offer_capture(").unwrap();
    let body = &src[at..at + src[at..].find("\n}\n").unwrap()];
    let pos = |s: &str| body.find(s).unwrap_or_else(|| panic!("{s}"));
    // A meeting's, looked at in the lock that starts it (what follows from
    // it: offer_capture_logic's on_turn and its test).
    let held = pos("held: c.is_held(),");
    assert!(held < pos("offer_capture_logic::on_turn("));
    assert!(pos("offer_capture_logic::on_turn(") < pos("call.start_share("));
    assert!(!body[held..pos("call.start_share(")].contains(".await"));
    // A 1:1 call's, looked at in the lock that offers it.
    let held = pos("&& !c.is_held()");
    assert!(pos("media_op(") < held && held < pos("Reoffer::Share(true)"));
    assert!(pos("Reoffer::Share(true)") < pos("stage_reoffer_share("));
}

/// TASK-1220: the call takes our screen after our hold ended the share that
/// was starting: nothing starts, and that call (by its queue) is told once
/// its answer is acknowledged, or its sharing line stays open with nothing
/// on it. One refused for glare isn't offered again.
#[test]
fn a_share_that_ended_before_its_answer_is_taken_back() {
    let src = include_str!("backend_calling.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let reply = body("pub(crate) async fn reoffer_reply(");
    let pos = |s: &str| reply.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(
        reply.contains("Ok(ReofferStep::ShareGone) => Ok((None, Some(false))),"),
        "sharing shows off"
    );
    assert!(pos("acknowledge_answer_request(") < pos("if let Some(queue) = share_gone"));
    assert!(pos("if let Some(queue) = share_gone") < pos("close_share_line(queue)"));
    // TASK-1369: whatever kept the share from starting (the consent, the
    // policy, a capture that doesn't start), asked once, of what came out.
    let line = pos("let line_open = step.as_ref().is_ok_and(ReofferStep::opens_share_line);");
    let gone = pos("let runs = matches!(result, Ok((_, Some(true))));");
    for kept in [
        "Ok(ReofferStep::StartShare(_)) if blocked =>",
        "Ok(ReofferStep::StartShare(_)) if !share_still_allowed() =>",
        ".start_share(capture, frames)",
    ] {
        assert!(line < pos(kept) && pos(kept) < gone, "{kept}");
    }
    // An earlier share's line still owed counts too: this answer settles it
    // (its share runs) or it's closed now, after the acknowledgement.
    let told = pos("let share_gone = ((line_open || line_owed) && !runs).then_some(queue);");
    let owed = pos("let line_owed = take_line_owed(slot, &queue);");
    assert!(gone < owed && owed < told);
    let glare = body("pub(crate) async fn resend_after_glare(");
    let pos = |s: &str| glare.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(pos("!share_waits_on(slot, queue)") < pos(".offer_media_op(&auth, change)"));
}

/// A share of ours that waits for the answer of the call of `queue`.
fn waits_on(slot: &mut CallSlot, queue: &OpQueue) {
    let (capture, frames, _) = teams_cli::calling::screencast::ScreenCapture::for_tests();
    slot.share_pending = Some(PendingShare {
        queue: queue.clone(),
        media: (capture, frames),
    });
}

/// TASK-1369: the line of a share that never ran is closed at once, unless
/// a newer share waits on that call: then it stays owed, and is closed when
/// that one comes to nothing (unanswered, refused, not sent: each lets the
/// waiting share go), once.
#[test]
fn a_line_left_open_is_closed_once_the_newer_share_fails() {
    let call = ActiveCall::answered_for_tests(json!({}));
    let queue = call.queue().clone();
    let mut slot = CallSlot {
        active: Some(call),
        ..Default::default()
    };
    assert!(line_closes_now(&mut slot, &queue), "nothing is in the way");
    assert!(slot.share_lines_owed.is_empty(), "nothing is owed");
    waits_on(&mut slot, &OpQueue::default());
    assert!(line_closes_now(&mut slot, &queue), "it waits elsewhere");

    waits_on(&mut slot, &queue);
    for _ in 0..2 {
        assert!(!line_closes_now(&mut slot, &queue), "a newer share waits");
        assert_eq!(slot.share_lines_owed.len(), 1, "owed, and only once");
    }
    assert!(share_lines_due(&mut slot).is_empty(), "it still waits");
    assert_eq!(slot.share_lines_owed.len(), 1, "it stays owed");

    slot.share_pending = None;
    let due = share_lines_due(&mut slot);
    assert!(
        due.len() == 1 && due[0].same(&queue),
        "the newer share came to nothing: the call is told now"
    );
    assert!(share_lines_due(&mut slot).is_empty(), "told once");
}

/// TASK-1369: a line owed is let go once a newer share runs on it (its
/// answer takes the debt) or its call is gone, and only that call's.
#[test]
fn a_line_owed_ends_with_the_newer_shares_start_or_its_call() {
    let call = ActiveCall::answered_for_tests(json!({}));
    let queue = call.queue().clone();
    let other = OpQueue::default();
    let mut slot = CallSlot {
        active: Some(call),
        share_lines_owed: vec![queue.clone(), other.clone()],
        ..Default::default()
    };
    assert!(take_line_owed(&mut slot, &queue), "it was owed");
    assert!(!take_line_owed(&mut slot, &queue), "not any more");
    assert_eq!(slot.share_lines_owed.len(), 1, "the other call's stays");
    assert!(share_lines_due(&mut slot).is_empty(), "that call is gone");
    assert!(slot.share_lines_owed.is_empty(), "nobody is left to tell");
}

/// TASK-1369: every holder of the slot closes the lines that are due as it
/// lets go, so no way a newer share fails can miss one; what is in the way
/// is looked at again in the lock that makes the request.
#[test]
fn a_line_owed_is_asked_for_each_time_the_slot_is_let_go() {
    let src = include_str!("backend.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let drops = body("impl Drop for CallSlotGuard<'_>");
    let gone = drops.find("end_share_of_a_gone_call(&mut self.0)").unwrap();
    let due = drops
        .find("for queue in share_lines_due(&mut self.0) {")
        .unwrap();
    assert!(gone < due, "a share whose call is gone waits no more");
    assert!(drops[due..].contains("runtime().spawn(close_share_line(queue));"));

    assert!(
        body("async fn close_share_line(").contains("tell_share_ended(queue, line_closes_now)")
    );
    let tell = body("async fn tell_share_ended(");
    let turn = tell.find("media_op_for(queue, |slot, queue| {").unwrap();
    let asks = turn + tell[turn..].find("asked = now(slot, queue);").unwrap();
    assert!(asks < tell.find("Reoffer::Share(false)").unwrap());

    let line = body("\nfn idle_line_on(");
    assert!(line.contains("starting || call.reoffer_pending() || call.glare_waiting()"));
    assert!(line.contains("idle_line(call.is_sharing(), waits)"));
}

/// TASK-1369: a share we ended ourselves (Hold, Stop) isn't reported as
/// refused, whichever way its re-offer comes to nothing: refused, given up
/// after glare, not offered again, or never answered. Each asks whether a
/// share still waited as it lets that one go.
#[test]
fn a_share_we_ended_isnt_reported_as_refused() {
    let src = include_str!("backend_calling.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let reply = body("pub(crate) async fn reoffer_reply(");
    let pos = |s: &str| reply.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(pos("let waited = pending.is_some();") < pos("call.take_reoffer_answer("));
    assert!(reply.contains(".or_else(|e| calling_logic::reoffer_error(failed, waited, e))"));
    let nothing = body("fn reoffer_came_to_nothing(");
    assert!(nothing.contains("reoffer_step(change, false, waited.then_some(()))"));
    for (name, ways) in [
        ("pub(crate) async fn reoffer_timed_out(", 1),
        ("pub(crate) async fn resend_after_glare(", 2),
    ] {
        let way = body(name);
        let asks = way.matches("slot.share_pending.take().is_some()").count();
        let says = way.matches("reoffer_came_to_nothing(qt, generation, change, waited)");
        assert_eq!((asks, says.count()), (ways, ways), "{name}");
    }
}

/// TASK-1220: a breakout room's main meeting (a local hold) ends our share
/// and really turns our camera off before its media is held.
#[test]
fn a_breakout_rooms_main_meeting_ends_our_share_and_camera_before_its_hold() {
    let src = include_str!("backend_calling.rs");
    let at = src.find("pub fn join_room_holding_main(").unwrap();
    let body = &src[at..at + src[at..].find("\n    }\n").unwrap()];
    let pos = |s: &str| body.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(pos("call.stop_share()") < pos("call.set_held(true)"));
    assert!(pos("call.set_camera(false, None)") < pos("call.set_held(true)"));
    assert!(pos("calling::set_call_sharing(false)") > pos("call.set_held(true)"));
    // TASK-1369: with a turn of its own, in the lock that ends it: a share
    // the meeting is still being told of doesn't show in the room's window
    // when it's through (it shows only as the latest turn).
    assert!(pos("call.stop_share()") < pos("SHARE_TURNS.fetch_add(1, Ordering::SeqCst);"));
    assert!(pos("SHARE_TURNS.fetch_add(1, Ordering::SeqCst);") < pos("drop(slot);"));
    let start = &src[src.find("fn share_kind(").unwrap()..];
    let shown = start
        .find("call_generation() == generation && SHARE_TURNS.load(Ordering::SeqCst) == turn;")
        .unwrap();
    assert!(
        shown
            < start
                .find("this.as_mut().show_call_sharing(true);")
                .unwrap()
    );
}

/// TASK-1220: the share's end goes to the call our hold ended it on, found
/// by its operations' queue wherever it is by then (held, a consult's first
/// call): never to the call shown when its task gets the lock (a consult's,
/// a waiting one's, one switched to), whose share it would end.
#[test]
fn the_shares_end_goes_to_the_held_call_wherever_it_is() {
    let src = include_str!("backend.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let end = body("async fn end_share_for_hold(");
    assert!(end.contains("stop_screen_on(queue)"));
    assert!(!end.contains("stop_screen()"));
    let stops = body("async fn stop_screen_on(");
    assert!(stops.contains("tell_share_ended(queue, |_, _| true)"));
    let on = format!("{stops}{}", body("async fn tell_share_ended("));
    assert_eq!(on.matches("media_by_queue(").count(), 3);
    assert!(on.contains("media_op_for(queue,"));
    assert!(on.contains("describe_call(&call)"));
    // Called by those names, not as the end of another's (the queue's own
    // call is asked by `offer_media_op(`).
    let calls = |name: &str| {
        on.match_indices(name)
            .any(|(i, _)| !on[..i].ends_with(|c: char| c == '_' || c.is_alphanumeric()))
    };
    for shown in [
        "MediaCall::of(",
        "shown_media(",
        "describe_of(",
        "media_op(",
    ] {
        assert!(!calls(shown), "{shown}");
    }
}

/// TASK-1220: a Hold press holds our media (the session's held flag: its
/// mic as silence, its video senders and gates shut) before anything is
/// awaited but the call slot, ahead of the share's end, the press lock,
/// the token and the service's answer; for every way in (the Hold button,
/// a consult, a waiting call: they all come through here).
#[test]
fn a_hold_press_holds_our_media_before_anything_is_awaited() {
    let src = include_str!("backend.rs");
    let body = |name: &str| {
        let at = src.find(name).unwrap_or_else(|| panic!("{name}"));
        &src[at..at + src[at..].find("\n}\n").unwrap()]
    };
    let set = body("async fn set_first_held_in(");
    let pos = |s: &str| set.find(s).unwrap_or_else(|| panic!("{s}"));
    let first_await = pos(".await");
    assert!(set[..first_await].ends_with("hold_media_at_press(expected)"));
    for later in [
        "HOLD_PRESS.lock()",
        "end_share_for_hold(",
        "answered_call_auth()",
        "media_op(",
    ] {
        assert!(pos("hold_media_at_press(") < pos(later), "{later}");
    }
    let press = body("async fn hold_media_at_press(");
    let p = |s: &str| press.find(s).unwrap_or_else(|| panic!("{s}"));
    assert_eq!(
        press[..p("call.set_held(true)")].matches(".await").count(),
        1
    );
    assert!(press[..p("call.set_held(true)")].contains("call_slot().lock().await"));
    // Pressed while a Resume was out (the call still held): looked at once
    // more when the Resume has answered, before the share's end.
    let again =
        set[pos("HOLD_PRESS.lock()")..].find("None if held => hold_media_at_press(expected).await");
    assert!(again.is_some_and(|i| pos("HOLD_PRESS.lock()") + i < pos("end_share_for_hold(")));
    // Refused or failed: what the press held goes again.
    assert!(pos("put_back_hold(press).await") > pos("media_op("));
    assert!(set.contains("if result.is_err()"));
    let back = body("async fn put_back_hold(");
    assert!(back.find("press.puts_back()").unwrap() < back.find("call.set_held(false)").unwrap());
    // A Resume never prepares while our hold is out.
    for resume in ["async fn set_first_held_in(", "async fn resume_if_idle("] {
        let b = body(resume);
        assert!(
            b.find("HOLD_PRESS.lock().await").unwrap() < b.find("media_op").unwrap(),
            "{resume}"
        );
    }
}

/// TASK-1220: a refused hold lets our media go again only when nothing held
/// the call meanwhile: a waiting call taken in between keeps it held.
#[test]
fn a_refused_hold_lets_our_media_go_unless_the_call_was_held_meanwhile() {
    let queue = OpQueue::default();
    let press = PressHold {
        queue: queue.clone(),
        epoch: queue.hold_epoch(),
    };
    assert!(press.puts_back());
    queue.force_hold();
    assert!(!press.puts_back());
}
