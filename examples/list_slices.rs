// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! TASK-0908's probe: where a chat that changed while OST was closed shows
//! in the chat service's chat list (debugging aid; prints shapes, not
//! content: ids, versions, times and counts, and only "OST TEST" topics).
//!
//! `cargo run --example list_slices -- <command> …`, the account from
//! `OST_PROFILE`:
//! - `snapshot <file>`: the list's first slice (`view=mychats`) and every
//!   older slice (its backward links), each chat's slice, version, newest
//!   message and hidden flag, kept in `file` with the first slice's
//!   `_metadata` (its `syncState`); lists the "OST TEST" group chats only in
//!   an older slice.
//! - `compare <file> <chat>`: the first slice again, and the `syncState`
//!   delta from the snapshot: is `chat` in either, and what changed in it.
//! - `topic <chat>`, `members <chat>`, `hidden <chat>`: a read-back.
//! - `rename <chat> <topic>`, `hide <chat> true|false`, `add <chat> <mri>`,
//!   `remove <chat> <mri>`, `post <chat> <text>` (prints the message's id),
//!   `delete <chat> <id>`: one change.
use serde_json::{Value, json};
use teams_cli::api::client::TeamsClient;
use teams_cli::api::msgactions;

fn shape(c: &Value) -> Value {
    let props = &c["properties"];
    json!({
        "version": c["version"],
        "last_id": c.pointer("/lastMessage/id"),
        "last_time": c.pointer("/lastMessage/composetime").or(c.pointer("/lastMessage/originalarrivaltime")),
        "hidden": props["hidden"].clone(),
        "thread_version": c.pointer("/threadProperties/version"),
        "members": c.pointer("/threadProperties/membercount"),
        "topic_set": c.pointer("/threadProperties/topic").and_then(|t| t.as_str()).is_some_and(|t| !t.is_empty()),
    })
}

fn test_topic(c: &Value) -> Option<String> {
    c.pointer("/threadProperties/topic")
        .and_then(|t| t.as_str())
        .filter(|t| t.starts_with("OST TEST"))
        .map(str::to_string)
}

