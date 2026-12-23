// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The sign-in kept in a real desktop keyring: the device fixtures'
//! (tools/coverage/fixtures.sh) Secret Service, mock_secret_service.py,
//! reached through keyring's own store (keyring-core, the zbus Secret
//! Service store, an encrypted session), as on a Linux desktop. The tests
//! lock it, dismiss its unlock prompt, lose its entries and break it
//! through its org.ost.MockSecrets interface. Ignored unless built for the
//! Coverage workflow (`--cfg ost_coverage`), which starts the fixtures
//! first; elsewhere, start them and run with `--include-ignored`.

use super::*;

/// The keyring is one for the whole run: one test at a time sets it.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The fixture keyring's control interface: `method(args…)` through
/// python3-dbus (which the fixtures need anyway), its answer as text.
fn keyring(method: &str, args: &str) -> String {
    let script = format!(
        "import dbus; k = dbus.Interface(dbus.SessionBus().get_object('org.freedesktop.secrets', '/org/ost/MockSecrets'), 'org.ost.MockSecrets'); r = k.{method}({args}); print('' if r is None else '\\n'.join(map(str, r)))"
    );
    let out = std::process::Command::new("python3")
        .args(["-I", "-c", &script])
        .output()
        .expect("python3 (start tools/coverage/fixtures.sh first)");
    assert!(
        out.status.success(),
        "MockSecrets.{method}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A test's own entry in the keyring, the keyring as a fresh one: open,
/// unlocking when asked, nothing in it.
fn fresh(name: &str) -> (std::sync::MutexGuard<'static, ()>, String, keyring::Entry) {
    let guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    keyring("Reset", "");
    keyring_store_off_tokio();
    let account = format!("test-{name}-{}", uuid::Uuid::new_v4().simple());
    let entry = keyring::Entry::new(KEYRING_SERVICE, &account).expect("the keyring's store");
    (guard, account, entry)
}

/// What the keyring holds for `account`, read without unlocking it.
fn stored(account: &str) -> Vec<String> {
    let found = keyring(
        "Stored",
        &format!("{{'service': '{KEYRING_SERVICE}', 'username': '{account}'}}"),
    );
    found.lines().map(str::to_string).collect()
}

fn signed_in() -> Config {
    Config {
        access_token: Some(StoredToken::new("aad-secret".into(), Some(3600))),
        refresh_token: Some("refresh-secret".into()),
        skype_token: Some(StoredToken::new("skype-secret".into(), Some(3600))),
        ..Default::default()
    }
}

fn config_file(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "ost-keyring-fixture-{name}-{}",
        uuid::Uuid::new_v4().simple()
    ));
    fs::create_dir_all(&d).unwrap();
    d.join("config.toml")
}

/// A sign-in saved to the keyring is in the keyring only, sealed over the
/// encrypted session, and reads back whole.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_sign_in_saved_to_the_desktop_keyring_reads_back_from_it() {
    let (_one, account, entry) = fresh("saved");
    let path = config_file("saved");
    signed_in()
        .save_to(&path, Some(&entry), false, &account)
        .unwrap();
    let file = fs::read_to_string(&path).unwrap();
    assert!(file.contains("tokens_in_keyring = true"), "{file}");
    assert!(!file.contains("secret"), "a token in the file: {file}");
    let kept = stored(&account);
    assert_eq!(kept.len(), 1);
    assert!(kept[0].contains("refresh-secret"), "{kept:?}");
    let back = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert_eq!(back.refresh_token.as_deref(), Some("refresh-secret"));
    assert_eq!(back.access_token.unwrap().token, "aad-secret");
    assert_eq!(token_storage(), TokenStorage::Keyring);
}

/// The profile's own keyring entry, as a run opens it (`open_secret_store`:
/// OST's service and the profile's account), is the desktop keyring's.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_run_opens_the_profiles_entry_in_the_desktop_keyring() {
    let (_one, _, _) = fresh("opened");
    let account = keyring_account();
    let store = open_secret_store().expect("the desktop keyring");
    assert_eq!(store.get(), Ok(None));
    store.set("{\"refresh_token\":\"r\"}").unwrap();
    assert_eq!(stored(&account), ["{\"refresh_token\":\"r\"}"]);
    assert_eq!(
        store.get().unwrap().as_deref(),
        Some("{\"refresh_token\":\"r\"}")
    );
    store.delete().unwrap();
    assert!(stored(&account).is_empty());
    // (Deleting what isn't there is no error.)
    store.delete().unwrap();
}

