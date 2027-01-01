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
use crate::calling::global_shortcuts::fixture_tests::Bus;
use ashpd::zbus;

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
    assert!(keyring_store_off_tokio(None));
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
    assert!(
        file.contains("tokens_in_keyring = true"),
        "the file doesn't name the keyring"
    );
    assert!(!file.contains("secret"), "a token in the file");
    let kept = stored(&account);
    assert_eq!(kept.len(), 1);
    assert!(
        kept[0].contains("refresh-secret"),
        "the keyring's entry has no refresh-secret"
    );
    let back = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert!(
        back.refresh_token.as_deref() == Some("refresh-secret"),
        "not the refresh-secret refresh token"
    );
    assert!(
        back.access_token.unwrap().token == "aad-secret",
        "not the aad-secret access token"
    );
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
    assert!(
        stored(&account) == ["{\"refresh_token\":\"r\"}"],
        "not the entry set"
    );
    assert!(
        store.get().unwrap().as_deref() == Some("{\"refresh_token\":\"r\"}"),
        "the entry read back isn't the one set"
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
    assert!(
        back.refresh_token.as_deref() == Some("refresh-secret"),
        "not the refresh-secret refresh token"
    );
    // A save to a locked keyring is let in the same way.
    keyring("SetLocked", "True");
    back.refresh_token = Some("rotated-secret".into());
    back.save_to(&path, Some(&entry), false, &account).unwrap();
    let kept = stored(&account);
    assert!(
        kept.len() == 1 && kept[0].contains("rotated-secret"),
        "the keyring doesn't hold just rotated-secret"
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
    assert!(
        back.refresh_token.as_deref() == Some("refresh-secret"),
        "not the refresh-secret refresh token"
    );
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
    assert!(
        back.refresh_token.as_deref() == Some("refresh-secret"),
        "not the refresh-secret refresh token"
    );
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

/// TASK-1027: a work account's identity.
fn someone(oid: &str) -> crate::identity::AccountIdentity {
    crate::identity::AccountIdentity::work(oid, Some("tenant-fixture".into()), None, None)
}

/// The keyring is locked when the renewed tokens are saved (its prompt
/// dismissed: KeePassXC or KWallet locked with the screen). The file goes
/// on naming the keyring for the same account: this run carries on with
/// the renewed tokens without asking the keyring, a new start signs in with
/// the keyring's earlier copy, and once the keyring is unlocked the next
/// save puts the renewed ones in it.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_save_while_the_keyring_is_locked_keeps_the_accounts_earlier_sign_in() {
    let (_one, account, entry) = fresh("locked-save");
    let path = config_file("locked-save");
    let mut c = signed_in();
    c.identity = Some(someone("5b0e4c1a-2222-4b4b-8c8c-000000000001"));
    c.save_to(&path, Some(&entry), false, &account).unwrap();
    let mut c = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    keyring("SetLocked", "True");
    keyring("SetUnlockAnswer", "'dismiss'");
    c.refresh_token = Some("rotated-secret".into());
    c.save_to(&path, Some(&entry), false, &account).unwrap();
    let file = fs::read_to_string(&path).unwrap();
    assert!(
        file.contains("tokens_in_keyring = true"),
        "the file doesn't name the keyring"
    );
    assert_eq!(token_storage(), TokenStorage::KeyringLocked);
    let kept = stored(&account);
    assert!(
        kept.len() == 1 && kept[0].contains("refresh-secret"),
        "the keyring doesn't hold just refresh-secret"
    );
    // This run: the renewed tokens, the keyring not asked (it fails every
    // call now, so asking it would fail the load).
    keyring("SetRefusing", "True");
    let now = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert!(
        now.refresh_token.as_deref() == Some("rotated-secret"),
        "not the rotated-secret refresh token"
    );
    keyring("SetRefusing", "False");
    // A new start (nothing held), the keyring unlocked at its prompt: the
    // earlier copy.
    let held = memory_held(&account);
    memory_set(&account, None);
    keyring("SetUnlockAnswer", "'unlock'");
    let next = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    assert!(
        next.refresh_token.as_deref() == Some("refresh-secret"),
        "not the refresh-secret refresh token"
    );
    // Or this run, its next save after the keyring was unlocked.
    memory_hold(&account, held);
    let now = Config::load_from(&path, Some(&entry), false, &account).unwrap();
    now.save_to(&path, Some(&entry), false, &account).unwrap();
    let kept = stored(&account);
    assert!(
        kept.len() == 1 && kept[0].contains("rotated-secret"),
        "the keyring doesn't hold just rotated-secret"
    );
    assert!(memory_held(&account).is_none());
    assert_eq!(token_storage(), TokenStorage::Keyring);
}

/// Another account signs in to the profile while the keyring is locked,
/// or one whose identity isn't known: the next start never reads the
/// earlier account's copy that the locked keyring kept.
#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_save_while_the_keyring_is_locked_never_keeps_another_accounts_copy() {
    for (name, now) in [
        (
            "other",
            Some(someone("5b0e4c1a-2222-4b4b-8c8c-000000000003")),
        ),
        ("unknown", None),
    ] {
        let (_one, account, entry) = fresh(name);
        let path = config_file(name);
        let mut c = signed_in();
        c.identity = Some(someone("5b0e4c1a-2222-4b4b-8c8c-000000000002"));
        c.save_to(&path, Some(&entry), false, &account).unwrap();
        keyring("SetLocked", "True");
        keyring("SetUnlockAnswer", "'dismiss'");
        let mut theirs = signed_in();
        theirs.identity = now;
        theirs.refresh_token = Some("their-secret".into());
        theirs
            .save_to(&path, Some(&entry), false, &account)
            .unwrap();
        let file = fs::read_to_string(&path).unwrap();
        assert!(
            !file.contains("tokens_in_keyring"),
            "{name}: the file still names the keyring"
        );
        assert_eq!(token_storage(), TokenStorage::Memory);
        assert_eq!(stored(&account).len(), 1, "{name}: the earlier copy stays");
        memory_set(&account, None);
        keyring("SetUnlockAnswer", "'unlock'");
        let next = Config::load_from(&path, Some(&entry), false, &account).unwrap();
        assert!(
            next.refresh_token.is_none(),
            "{name}: another person's token was taken"
        );
    }
}

