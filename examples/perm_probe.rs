//! Scratch probe for TASK-0678 (not committed): the inputs of Settings ▸ App permissions.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use teams_cli::api::*;
    let client = client::TeamsClient::new().await?;
    let defs = app_details::catalog(&client).await?;
    let by_id: std::collections::HashMap<String, &serde_json::Value> = defs
        .iter()
        .filter_map(|d| Some((d.get("id")?.as_str()?.to_lowercase(), d)))
        .collect();
    let perms = |d: &serde_json::Value| d.get("devicePermissions").and_then(|p| p.as_array()).map(|a| a.len()).unwrap_or(0);
    let name = |d: &serde_json::Value| d.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
    println!("== user entitlements");
    for (id, state) in app_details::entitlements(&client).await.unwrap_or_default() {
        let d = by_id.get(&id);
        println!("U {id} {state} name={:?} perms={}", d.map(|d| name(d)), d.map(|d| perms(d)).unwrap_or(0));
    }
    let teams = teams::list_teams_data(&client).await?;
    let threads: Vec<String> = teams.iter().map(|t| t.id.clone()).collect();
    println!("== teams {:?}", teams.iter().map(|t| (&t.name, &t.id)).collect::<Vec<_>>());
    let base = client.middle_tier_url().unwrap();
    let token = directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .post(format!("{base}/beta/teams/apps/aggregatedEntitlements?appbarview=userpinned"))
        .bearer_auth(token)
        .json(&serde_json::json!(threads))
        .send()
        .await?
        .json()
        .await?;
    let tdefs = &v["value"]["definitions"];
    let idefs = &v["value"]["installedDefinitions"];
    println!("== value keys {:?}", v["value"].as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()));
    for (team, list) in v["value"]["teamsEntitlements"].as_object().into_iter().flatten() {
        for e in list.as_array().into_iter().flatten() {
            let id = e["id"].as_str().unwrap_or("");
            let d = tdefs.get(id);
            let cat = by_id.get(&id.to_lowercase());
            println!(
                "T {team} {id} {} def={} idef={} name={:?} perms(def)={} perms(cat)={}",
                e["state"].as_str().unwrap_or(""),
                d.is_some(),
                idefs.get(id).is_some(),
                d.map(|d| name(d)).or(cat.map(|d| name(d))),
                d.map(|d| perms(d)).unwrap_or(0),
                cat.map(|d| perms(d)).unwrap_or(0)
            );
        }
    }
    Ok(())
}
