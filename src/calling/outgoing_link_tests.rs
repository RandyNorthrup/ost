// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::MeetingLink;

#[test]
fn channel_meeting_names_the_thread_and_post() {
    let c = MeetingLink::parse("https://teams.microsoft.com/l/meetup-join/19%3aekCPvoD9glVOIeBqbQQXdfV-vTnBPkGFtas97c_IYnA1%40thread.tacv2/1794372973956?context=%7b%22Tid%22%3a%222716d134-5614-4856-a48d-2002edd9a570%22%2c%22Oid%22%3a%224287e791-1b98-4963-8b94-281c50472683%22%7d").unwrap();
    assert_eq!(
        c.thread_id,
        "19:ekCPvoD9glVOIeBqbQQXdfV-vTnBPkGFtas97c_IYnA1@thread.tacv2"
    );
    assert_eq!(c.message_id, "1794372973956");
    assert!(
        MeetingLink::parse("https://teams.microsoft.com/l/meetup-join/19%3a%40thread.tacv2/1")
            .is_none()
    );
}

const LEGACY: &str = concat!(
    "https://teams.microsoft.com/l/meetup-join/",
    "19%3a0123456789abcdef0123456789abcdef%40thread.skype"
);

#[test]
fn legacy_channel_meeting_preserves_post_and_context() {
    let tenant = "11111111-1111-4111-8111-111111111111";
    let organizer = "22222222-2222-4222-8222-222222222222";
    let url = format!(
        "{LEGACY}/1700000000000?context=%7B%22Tid%22%3A%22{tenant}%22%2C%22Oid%22%3A%22{organizer}%22%7D"
    );
    let link = MeetingLink::parse_join(&url).unwrap();
    assert_eq!(
        link.thread_id,
        "19:0123456789abcdef0123456789abcdef@thread.skype"
    );
    assert_eq!(link.message_id, "1700000000000");
    assert_eq!(link.tenant_id.as_deref(), Some(tenant));
    assert_eq!(link.organizer_id.as_deref(), Some(organizer));
}

#[test]
fn legacy_channel_meeting_requires_a_channel_and_nonzero_post() {
    for post in ["", "0", "000", "abc", "1/2"] {
        assert!(MeetingLink::parse_join(&format!("{LEGACY}/{post}")).is_none());
    }
    for body in ["chat", "0123456789abcdef0123456789abcdeg"] {
        let chat = LEGACY.replace("0123456789abcdef0123456789abcdef", body);
        assert!(MeetingLink::parse_join(&format!("{chat}/1700000000000")).is_none());
    }
}