/// A sign-in renewed after the session's message bus was restarted under
/// OST, with the keyring on it, is in the keyring, and signing out removes
/// it; the same after a restart of the keyring alone.
#[tokio::test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs dbus-daemon and Python's D-Bus bindings (the Coverage job's fixtures)"
)]
async fn the_keyring_is_there_again_after_the_message_bus_was_restarted() {
    let Some(dir) = crate::test_support::own_session(
        "config::fixture_tests::the_keyring_is_there_again_after_the_message_bus_was_restarted",
    ) else {
        return;
    };
    let mut bus = Bus::start_in(dir).await;
    let daemon = keyring_on(&bus).await;
    // (Alone in a process of its own: no other test to keep out while it waits.)
    let (one, account, entry) = fresh("restarted");
    drop(one);
    SecretStore::set(&entry, "before").expect("saved");
    assert_eq!(stored(&account), ["before"]);
    drop(daemon);
    bus.stop().await;
    assert!(SecretStore::get(&entry).is_err(), "no keyring");
    bus.start_again().await;
    // (The stand-in keeps nothing over its end.)
    let again = |renewed: &str| {
        assert_eq!(SecretStore::get(&entry), Ok(None), "before {renewed}");
        SecretStore::set(&entry, renewed).expect(renewed);
        assert_eq!(stored(&account), [renewed]);
        assert_eq!(SecretStore::get(&entry), Ok(Some(renewed.to_owned())));
        SecretStore::delete(&entry).expect(renewed);
        assert!(stored(&account).is_empty(), "after {renewed}");
    };
    let daemon = keyring_on(&bus).await;
    again("renewed after the bus");
    drop(daemon);
    let _daemon = keyring_on(&bus).await;
    again("renewed after the keyring");
}

/// The fixtures' keyring on `bus`; it ends when it's dropped.
struct Daemon(std::process::Child);

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn keyring_on(bus: &Bus) -> Daemon {
    let root = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let daemon = std::process::Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/coverage/mock_secret_service.py"))
        .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
        .spawn()
        .expect("python3 with the D-Bus bindings");
    let daemon = Daemon(daemon);
    let c = bus.connect().await;
    let names = zbus::fdo::DBusProxy::new(&c).await.expect("the bus");
    let name = zbus::names::BusName::try_from("org.freedesktop.secrets").unwrap();
    for _ in 0..200 {
        if names.name_has_owner(name.clone()).await.unwrap_or(false) {
            return daemon;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("the stand-in keyring didn't come up");
}
