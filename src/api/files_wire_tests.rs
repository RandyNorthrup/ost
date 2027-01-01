// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a message with files is on the wire, byte for byte. One without a
//! post's fields, other channels or a time goes as it always has (written
//! against main before the post's fields came, TASK-1030): only its
//! clientmessageid differs from one send to the next.

use super::*;
use crate::test_support::MockServer;
use serde_json::json;

const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";

/// The requests' bodies as sent, each with its own clientmessageid as `ID`.
fn bodies(server: &MockServer) -> Vec<String> {
    server
        .requests_to(&format!("{CHAT}/v1/users/ME/conversations/"))
        .iter()
        .map(|r| {
            let id = r.json()["clientmessageid"].as_str().unwrap().to_string();
            assert!(id.parse::<u64>().is_ok(), "{id}");
            String::from_utf8(r.body.clone())
                .unwrap()
                .replace(&id, "ID")
        })
        .collect()
}

#[tokio::test]
async fn a_message_with_files_alone_is_the_same_bytes_as_ever() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "POST",
        &format!("{CHAT}/v1/users/ME/conversations/"),
        201,
        json!({ "OriginalArrivalTime": 1 }),
    );
    let picture = json!({ "fileName": "p.png",
        "filePreview": { "previewUrl": "https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo" } });
    let plain = json!({ "fileName": "a.txt" });
    let to = "19:0123456789abcdef0123456789abcdef@thread.tacv2";
    send_with_files(&client, to, "see <this>", vec![plain.clone()])
        .await
        .unwrap();
    send_with_files_marked(&client, to, " ", vec![plain.clone()], "urgent")
        .await
        .unwrap();
    send_html_with_files_as(
        &client,
        to,
        "<p><b>hi</b></p>",
        vec![picture, plain],
        "high",
        r#"[{"itemid":"0"}]"#,
    )
    .await
    .unwrap();
    let rest = r#""contenttype":"text","imdisplayname":"Test User","messagetype":"RichText/Html","properties":{"cards":"[]","files":"#;
    assert_eq!(
        bodies(&server),
        [
            format!(
                r#"{{"clientmessageid":"ID","content":"<p>see &lt;this&gt;</p>",{rest}"[{{\"fileName\":\"a.txt\"}}]","formatVariant":"TEAMS","importance":"","links":"[]","mentions":"[]","subject":"","title":""}}}}"#
            ),
            format!(
                r#"{{"clientmessageid":"ID","content":"",{rest}"[{{\"fileName\":\"a.txt\"}}]","formatVariant":"TEAMS","importance":"urgent","links":"[]","mentions":"[]","subject":"","title":""}}}}"#
            ),
            format!(
                r#"{{"amsreferences":["0-wus-d1-abc"],"clientmessageid":"ID","content":"<p><b>hi</b></p>",{rest}"[{{\"fileName\":\"p.png\",\"filePreview\":{{\"previewUrl\":\"https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo\"}}}},{{\"fileName\":\"a.txt\"}}]","formatVariant":"TEAMS","importance":"high","links":"[]","mentions":"[{{\"itemid\":\"0\"}}]","subject":"","title":""}}}}"#
            ),
        ]
    );
}
