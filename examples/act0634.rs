//! scratch (TASK-0634 live check): post, react, list and delete as the
//! signed-in profile. Not committed.
//!   act0634 list <conv> [n]
//!   act0634 post <conv> <html> [mentions json]
//!   act0634 react|unreact <conv> <message id> <key>
//!   act0634 delete <conv> <message id>
use teams_cli::api::{client::TeamsClient, messages, path_segment};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let client = TeamsClient::new().await?;
    let conv_url = |c: &str| {
        format!(
            "{}/v1/users/ME/conversations/{}/messages",
            client.chat_service_url(),
            path_segment(c)
        )
    };
    match a[0].as_str() {
        "chats" => {
            let v: serde_json::Value = client
                .chat_get(&format!(
                    "{}/v1/users/ME/conversations?view=msnp24Equivalent&pageSize=40",
                    client.chat_service_url()
                ))
                .await?
                .json()
                .await?;
            for c in v["conversations"].as_array().into_iter().flatten() {
                println!(
                    "{} | {} | {}",
                    c["id"].as_str().unwrap_or_default(),
                    c["threadProperties"]["threadType"].as_str().unwrap_or_default(),
                    c["threadProperties"]["topic"].as_str().or(c["threadProperties"]["spaceThreadTopic"].as_str()).unwrap_or_default()
                );
            }
        }
        // toast | toastset <key> <true|false> <save file> | toastrestore <save file>
        "toast" | "toastset" | "toastrestore" => {
            let url = format!("{}/v1/users/ME/properties", client.chat_service_url());
            let all: serde_json::Value = client.chat_get(&url).await?.json().await?;
            let raw = all["userPersonalSettings"].as_str().unwrap_or("{}").to_string();
            let v: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();
            println!("toastSettings now: {}", v["toastSettings"]);
            let c = &client;
            let put = |s: String| {
                let url = format!(
                    "{}/v1/users/ME/properties?name=userPersonalSettings",
                    client.chat_service_url()
                );
                async move {
                    c.chat_request(
                            reqwest::Method::PUT,
                            &url,
                            &serde_json::json!({ "userPersonalSettings": s }),
                        )
                        .await
                }
            };
            if a[0] == "toastset" {
                let file = &a[3];
                if !std::path::Path::new(file).exists() {
                    std::fs::write(file, &raw)?;
                }
                let mut next = v.clone();
                if !next["toastSettings"].is_object() {
                    next["toastSettings"] = serde_json::json!({});
                }
                next["toastSettings"][&a[1]] = serde_json::Value::Bool(a[2] == "true");
                put(next.to_string()).await?;
                println!("set {}={}", a[1], a[2]);
            } else if a[0] == "toastrestore" {
                let saved = std::fs::read_to_string(&a[1])?;
                put(saved).await?;
                println!("restored");
            }
        }
        // mt <get|post> <path> [body]: a middle-tier reply, raw (app lists only)
        "mt" => {
            let (base, token) = teams_cli::api::tabs::middle_tier(&client).await?;
            let url = format!("{base}{}", a[2]);
            let r = if a[1] == "post" {
                let body: serde_json::Value = serde_json::from_str(a.get(3).map(String::as_str).unwrap_or("[]"))?;
                client.http().post(&url).bearer_auth(&token).json(&body).send().await?
            } else {
                client.http().get(&url).bearer_auth(&token).send().await?
            };
            println!("{} {}", r.status(), r.text().await?);
        }
        // presence get | presence set <Available|Away|...> | presence reset
        "presence" => {
            match a[1].as_str() {
                "set" => teams_cli::api::presence::force_availability(client.http(), Some(&a[2])).await?,
                "reset" => teams_cli::api::presence::force_availability(client.http(), None).await?,
                _ => {}
            }
            let p = teams_cli::api::presence::get_presence_data(&client).await?;
            println!("presence {} / {}", p.availability, p.activity);
        }
        // tags <team> | tagadd|tagdel <team> <tag id> <tag name> <mri>
        "tags" | "tagadd" | "tagdel" => {
            if a[0] != "tags" {
                teams_cli::api::teams::change_tag_members(&client, &a[1], &a[2], &a[3], &[a[4].clone()], a[0] == "tagadd").await?;
                println!("{} done", a[0]);
            }
            let l = teams_cli::api::teams::tag_list(&client, &a[1]).await?;
            println!("only owners: {}", l.only_owners);
            for t in &l.tags {
                let m = teams_cli::api::teams::tag_members(&client, &a[1], &t.id).await.unwrap_or_default();
                println!("{} | {} | count {} | mine {} | members {:?}", t.id, t.name, t.count, t.mine, m);
            }
        }
        // meeting <subject> <start UTC> <end UTC> <room e-mail> <room name> <attendee e-mail> | meetingdel <id>
        "meeting" => {
            let body = serde_json::json!({
                "subject": a[1],
                "start": { "dateTime": a[2], "timeZone": "UTC" },
                "end": { "dateTime": a[3], "timeZone": "UTC" },
                "location": { "displayName": a[5], "locationEmailAddress": a[4], "locationType": "conferenceRoom" },
                "locations": [{ "displayName": a[5], "locationEmailAddress": a[4], "locationType": "conferenceRoom" }],
                "attendees": [
                    { "emailAddress": { "address": a[4], "name": a[5] }, "type": "resource" },
                    { "emailAddress": { "address": a[6] }, "type": "required" }
                ],
                "isOnlineMeeting": true,
                "onlineMeetingProvider": "teamsForBusiness"
            });
            let v: serde_json::Value = client.graph_post("/me/events", &body).await?.json().await?;
            println!("event {}", v["id"].as_str().unwrap_or_default());
        }
        "meetingdel" => {
            teams_cli::api::calendar::delete_event(&client, &a[1]).await?;
            println!("deleted");
        }
        "list" => {
            let n = a.get(2).map(String::as_str).unwrap_or("8");
            let v: serde_json::Value = client
                .chat_get(&format!("{}?pageSize={n}&view=msnp24Equivalent", conv_url(&a[1])))
                .await?
                .json()
                .await?;
            for m in v["messages"].as_array().into_iter().flatten() {
                let text = m["content"].as_str().unwrap_or_default();
                let text: String = text.chars().take(70).collect();
                println!(
                    "{} | {} | {} | {} | {}",
                    m["id"].as_str().unwrap_or_default(),
                    m["messagetype"].as_str().unwrap_or_default(),
                    m["imdisplayname"].as_str().unwrap_or_default(),
                    m["properties"]["deletetime"].as_str().map(|_| "deleted").unwrap_or(""),
                    text.replace('\n', " ")
                );
            }
        }
        "post" => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis();
            let mut body = serde_json::json!({
                "content": a[2],
                "messagetype": "RichText/Html",
                "contenttype": "text",
                "clientmessageid": now.to_string(),
                "imdisplayname": client.display_name().unwrap_or_default(),
                "properties": { "importance": "", "formatVariant": "TEAMS" },
            });
            if let Some(m) = a.get(3) {
                body["properties"]["mentions"] = serde_json::Value::String(m.clone());
            }
            let r = client.chat_post(&conv_url(&a[1]), &body).await?;
            let status = r.status();
            let v: serde_json::Value = r.json().await.unwrap_or_default();
            println!("{status} id={}", v["OriginalArrivalTime"].as_i64().map(|t| t.to_string()).unwrap_or_else(|| v.to_string()));
        }
        "react" | "unreact" => {
            messages::set_reaction(&client, &a[1], &a[2], &a[3], a[0] == "react").await?;
            println!("{} {}", a[0], a[3]);
        }
        "delete" => {
            messages::delete_message(&client, &a[1], &a[2]).await?;
            println!("deleted {}", a[2]);
        }
        _ => anyhow::bail!("list|post|react|unreact|delete"),
    }
    Ok(())
}
