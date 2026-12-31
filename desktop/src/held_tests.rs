// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The held messages' file and the outbox handover (TASK-1083).

use super::*;
use serde_json::json;

fn dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ost-held-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn items_need_an_id() {
    let items = parse(r#"[{"id":"1","text":"a"},{"text":"no id"},{"id":" "},{"id":"2"}]"#).unwrap();
    assert_eq!(
        items.iter().filter_map(id_of).collect::<Vec<_>>(),
        ["1", "2"]
    );
    assert_eq!(
        parse(r#"{"1":{"text":"a"}}"#),
        None,
        "drafts.json's shape isn't a held list"
    );
    assert_eq!(parse("not json"), None);
}

#[test]
fn an_item_the_outbox_holds_is_dropped_one_it_doesnt_stays() {
    let items = vec![
        json!({"id": "111", "text": "went"}),
        json!({"id": "222", "text": "waits"}),
    ];
    let kept = not_handed_over(items, &["111".to_string(), "999".to_string()]);
    assert_eq!(kept, vec![json!({"id": "222", "text": "waits"})]);
}

#[test]
fn saved_whole_read_back_and_an_empty_list_removes_the_file() {
    let d = dir("save");
    let f = d.join("held.json");
    assert_eq!(load(&f), Loaded::Nothing);
    let items = vec![json!({"id": "1", "chat": "19:a@thread.v2", "text": "hi"})];
    save(&f, &items).unwrap();
    assert_eq!(load(&f), Loaded::Items(items));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&f).unwrap().permissions().mode() & 0o077,
            0,
            "owner-only"
        );
    }
    save(&f, &[]).unwrap();
    assert!(!f.exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_unreadable_file_is_kept_as_it_is() {
    let d = dir("bad");
    let f = d.join("held.json");
    std::fs::write(&f, "{ half").unwrap();
    assert_eq!(load(&f), Loaded::Unreadable);
    let _ = std::fs::remove_dir_all(&d);
}

// Somebody signed in while a held message's pictures went up: it goes
// nowhere (a rich message's finish_rich, a clip's and files' own checks), so
// its held item, read again at that sign-in, mustn't be let go.
#[test]
fn a_message_from_before_a_sign_in_lets_go_of_nothing() {
    let id = || Some("123".to_string());
    assert_eq!(done_with(id(), 4, 4), id());
    assert_eq!(done_with(id(), 4, 5), None, "signed in since");
    assert_eq!(done_with(None, 4, 4), None, "it wasn't a held one");
}

#[test]
fn the_preset_id_goes_to_its_own_conversation_once() {
    preset_client_message_id("19:held-preset-a@thread.v2", "123");
    assert_eq!(
        take_client_message_id("19:held-preset-b@thread.v2"),
        None,
        "another chat's send doesn't take it"
    );
    assert_eq!(preset_for("19:held-preset-b@thread.v2"), None);
    assert_eq!(
        preset_for("19:held-preset-a@thread.v2").as_deref(),
        Some("123"),
        "asked for, and still there to take"
    );
    assert_eq!(
        take_client_message_id("19:held-preset-a@thread.v2").as_deref(),
        Some("123")
    );
    assert_eq!(
        take_client_message_id("19:held-preset-a@thread.v2"),
        None,
        "only the first message"
    );
    preset_client_message_id("19:held-preset-a@thread.v2", "124");
    preset_client_message_id("19:held-preset-a@thread.v2", "");
    assert_eq!(
        take_client_message_id("19:held-preset-a@thread.v2"),
        None,
        "cleared after the send"
    );
    // After a picture upload: the message goes under its id, and a send
    // that didn't take it (refused) leaves nothing for the next one.
    let held = ("19:held-preset-a@thread.v2".to_string(), "125".to_string());
    let took = send_as(Some(&held), || {
        take_client_message_id("19:held-preset-a@thread.v2")
    });
    assert_eq!(took.as_deref(), Some("125"));
    send_as(Some(&held), || ());
    assert_eq!(
        take_client_message_id("19:held-preset-a@thread.v2"),
        None,
        "a refused send left its id for the next message"
    );
    assert_eq!(
        send_as(None, || take_client_message_id(
            "19:held-preset-a@thread.v2"
        )),
        None
    );
}

#[test]
fn a_file_gone_is_named() {
    let d = dir("gone");
    let here = d.join("here.pdf");
    std::fs::write(&here, b"x").unwrap();
    let here = here.to_string_lossy().into_owned();
    let gone = d.join("gone.pdf").to_string_lossy().into_owned();
    assert_eq!(
        missing(
            &Leads::new(),
            "1",
            &[here.clone(), format!("file://{gone}"), String::new()]
        ),
        [format!("file://{gone}")]
    );
    assert!(missing(&Leads::new(), "1", &[format!("file://{here}")]).is_empty());
    let _ = std::fs::remove_dir_all(&d);
}

// TASK-1083: an unreadable held file is kept as it
// is and never written over in that sign-in; another account's file read
// next (none there) is written as usual.
/// A folder with your files in it (`report.pdf`, `notes.pdf` and `link.pdf`,
/// a link to `kept/report.pdf`) and one of yours elsewhere (`secret`), and a
/// held message "1" with the three attached.
struct Attached {
    dir: std::path::PathBuf,
    leads: Leads,
}

impl Attached {
    fn new(name: &str) -> Self {
        let dir = dir(name);
        std::fs::create_dir_all(dir.join("kept")).unwrap();
        for f in ["report.pdf", "notes.pdf", "kept/report.pdf", "secret"] {
            std::fs::write(dir.join(f), f).unwrap();
        }
        std::os::unix::fs::symlink(dir.join("kept/report.pdf"), dir.join("link.pdf")).unwrap();
        let mut me = Self {
            dir,
            leads: Leads::new(),
        };
        me.write(&["report.pdf", "notes.pdf", "link.pdf"]);
        me
    }
    fn path(&self, f: &str) -> String {
        self.dir.join(f).to_string_lossy().into_owned()
    }
    fn item(&self, files: &[&str]) -> serde_json::Value {
        let files: Vec<String> = files.iter().map(|f| self.path(f)).collect();
        json!([{ "id": "1", "message": { "text": "hi", "files": files } }])
    }
    /// The held file written with `files`, as set_held writes it.
    fn write(&mut self, files: &[&str]) {
        let text = with_leads(&self.item(files).to_string(), &mut self.leads);
        save(&self.dir.join("held.json"), &parse(&text).unwrap()).unwrap();
    }
    /// OST closed and started again.
    fn restart(&mut self) {
        let Loaded::Items(items) = load(&self.dir.join("held.json")) else {
            panic!("not read");
        };
        self.leads = read_leads(&items);
    }
    /// A link to `secret` in the place of `f`.
    fn swap(&self, f: &str) {
        std::fs::remove_file(self.dir.join(f)).unwrap();
        std::os::unix::fs::symlink(self.dir.join("secret"), self.dir.join(f)).unwrap();
    }
    /// A link in the place of the folder `kept`, to another with a file of
    /// yours of the same name.
    fn swap_folder(&self) {
        std::fs::create_dir(self.dir.join("other")).unwrap();
        std::fs::write(self.dir.join("other/report.pdf"), "secret").unwrap();
        std::fs::rename(self.dir.join("kept"), self.dir.join("was")).unwrap();
        std::os::unix::fs::symlink(self.dir.join("other"), self.dir.join("kept")).unwrap();
    }
    fn missing(&self, files: &[&str]) -> Vec<String> {
        let paths: Vec<String> = files.iter().map(|f| self.path(f)).collect();
        missing(&self.leads, "1", &paths)
            .iter()
            .map(|p| p.rsplit('/').next().unwrap().to_string())
            .collect()
    }
    fn stands(&self, f: &str) -> bool {
        stands(&self.leads, "1", &self.path(f))
    }
    /// What an upload of `f` begun now reads, `then` done once it's open;
    /// None when it's refused.
    fn read(&self, f: &str, then: impl Fn(&Self)) -> Option<String> {
        let mut file = opened(&self.leads, "1", &self.path(f)).ok()?;
        then(self);
        let mut text = String::new();
        std::io::Read::read_to_string(&mut file, &mut text).unwrap();
        Some(text)
    }
}

impl Drop for Attached {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

// Somebody who may write in a held file's folder puts a link to another of
// your files in its place while OST is closed: at the restart that file
// counts as gone, a plain one and a link's new target alike. One you edited
// and a link that still leads where it did are as they were.
#[test]
fn a_held_file_that_leads_elsewhere_is_gone_at_the_restart() {
    let mut a = Attached::new("leads-restart");
    std::fs::write(a.dir.join("notes.pdf"), "edited").unwrap();
    a.restart();
    let all = ["report.pdf", "notes.pdf", "link.pdf"];
    assert_eq!(a.missing(&all), Vec::<String>::new());
    a.swap("report.pdf");
    a.restart();
    assert_eq!(a.missing(&all), ["report.pdf"]);
    a.swap("link.pdf");
    a.restart();
    assert_eq!(a.missing(&all), ["report.pdf", "link.pdf"]);
}

// The same between the restart and its upload.
#[test]
fn a_held_file_that_leads_elsewhere_doesnt_stand_before_its_upload() {
    let mut a = Attached::new("leads-send");
    a.restart();
    assert_eq!(a.missing(&["report.pdf"]), Vec::<String>::new());
    assert!(a.stands("report.pdf") && a.stands("link.pdf"));
    a.swap("report.pdf");
    assert!(!a.stands("report.pdf"), "a link in its place is sent");
    assert!(a.stands("link.pdf"));
    a.swap_folder();
    assert!(!a.stands("link.pdf"), "its folder is another one now");
    std::fs::remove_file(a.dir.join("link.pdf")).unwrap();
    assert!(!a.stands("link.pdf"), "not there");
    assert!(!a.stands("secret"), "not one of its files");
    // (Asked at the restore, that's its recording: only whether it's there.)
    assert_eq!(a.missing(&["secret", "no.mp4"]), ["no.mp4"]);
}

// And between that check and the read: what's asked is the file that's open,
// and that one is read, whatever is put in its path's place meanwhile.
#[test]
fn a_held_file_is_read_from_the_one_that_was_asked_for() {
    let mut a = Attached::new("leads-read");
    a.restart();
    let swapped = a.read("report.pdf", |a| a.swap("report.pdf"));
    assert_eq!(swapped.as_deref(), Some("report.pdf"));
    assert_eq!(a.read("report.pdf", |_| ()), None, "the link is read");
    let swapped = a.read("link.pdf", Attached::swap_folder);
    assert_eq!(swapped.as_deref(), Some("kept/report.pdf"));
    assert_eq!(a.read("link.pdf", |_| ()), None, "another folder's file");
    std::fs::write(a.dir.join("notes.pdf"), "edited").unwrap();
    assert_eq!(a.read("notes.pdf", |_| ()).as_deref(), Some("edited"));
    std::fs::remove_file(a.dir.join("notes.pdf")).unwrap();
    assert_eq!(a.read("notes.pdf", |_| ()), None, "not there");
    // (Not known where it led: not read at all.)
    let b = Attached::new("leads-read-unknown");
    let bare = b.item(&["report.pdf", "link.pdf"]);
    let b = Attached {
        dir: b.dir.clone(),
        leads: read_leads(bare.as_array().unwrap()),
    };
    assert_eq!(b.read("report.pdf", |_| ()), None, "a file nobody noted");
    assert_eq!(b.read("link.pdf", |_| ()), None, "a link nobody noted");
}

// The same while somebody swaps the two all the time: each try reads the
// file it was held with, or nothing. Never the other one.
#[test]
fn a_held_files_swap_at_any_moment_never_reads_the_other_one() {
    let mut a = Attached::new("leads-race");
    a.restart();
    let (own, place) = (a.dir.join("own"), a.dir.join("report.pdf"));
    std::fs::hard_link(&place, &own).unwrap();
    let (secret, next) = (a.dir.join("secret"), a.dir.join("next"));
    let over = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            while !over.load(std::sync::atomic::Ordering::Relaxed) {
                std::os::unix::fs::symlink(&secret, &next).unwrap();
                std::fs::rename(&next, &place).unwrap();
                std::fs::hard_link(&own, &next).unwrap();
                std::fs::rename(&next, &place).unwrap();
            }
        });
        let (mut read, mut refused, mut other) = (0, 0, None);
        let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while other.is_none()
            && (read < 200 || refused < 200 || read + refused < 20_000)
            && std::time::Instant::now() < end
        {
            match a.read("report.pdf", |_| ()).as_deref() {
                Some("report.pdf") => read += 1,
                None => refused += 1,
                Some(t) => other = Some(t.to_string()),
            }
        }
        over.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(other, None, "read after {read} times its own");
        assert!(read > 0 && refused > 0, "{read} read, {refused} refused");
    });
}

