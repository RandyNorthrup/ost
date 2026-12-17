// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Test data and transfer timings for the OneDrive / SharePoint perf
//! scenario (TASK-0470). Run as the test account under measurement
//! (`OST_PROFILE=test2`):
//!
//! - `drive_perf_data setup [<team>/<channel>]`: makes "OST perf test" in
//!   your OneDrive's root (or in that channel's files folder): 300 small
//!   files of mixed types (text, CSV, JSON, Markdown, HTML and PNG
//!   pictures), a nested folder three levels deep with 10 files each,
//!   and, in OneDrive, three large files (20, 50 and 100 MB).
//! - `drive_perf_data teardown [<team>/<channel>]`: deletes that folder
//!   for good (permanentDelete; the recycle bin when that is refused).
//! - `drive_perf_data upload <MB> [<team>/<channel>]`: times an upload of
//!   a file that size into the folder (OneDrive's upload, or the channel
//!   upload Teams uses for a file sent in a channel), then deletes it.
//! - `drive_perf_data download`: times the 100 MB file's download.
//!
//! Prints `DPERF …` lines with milliseconds; never names, tokens or
//! addresses.
use std::time::Instant;

use anyhow::{Context, Result, bail};
use futures::StreamExt;
use serde_json::{Value, json};
use teams_cli::api::{channel_upload, client::TeamsClient, drive};

const FOLDER: &str = "OST perf test";
const SMALL: usize = 300;

/// A `w` x `h` PNG of one colour (picture files get thumbnails).
fn png(w: u32, h: u32, rgb: [u8; 3]) -> Vec<u8> {
    use std::io::Write;
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let mut crc = flate2::Crc::new();
        crc.update(kind);
        crc.update(data);
        out.extend(kind);
        out.extend(data);
        out.extend(crc.sum().to_be_bytes());
    }
    // Each scanline: filter type 0, then the pixels.
    let row: Vec<u8> = std::iter::once(0)
        .chain(rgb.iter().copied().cycle().take(3 * w as usize))
        .collect();
    let raw = row.repeat(h as usize);
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(&raw).unwrap();
    let idat = z.finish().unwrap();
    let mut ihdr = Vec::new();
    ihdr.extend(w.to_be_bytes());
    ihdr.extend(h.to_be_bytes());
    ihdr.extend([8, 2, 0, 0, 0]);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &idat);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// The i-th small file: its name and bytes.
fn small(i: usize) -> (String, Vec<u8>) {
    let n = i + 1;
    match i % 6 {
        0 => (
            format!("note-{n:03}.txt"),
            format!("Perf test note {n}\n").repeat(20).into_bytes(),
        ),
        1 => (
            format!("table-{n:03}.csv"),
            (0..40)
                .map(|r| format!("{r},{},{}\n", r * n, r + n))
                .collect::<String>()
                .into_bytes(),
        ),
        2 => (
            format!("data-{n:03}.json"),
            json!({ "n": n, "items": (0..30).collect::<Vec<_>>() })
                .to_string()
                .into_bytes(),
        ),
        3 => (
            format!("readme-{n:03}.md"),
            format!("# Perf test {n}\n\n- one\n- two\n").into_bytes(),
        ),
        4 => (
            format!("art-{n:03}.png"),
            png(
                96,
                64,
                [
                    (n * 37 % 256) as u8,
                    (n * 91 % 256) as u8,
                    (n * 53 % 256) as u8,
                ],
            ),
        ),
        _ => (
            format!("page-{n:03}.html"),
            format!("<html><body><h1>Perf {n}</h1></body></html>").into_bytes(),
        ),
    }
}