/// The first slice and every older one: (first page's metadata, chats by
/// id with their slice and shape, test topics).
async fn read_all(client: &TeamsClient) -> anyhow::Result<(Value, Value, Value)> {
    let url = format!(
        "{}/v1/users/ME/conversations?view=mychats&pageSize=50",
        client.chat_service_url()
    );
    let first: Value = client.chat_get(&url).await?.json().await?;
    let mut chats = serde_json::Map::new();
    let mut topics = serde_json::Map::new();
    let mut page = first.clone();
    let mut slice = 0;
    loop {
        for c in page["conversations"].as_array().into_iter().flatten() {
            let Some(id) = c["id"].as_str() else { continue };
            if !chats.contains_key(id) {
                let mut s = shape(c);
                s["slice"] = json!(slice);
                chats.insert(id.to_string(), s);
            }
            if let Some(t) = test_topic(c) {
                topics.insert(id.to_string(), json!(t));
            }
        }
        let back = page
            .pointer("/_metadata/backwardLink")
            .and_then(|l| l.as_str())
            .unwrap_or_default()
            .to_string();
        if back.is_empty()
            || slice >= 20
            || page["conversations"]
                .as_array()
                .is_none_or(|a| a.is_empty())
        {
            break;
        }
        slice += 1;
        let url = if back.contains("pageSize=") {
            back
        } else {
            format!("{back}&pageSize=200")
        };
        page = client.chat_get(&url).await?.json().await?;
    }
    let meta = json!({
        "keys": first["_metadata"].as_object().map(|m| m.keys().cloned().collect::<Vec<_>>()),
        "syncState": first.pointer("/_metadata/syncState"),
        "slices": slice + 1,
    });
    Ok((meta, Value::Object(chats), Value::Object(topics)))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
    let client = TeamsClient::new().await?;
    let svc = client.chat_service_url();
    let conv = |chat: &str| {
        format!(
            "{svc}/v1/users/ME/conversations/{}",
            teams_cli::api::path_segment(chat)
        )
    };
    match arg(0).as_str() {
        "snapshot" => {
            let (meta, chats, topics) = read_all(&client).await?;
            let older: Vec<Value> = topics
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(id, _)| chats[id.as_str()]["slice"].as_u64().unwrap_or(0) > 0 && id.ends_with("@thread.v2") && !id.starts_with("19:meeting_"))
                .map(|(id, t)| json!({ "id": id, "topic": t, "slice": chats[id.as_str()]["slice"], "members": chats[id.as_str()]["members"] }))
                .collect();
            std::fs::write(
                arg(1),
                serde_json::to_string(&json!({ "meta": meta, "chats": chats }))?,
            )?;
            println!(
                "{}",
                json!({ "slices": meta["slices"], "chats": chats.as_object().map(|m| m.len()), "meta_keys": meta["keys"], "has_sync_state": !meta["syncState"].is_null(), "older_test_group_chats": older })
            );
        }
        "compare" => {
            let snap: Value = serde_json::from_str(&std::fs::read_to_string(arg(1))?)?;
            let chat = arg(2);
            let url = format!("{svc}/v1/users/ME/conversations?view=mychats&pageSize=50");
            let first: Value = client.chat_get(&url).await?.json().await?;
            let in_first = first["conversations"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|c| c["id"].as_str() == Some(chat.as_str()));
            let mut delta = json!(null);
            if let Some(sync) = snap.pointer("/meta/syncState").and_then(|s| s.as_str()) {
                match client.chat_get(sync).await {
                    Ok(r) => {
                        let d: Value = r.json().await?;
                        let list = d["conversations"].as_array().cloned().unwrap_or_default();
                        let hit = list
                            .iter()
                            .find(|c| c["id"].as_str() == Some(chat.as_str()));
                        delta = json!({ "count": list.len(), "has_chat": hit.is_some(), "shape": hit.map(shape), "meta_keys": d["_metadata"].as_object().map(|m| m.keys().cloned().collect::<Vec<_>>()) });
                    }
                    Err(e) => {
                        delta = json!({ "error": format!("{e:#}").chars().take(160).collect::<String>() })
                    }
                }
            }
            println!(
                "{}",
                json!({
                    "chat_before": snap["chats"][chat.as_str()],
                    "in_first_slice": in_first.is_some(),
                    "first_slice_shape": in_first.map(shape),
                    "first_slice_count": first["conversations"].as_array().map(|a| a.len()),
                    "delta": delta,
                })
            );
        }
        "topic" => {
            let v: Value = client
                .chat_get(&format!(
                    "{svc}/v1/threads/{}?view=msnp24Equivalent",
                    teams_cli::api::path_segment(&arg(1))
                ))
                .await?
                .json()
                .await?;
            println!("{}", json!({ "topic": v.pointer("/properties/topic") }));
        }
        "members" => {
            let ids = teams_cli::api::thread_member_ids(&client, &arg(1)).await?;
            println!(
                "{}",
                json!({ "count": ids.len(), "has": args.get(2).map(|m| ids.iter().any(|i| i.eq_ignore_ascii_case(m))) })
            );
        }
        "hidden" => {
            let v: Value = client
                .chat_get(&format!("{}?view=msnp24Equivalent", conv(&arg(1))))
                .await?
                .json()
                .await?;
            println!("{}", json!({ "hidden": v.pointer("/properties/hidden") }));
        }
        "rename" => msgactions::set_chat_topic(&client, &arg(1), &arg(2)).await?,
        "hide" => {
            let now = teams_cli::clock::now_ms();
            msgactions::set_chat_hidden(&client, &arg(1), arg(2) == "true", now).await?
        }
        "add" => {
            msgactions::add_chat_members(
                &client,
                &arg(1),
                &[arg(2)],
                msgactions::SharedHistory::All,
                teams_cli::clock::now_ms(),
            )
            .await?
        }
        "remove" => msgactions::remove_chat_member(&client, &arg(1), &arg(2)).await?,
        "post" => {
            teams_cli::api::send_message_with_client(&client, &arg(1), &arg(2)).await?;
            let page: Value = client
                .chat_get(&format!(
                    "{}/messages?pageSize=20&view=msnp24Equivalent",
                    conv(&arg(1))
                ))
                .await?
                .json()
                .await?;
            let id = page["messages"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|m| m["content"].as_str().is_some_and(|c| c.contains(&arg(2))))
                .and_then(|m| m["id"].as_str())
                .unwrap_or_default()
                .to_string();
            println!("{}", json!({ "id": id }));
        }
        "delete" => teams_cli::api::messages::delete_message(&client, &arg(1), &arg(2)).await?,
        other => anyhow::bail!("unknown command {other}"),
    }
    Ok(())
}