// A pipe in a held file's place: refused, and not waited for (opening one
// waits for its writer, and the send with it).
#[test]
fn a_pipe_in_a_held_files_place_is_refused_at_once() {
    let mut a = Attached::new("leads-pipe");
    a.restart();
    std::fs::remove_file(a.dir.join("notes.pdf")).unwrap();
    let pipe = std::ffi::CString::new(a.path("notes.pdf")).unwrap();
    // SAFETY: mkfifo with a NUL-terminated path; its result is checked.
    assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
    let (said, answer) = std::sync::mpsc::channel();
    let (leads, path) = (a.leads.clone(), a.path("notes.pdf"));
    std::thread::spawn(move || said.send(opened(&leads, "1", &path).is_err()));
    let refused = answer.recv_timeout(std::time::Duration::from_secs(20));
    assert_eq!(refused, Ok(true), "taken, or waited for (Timeout)");
}

// The held file is written again on every change: where a file led when it
// was held stays as it was. Taken out and attached again, it's a new one.
#[test]
fn a_later_write_keeps_where_a_held_file_led() {
    let mut a = Attached::new("leads-write");
    a.restart();
    a.swap("report.pdf");
    a.write(&["report.pdf", "notes.pdf"]);
    assert!(
        !a.stands("report.pdf"),
        "taken for the file it was held with"
    );
    a.restart();
    assert_eq!(a.missing(&["report.pdf", "notes.pdf"]), ["report.pdf"]);
    a.write(&["notes.pdf"]);
    a.write(&["report.pdf", "notes.pdf"]);
    assert!(a.stands("report.pdf"), "attached again as it is now");
}