/// Bytes that don't compress (a large file's body).
fn noise(len: usize) -> Vec<u8> {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

/// The drive and folder the data goes in: your OneDrive's root, or the
/// channel's files folder.
async fn base(client: &TeamsClient, channel: Option<&str>) -> Result<(String, String)> {
    let Some(spec) = channel else {
        let root = drive::root(client, "").await?;
        return Ok((root.drive_id, root.id));
    };
    let (team_id, chan_id) = team_channel(client, spec).await?;
    let f = drive::channel_folder(client, &team_id, &chan_id).await?;
    Ok((f.drive_id, f.id))
}

async fn child(client: &TeamsClient, d: &str, parent: &str, name: &str) -> Result<Option<Value>> {
    let path = format!(
        "/drives/{d}/items/{parent}:/{}",
        url::form_urlencoded::byte_serialize(name.as_bytes())
            .collect::<String>()
            .replace('+', "%20")
    );
    match client.graph_get_opt(&path).await? {
        Some(r) => Ok(Some(r.json().await?)),
        None => Ok(None),
    }
}

async fn make_folder(client: &TeamsClient, d: &str, parent: &str, name: &str) -> Result<String> {
    let v: Value = client
        .graph_post(
            &format!("/drives/{d}/items/{parent}/children"),
            &json!({ "name": name, "folder": {}, "@microsoft.graph.conflictBehavior": "fail" }),
        )
        .await?
        .json()
        .await?;
    v["id"].as_str().map(str::to_string).context("No folder id")
}

async fn put(
    client: &TeamsClient,
    d: &str,
    parent: &str,
    name: &str,
    bytes: Vec<u8>,
) -> Result<()> {
    let mut tries = 0;
    loop {
        match client
            .graph_put_bytes(
                &format!("/drives/{d}/items/{parent}:/{name}:/content"),
                bytes.clone(),
                "application/octet-stream",
            )
            .await
        {
            Ok(_) => return Ok(()),
            Err(e) if tries < 4 => {
                tries += 1;
                eprintln!(
                    "retrying a file ({tries}): {}",
                    format!("{e:#}").chars().take(60).collect::<String>()
                );
                tokio::time::sleep(std::time::Duration::from_secs(2 * tries)).await;
            }
            Err(e) => return Err(e),
        }
    }
}

async fn setup(client: &TeamsClient, channel: Option<&str>) -> Result<()> {
    let (d, root) = base(client, channel).await?;
    if child(client, &d, &root, FOLDER).await?.is_some() {
        bail!("The test folder is there already (teardown first)");
    }
    let started = Instant::now();
    let top = make_folder(client, &d, &root, FOLDER).await?;
    let files: Vec<(String, Vec<u8>)> = (0..SMALL).map(small).collect();
    let made = futures::stream::iter(files)
        .map(|(name, bytes)| {
            let (d, top) = (d.clone(), top.clone());
            async move { put(client, &d, &top, &name, bytes).await }
        })
        .buffer_unordered(8)
        .collect::<Vec<_>>()
        .await;
    let failed = made.iter().filter(|r| r.is_err()).count();
    let mut parent = top.clone();
    for level in 1..=3 {
        parent = make_folder(client, &d, &parent, &format!("Level {level}")).await?;
        for i in 0..10 {
            let (name, bytes) = small(i);
            put(client, &d, &parent, &name, bytes).await?;
        }
    }
    if channel.is_none() {
        let dir = std::env::temp_dir().join(format!("ost-perf-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        for mb in [20, 50, 100] {
            let p = dir.join(format!("large-{mb}.bin"));
            std::fs::write(&p, noise(mb * 1024 * 1024))?;
            drive::upload(client, &d, &top, &p).await?;
            std::fs::remove_file(&p)?;
        }
        std::fs::remove_dir(&dir)?;
    }
    println!(
        "DPERF setup files {} failed {failed} ms {}",
        SMALL + 30,
        started.elapsed().as_millis()
    );
    Ok(())
}

async fn teardown(client: &TeamsClient, channel: Option<&str>) -> Result<()> {
    let (d, root) = base(client, channel).await?;
    let Some(f) = child(client, &d, &root, FOLDER).await? else {
        println!("DPERF teardown none");
        return Ok(());
    };
    let id = f["id"].as_str().context("No id")?;
    // For good, so 330 files don't sit in the recycle bin.
    match client
        .graph_post(
            &format!("/drives/{d}/items/{id}/permanentDelete"),
            &json!({}),
        )
        .await
    {
        Ok(_) => println!("DPERF teardown deleted"),
        Err(e) => {
            eprintln!(
                "permanentDelete refused ({}); to the recycle bin",
                format!("{e:#}").chars().take(80).collect::<String>()
            );
            drive::delete(client, &d, id).await?;
            println!("DPERF teardown recycled");
        }
    }
    Ok(())
}

async fn upload(client: &TeamsClient, mb: usize, channel: Option<&str>) -> Result<()> {
    let (d, root) = base(client, channel).await?;
    let top = child(client, &d, &root, FOLDER)
        .await?
        .context("Run setup first")?;
    let top = top["id"].as_str().context("No id")?.to_string();
    let bytes = noise(mb * 1024 * 1024);
    let name = format!("upload-{mb}.bin");
    let started = Instant::now();
    match channel {
        None => {
            let dir = std::env::temp_dir().join(format!("ost-perf-{}", std::process::id()));
            std::fs::create_dir_all(&dir)?;
            let p = dir.join(&name);
            std::fs::write(&p, &bytes)?;
            let started = Instant::now();
            let it = drive::upload(client, &d, &top, &p).await?;
            println!(
                "DPERF upload onedrive {mb}MB ms {}",
                started.elapsed().as_millis()
            );
            std::fs::remove_file(&p)?;
            std::fs::remove_dir(&dir)?;
            client
                .graph_post(
                    &format!("/drives/{d}/items/{}/permanentDelete", it.id),
                    &json!({}),
                )
                .await?;
        }
        Some(spec) => {
            // The channel's own folder (Teams' channel upload goes there).
            let (_, channel_id) = team_channel(client, spec).await?;
            let target = channel_upload::target(client, &channel_id).await?;
            let file = channel_upload::upload(&target, &name, &bytes).await?;
            println!(
                "DPERF upload channel {mb}MB ms {}",
                started.elapsed().as_millis()
            );
            if let Some(it) = child(client, &d, &root, &file.name).await?
                && let Some(id) = it["id"].as_str()
            {
                client
                    .graph_post(
                        &format!("/drives/{d}/items/{id}/permanentDelete"),
                        &json!({}),
                    )
                    .await?;
            }
        }
    }
    Ok(())
}

/// The team (group id) and channel (thread id) named "<team>/<channel>".
async fn team_channel(client: &TeamsClient, spec: &str) -> Result<(String, String)> {
    let (team, chan) = spec.split_once('/').context("<team>/<channel>")?;
    let teams: Value = client
        .graph_get("/me/joinedTeams?$select=id,displayName")
        .await?
        .json()
        .await?;
    let team_id = teams["value"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|t| t["displayName"] == team)
        .and_then(|t| t["id"].as_str())
        .context("No such team")?
        .to_string();
    let chans: Value = client
        .graph_get(&format!("/teams/{team_id}/channels?$select=id,displayName"))
        .await?
        .json()
        .await?;
    let chan_id = chans["value"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| c["displayName"] == chan)
        .and_then(|c| c["id"].as_str())
        .context("No such channel")?
        .to_string();
    Ok((team_id, chan_id))
}

async fn download(client: &TeamsClient) -> Result<()> {
    let (d, root) = base(client, None).await?;
    let top = child(client, &d, &root, FOLDER)
        .await?
        .context("Run setup first")?;
    let top = top["id"].as_str().context("No id")?.to_string();
    let big = child(client, &d, &top, "large-100.bin")
        .await?
        .context("No large file")?;
    let item = drive::DriveItem {
        id: big["id"].as_str().unwrap_or_default().to_string(),
        drive_id: d.clone(),
        name: "large-100.bin".into(),
        ..Default::default()
    };
    let dir = std::env::temp_dir().join(format!("ost-perf-dl-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let started = Instant::now();
    let path = drive::download(client, &item, &dir).await?;
    println!(
        "DPERF download onedrive 100MB ms {}",
        started.elapsed().as_millis()
    );
    std::fs::remove_file(path)?;
    std::fs::remove_dir(&dir)?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let client = TeamsClient::new().await?;
    match a.first().map(String::as_str) {
        Some("setup") => setup(&client, a.get(1).map(String::as_str)).await,
        Some("teardown") => teardown(&client, a.get(1).map(String::as_str)).await,
        Some("upload") => {
            let mb: usize = a.get(1).and_then(|m| m.parse().ok()).context("<MB>")?;
            upload(&client, mb, a.get(2).map(String::as_str)).await
        }
        Some("download") => download(&client).await,
        _ => bail!("setup | teardown | upload <MB> | download [<team>/<channel>]"),
    }
}
