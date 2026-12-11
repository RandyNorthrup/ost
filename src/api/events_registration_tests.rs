//! A new event's registration form.

use super::*;
use serde_json::json;

#[test]
fn registration_goes_only_with_questions() {
    assert_eq!(registration_info(&[]), Value::Null);
    let q = vec![json!({"type": "text", "question": "Company"})];
    let r = registration_info(&q);
    assert_eq!(r["questions"], json!(q));
    let p = &r["registrationProperties"];
    assert_eq!(p["isManualApprovalEnabled"], false);
    assert_eq!(p["isWaitlistEnabled"], false);
    assert_eq!(p["isRegistrationOpenTimeEnabled"], false);
    assert_eq!(p["registrationOpenTime"], json!({}));
}