// Not there when it was held (or written without where it led): what is at
// its path later isn't taken for it, a file or a link, nor one of yours
// that a link in a folder's place leads to; at no later write or start
// either. Attached again, it's a new one.
#[test]
fn a_held_file_not_known_where_it_led_is_never_taken() {
    let mut a = Attached::new("leads-unknown");
    let all = ["report.pdf", "link.pdf"];
    let bare = a.item(&all);
    a.leads = read_leads(bare.as_array().unwrap());
    assert!(!a.stands("report.pdf") && !a.stands("link.pdf"));
    assert_eq!(a.missing(&all), all);
    let mut b = Attached::new("leads-late");
    std::fs::remove_file(b.dir.join("kept/report.pdf")).unwrap();
    b.leads = Leads::new();
    b.write(&["kept/report.pdf"]);
    b.restart();
    assert!(!b.stands("kept/report.pdf"), "nothing there yet");
    // Its folder is a link to another one now, with a file of yours.
    b.swap_folder();
    let late = ["kept/report.pdf"];
    for when in ["at the restore", "at Send", "after another write"] {
        assert_eq!(b.missing(&late), ["report.pdf"], "{when}");
        assert!(!b.stands(late[0]), "{when}");
        assert_eq!(b.read(late[0], |_| ()), None, "{when}");
        b.write(&late);
        b.restart();
    }
    b.write(&[]);
    b.write(&late);
    assert!(b.missing(&late).is_empty(), "attached again as it is now");
}

