// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Help's addresses, long titles, the details' context, the masked log copy
//! and the operating system's name.

use super::*;

#[test]
fn help_addresses_are_under_the_repo() {
    let base = repo_url();
    assert_eq!(base, format!("https://github.com/{}", repo()));
    assert_eq!(ideas_url(), format!("{base}/discussions/categories/ideas"));
    assert!(docs_url().starts_with(&format!("{base}/blob/")));
    assert!(docs_url().ends_with("/docs/help"));
    assert_eq!(privacy_url(""), format!("{base}/blob/main/PRIVACY.md"));
    assert_eq!(
        privacy_url("feedback"),
        format!("{base}/blob/main/PRIVACY.md#feedback")
    );
}

#[test]
fn a_long_first_line_is_cut_to_eighty_characters() {
    let r = Report {
        text: format!("\n   \n{}\nsecond", "é".repeat(100)),
        ..Default::default()
    };
    let t = title(&r);
    assert_eq!(t, format!("Problem: {}…", "é".repeat(80)));
    let empty = Report::default();
    assert_eq!(title(&empty), "Problem: ");
    // Nothing typed: only the form, its title and the contact answer.
    let u = issue_url(&empty);
    assert!(!u.contains("what="), "{u}");
    assert!(u.contains("title=Problem%3A+"), "{u}");
}

#[test]
fn the_details_hold_the_context_and_skip_empty_fields() {
    let r = Report {
        context: "search words: alpha\nresults: 0\n\n".into(),
        files: vec!["plain-name.png".into()],
        share_logs: true,
        ..Default::default()
    };
    let t = details_text(&r, "", "Linux (x86_64)", "");
    assert!(!t.contains("Where in OST"), "{t}");
    assert!(!t.contains("OST version"), "{t}");
    assert!(t.contains("Operating system: Linux (x86_64)\n"), "{t}");
    assert!(
        t.contains("\nAdd more details:\nsearch words: alpha\nresults: 0\n"),
        "{t}"
    );
    assert!(t.contains("- plain-name.png\n"), "{t}");
    assert!(
        !t.contains("log files"),
        "no log section when there are no logs: {t}"
    );
}

#[test]
fn the_masked_copy_masks_every_line_and_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("ost-feedback-copy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let from = dir.join("ost.log");
    let to = dir.join("ost-masked.log");
    std::fs::write(
        &from,
        "INFO chat 19:abc_def@unq.gbl.spaces opened\nWARN mail pat@example.com \"Hello there\"\nGET https://x.test/a?sig=1\n",
    )
    .unwrap();
    copy_masked(&from, &to).unwrap();
    let out = std::fs::read_to_string(&to).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    assert!(lines[0].starts_with("INFO chat "), "{out}");
    assert!(lines[0].ends_with(" opened"), "{out}");
    assert!(!lines[0].contains("abc_def"), "{out}");
    assert!(
        lines[1].contains("<email>") && lines[1].contains("\"…\""),
        "{out}"
    );
    assert!(!out.contains("Hello there") && !out.contains("pat@"));
    assert!(lines[2].contains("https://x.test/a?…"), "{out}");
    let mode = std::fs::metadata(&to).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(copy_masked(&dir.join("absent.log"), &to).is_err());
    // A symlink in the copy's place is not written through.
    let target = dir.join("elsewhere.txt");
    std::fs::write(&target, "untouched").unwrap();
    let link = dir.join("linked.log");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert!(copy_masked(&from, &link).is_err());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "untouched");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_operating_system_names_its_architecture() {
    let os = os_name();
    assert!(
        os.ends_with(&format!(" ({})", std::env::consts::ARCH)),
        "{os}"
    );
    assert!(os.len() > std::env::consts::ARCH.len() + 3, "{os}");
    assert!(!os.contains('"'), "{os}");
}
