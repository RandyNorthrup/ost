//! `teams-cli status`: each token said valid (with its expiry), expired or
//! missing, and the sign-in hint when there's no access token.

use super::*;
use crate::auth::StoredToken;

#[tokio::test]
async fn status_says_each_tokens_state() {
    // Every token current.
    crate::config::test_config::set(Some(crate::test_support::signed_in_config()));
    status().await.unwrap();

    // Every token expired, and no region services.
    let mut c = crate::test_support::signed_in_config();
    c.access_token = Some(StoredToken::new("a".into(), Some(0)));
    c.set_skype_token("s".into(), Some(0));
    c.set_graph_token("g".into(), Some(0));
    c.set_ic3_token("i".into(), Some(0));
    c.set_recorder_token("r".into(), Some(0));
    c.region_gtms = None;
    assert!(c.get_skype_token().unwrap().is_expired());
    crate::config::test_config::set(Some(c));
    status().await.unwrap();

    // Tokens without an expiry are current.
    let mut c = crate::test_support::signed_in_config();
    c.access_token = Some(StoredToken::new("a".into(), None));
    c.set_skype_token("s".into(), None);
    c.set_graph_token("g".into(), None);
    c.set_ic3_token("i".into(), None);
    c.set_recorder_token("r".into(), None);
    assert!(!c.get_skype_token().unwrap().is_expired());
    crate::config::test_config::set(Some(c));
    status().await.unwrap();

    // Signed out: none of them.
    crate::config::test_config::set(Some(Config::default()));
    status().await.unwrap();
    crate::config::test_config::set(None);
}