// A name may end in a space. The message has "report ", and beside it is
// "report", a link to another of your files: only the first goes, as the box
// has it, and the second is neither read for it nor taken into its box. (A
// message of this run only, held nowhere, has its files as any message.)
#[test]
fn a_held_file_is_known_by_its_whole_name() {
    let mut a = Attached::new("leads-letter");
    std::fs::write(a.dir.join("report "), "report ").unwrap();
    std::os::unix::fs::symlink(a.dir.join("secret"), a.dir.join("report")).unwrap();
    a.write(&["report ", "notes.pdf"]);
    a.restart();
    let sent = [a.path("report "), a.path("notes.pdf")].join("\n");
    let read = |line: &str| {
        let file = opened(&a.leads, "1", line).ok()?;
        std::io::read_to_string(file).ok()
    };
    let went: Vec<_> = crate::link_gate::file_lines(&sent).map(read).collect();
    assert_eq!(went, ["report ", "notes.pdf"].map(|f| Some(f.to_string())));
    assert!(a.missing(&["report "]).is_empty() && a.stands("report "));
    assert_eq!(a.read("report", |_| ()), None, "the link beside it is read");
    assert!(!a.stands("report"), "the link beside it comes back");
    let other = a.path("report");
    assert!(opened(&a.leads, "2", &other).is_ok() && stands(&a.leads, "2", &other));
}