/// A locked keyring asks to be unlocked; answered, the sign-in loads.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_locked_keyring_unlocked_at_its_prompt_loads_the_sign_in() {
    let (_one, account, entry) = fresh("unlocked");
    let path = config_file("unlocked");
    signed_in()
        .save_to(&path, Some(&entry), false, &account)
        .unwrap();
    keyring("SetLocked", "True");
    let mut back = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert_eq!(back.refresh_token.as_deref(), Some("refresh-secret"));
    // A save to a locked keyring is let in the same way.
    keyring("SetLocked", "True");
    back.refresh_token = Some("rotated-secret".into());
    back.save_to(&path, Some(&entry), false, &account).unwrap();
    let kept = stored(&account);
    assert!(
        kept.len() == 1 && kept[0].contains("rotated-secret"),
        "{kept:?}"
    );
    assert_eq!(token_storage(), TokenStorage::Keyring);
}

/// A locked keyring whose prompt is dismissed fails the load: the sign-in
/// isn't taken for gone, and stays where it was in the keyring and the
/// file, to load once the keyring is unlocked.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_locked_keyring_whose_prompt_is_dismissed_fails_the_load_and_keeps_the_sign_in() {
    let (_one, account, entry) = fresh("dismissed");
    let path = config_file("dismissed");
    signed_in()
        .save_to(&path, Some(&entry), false, &account)
        .unwrap();
    let file = fs::read_to_string(&path).unwrap();
    keyring("SetLocked", "True");
    keyring("SetUnlockAnswer", "'dismiss'");
    let e = Config::load_from(&path, Some(&entry), false, &account).unwrap_err();
    assert!(e.to_string().contains("Could not read the keyring"), "{e}");
    assert_eq!(fs::read_to_string(&path).unwrap(), file);
    assert_eq!(stored(&account).len(), 1);
    // A run without a keyring (OST_NO_KEYRING=1) can't read it either: it
    // starts signed out, and leaves both copies as they are.
    let c = Config::load_from(&path, Some(&entry), true, &account).unwrap();
    assert!(c.refresh_token.is_none());
    assert_eq!(fs::read_to_string(&path).unwrap(), file);
    keyring("SetUnlockAnswer", "'unlock'");
    let back = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert_eq!(back.refresh_token.as_deref(), Some("refresh-secret"));
}

/// A keyring that fails every call (its daemon broken) fails the load the
/// same way: an error, not a sign-out.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_broken_keyring_fails_the_load_rather_than_sign_out() {
    let (_one, account, entry) = fresh("broken");
    let path = config_file("broken");
    signed_in()
        .save_to(&path, Some(&entry), false, &account)
        .unwrap();
    keyring("SetRefusing", "True");
    let e = Config::load_from(&path, Some(&entry), false, &account).unwrap_err();
    assert!(e.to_string().contains("Could not read the keyring"), "{e}");
    keyring("SetRefusing", "False");
    let back = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert_eq!(back.refresh_token.as_deref(), Some("refresh-secret"));
}

/// A sign-in gone from the keyring (removed by hand, or another keyring)
/// reads as signed out, with no error.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_sign_in_lost_from_the_keyring_reads_as_signed_out() {
    let (_one, account, entry) = fresh("lost");
    let path = config_file("lost");
    signed_in()
        .save_to(&path, Some(&entry), false, &account)
        .unwrap();
    keyring(
        "Forget",
        &format!("{{'service': '{KEYRING_SERVICE}', 'username': '{account}'}}"),
    );
    let c = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert!(c.refresh_token.is_none() && c.access_token.is_none());
}

/// Signing out while the keyring is locked (its prompt dismissed): the
/// keyring's copy can't be removed, but the file no longer names the
/// keyring, so that copy never signs the account in again.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_sign_out_while_the_keyring_is_locked_stays_signed_out() {
    let (_one, account, entry) = fresh("signout");
    let path = config_file("signout");
    let mut c = signed_in();
    c.save_to(&path, Some(&entry), false, &account).unwrap();
    c.tokens_in_keyring = true;
    keyring("SetLocked", "True");
    keyring("SetUnlockAnswer", "'dismiss'");
    c.access_token = None;
    c.refresh_token = None;
    c.skype_token = None;
    c.save_to(&path, Some(&entry), false, &account).unwrap();
    assert_eq!(
        stored(&account).len(),
        1,
        "the locked keyring kept its copy"
    );
    keyring("SetUnlockAnswer", "'unlock'");
    let next = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert!(next.refresh_token.is_none() && next.access_token.is_none());
}