#[test]
fn an_unreadable_file_stops_its_own_writes_only() {
    use std::sync::atomic::AtomicBool;
    let d = dir("writable");
    let a = d.join("held-a.json");
    let b = d.join("held-b.json");
    std::fs::write(&a, b"{not json").unwrap();
    let writable = AtomicBool::new(true);
    assert!(read_for_sign_in(&a, &[], &writable).is_empty());
    assert!(!write_for_sign_in(&a, r#"[{"id":"1"}]"#, &writable));
    assert_eq!(std::fs::read(&a).unwrap(), b"{not json", "written over");
    // B signs in: no file of its own.
    assert!(read_for_sign_in(&b, &[], &writable).is_empty());
    assert!(
        write_for_sign_in(&b, r#"[{"id":"2"}]"#, &writable),
        "B's held messages refused after A's unreadable file"
    );
    assert_eq!(read_for_sign_in(&b, &[], &writable).len(), 1);
    // The outbox has it under its id: dropped, and the file written so.
    assert!(read_for_sign_in(&b, &["2".to_string()], &writable).is_empty());
    assert!(!b.exists());
}

/// A tracing writer into a shared buffer.
#[derive(Clone, Default)]
struct Lines(std::sync::Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Lines {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// What a held file says never reaches the log, whatever goes wrong with it:
// one that can't be read, and one that can't be written (a folder in its
// place), at every level.
#[test]
fn a_held_messages_text_never_reaches_the_log() {
    use std::sync::atomic::AtomicBool;
    let d = dir("log");
    let secret = "meet me at the harbour";
    let bad = d.join("held-bad.json");
    std::fs::write(&bad, format!("[{{\"id\":\"1\",\"text\":\"{secret}\"")).unwrap();
    let folder = d.join("held-folder.json");
    std::fs::create_dir_all(folder.join("x")).unwrap();
    let good = d.join("held.json");
    let items = format!(r#"[{{"id":"1","text":"{secret}"}},{{"id":"2","text":"{secret}"}}]"#);
    let out = Lines::default();
    let sink = out.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new("trace"))
        .with_writer(move || sink.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let writable = AtomicBool::new(true);
        assert!(read_for_sign_in(&bad, &[], &writable).is_empty());
        writable.store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(!write_for_sign_in(&folder, &items, &writable));
        assert!(write_for_sign_in(&good, &items, &writable));
        assert_eq!(read_for_sign_in(&good, &["1".into()], &writable).len(), 1);
    });
    let log = String::from_utf8_lossy(&out.0.lock().unwrap()).to_string();
    assert!(log.contains("held messages file can't be read"), "{log}");
    assert!(log.contains("couldn't save the held messages"), "{log}");
    assert!(!log.contains("harbour"), "{log}");
    let _ = std::fs::remove_dir_all(&d);
}
