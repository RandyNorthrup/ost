// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Voice isolation's voice export (zip) reading and its model download's
//! refusals, against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};

/// One zip entry: its name, method (0 stored, 8 deflated) and contents.
fn zip(entries: &[(&str, u16, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut out = Vec::new();
    let mut central = Vec::new();
    for &(name, method, data) in entries {
        let body = if method == 8 {
            let mut e =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            e.write_all(data).unwrap();
            e.finish().unwrap()
        } else {
            data.to_vec()
        };
        let local = out.len() as u32;
        // Local header, with a 3-byte extra field the reader must skip.
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&[20, 0, 0, 0]);
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&[0; 8]); // time, date, crc
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&3u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&[1, 2, 3]);
        out.extend_from_slice(&body);
        // Its central directory record, with a comment.
        central.extend_from_slice(b"PK\x01\x02");
        central.extend_from_slice(&[20, 0, 20, 0, 0, 0]);
        central.extend_from_slice(&method.to_le_bytes());
        central.extend_from_slice(&[0; 8]);
        central.extend_from_slice(&(body.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&2u16.to_le_bytes());
        central.extend_from_slice(&[0; 8]); // disk, attributes
        central.extend_from_slice(&local.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
        central.extend_from_slice(b"hi");
    }
    let at = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&at.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[test]
fn zips_read_stored_and_deflated_entries_in_order() {
    let wav = b"RIFF\x24\0\0\0WAVEfmt the voice";
    let z = zip(&[("profile.json", 0, b"{\"id\":1}"), ("voice.wav", 8, wav)]);
    let entries = zip_entries(&z).unwrap();
    assert_eq!(
        entries,
        vec![
            ("profile.json".to_string(), b"{\"id\":1}".to_vec()),
            ("voice.wav".to_string(), wav.to_vec()),
        ]
    );
    // The export's recording is its first WAV.
    assert_eq!(profile_recording_from_export(&z).unwrap(), wav.to_vec());
}

#[test]
fn exports_without_a_recording_or_broken_zips_are_refused() {
    let z = zip(&[("notes.txt", 0, b"no audio here")]);
    assert_eq!(
        profile_recording_from_export(&z).unwrap_err().to_string(),
        "The voice export has no recording"
    );
    assert_eq!(zip_entries(b"").unwrap_err().to_string(), "Not a zip");
    assert_eq!(
        zip_entries(&[0u8; 64]).unwrap_err().to_string(),
        "Not a zip"
    );
    // An empty zip has no entries.
    assert!(zip_entries(&zip(&[])).unwrap().is_empty());
    // A method other than stored or deflated.
    let mut z = zip(&[("a.wav", 0, b"RIFF")]);
    let cd = z.len() - 22 - (46 + 5 + 2);
    z[cd + 10] = 12; // bzip2
    assert_eq!(
        zip_entries(&z).unwrap_err().to_string(),
        "Zip method 12 isn't supported"
    );
    // An entry longer than the file.
    let mut z = zip(&[("a.wav", 0, b"RIFF")]);
    let cd = z.len() - 22 - (46 + 5 + 2);
    z[cd + 20] = 200;
    assert_eq!(
        zip_entries(&z).unwrap_err().to_string(),
        "A zip entry runs past the end"
    );
    // A directory that points at something else: no entries read.
    let mut z = zip(&[("a.wav", 0, b"RIFF")]);
    let eocd = z.len() - 22;
    z[eocd + 16] = 0;
    assert!(zip_entries(&z).unwrap().is_empty());
    // Damaged deflate data.
    let mut z = zip(&[("a.wav", 8, b"RIFF and more and more and more")]);
    z[30 + 5 + 3] = 0xFF;
    z[30 + 5 + 4] = 0xFF;
    assert!(zip_entries(&z).is_err());
    // A small zip that unpacks past the cap (zeros deflate tightly) is
    // refused, not unpacked whole; over several entries too.
    let max = 256 * 1024;
    let zeros = vec![0u8; max + 1];
    let z = zip(&[("a.wav", 8, &zeros)]);
    assert!(z.len() < 4096, "{}", z.len());
    assert!(
        zip_entries_within(&z, max)
            .unwrap_err()
            .to_string()
            .contains("unpacks to more than")
    );
    let half = vec![0u8; max / 2 + 1];
    let z = zip(&[("a.wav", 8, &half), ("b.wav", 8, &half)]);
    assert!(zip_entries_within(&z, max).is_err());
    // Exactly the cap is fine.
    let z = zip(&[("a.wav", 8, &zeros[..max])]);
    assert_eq!(zip_entries_within(&z, max).unwrap()[0].1.len(), max);
    const { assert!(MAX_ZIP_OUTPUT >= 16 * 1024 * 1024) };
}

#[tokio::test]
async fn the_model_download_is_refused_on_an_error_answer() {
    let server = MockServer::start();
    server.on("GET", MODEL_URL, |_| Reply::status(404));
    let dir = std::env::temp_dir().join(format!("ost-vi-dl-404-{}", std::process::id()));
    let path = model_path(&dir);
    let err = download(&path).await.unwrap_err();
    assert!(format!("{err:#}").contains("404"), "{err:#}");
    assert!(!path.exists());
    let sent = server.requests_to(MODEL_URL);
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0]
            .header("user-agent")
            .is_some_and(|ua| ua.starts_with("OST/")),
        "{:?}",
        sent[0].header("user-agent")
    );
}

#[tokio::test]
async fn a_model_with_another_hash_is_not_kept() {
    let server = MockServer::start();
    server.on("GET", MODEL_URL, |_| {
        Reply::bytes(200, "application/octet-stream", b"not the model".to_vec())
    });
    let dir = std::env::temp_dir().join(format!("ost-vi-dl-hash-{}", std::process::id()));
    let path = model_path(&dir);
    let err = download(&path).await.unwrap_err().to_string();
    assert!(
        err.contains(&sha256_hex(b"not the model")) && err.contains(MODEL_SHA256),
        "{err}"
    );
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Without a cached model, getting ready downloads it; a failed download
/// is the answer, and a bad cached file is removed first.
#[cfg(feature = "video")]
#[tokio::test]
async fn getting_ready_fails_with_the_download() {
    if ost_vfx::voice_isolation::model_loaded() {
        return;
    }
    let server = MockServer::start();
    server.on("GET", MODEL_URL, |_| Reply::status(503));
    let dir = std::env::temp_dir().join(format!("ost-vi-prep-{}", std::process::id()));
    let path = model_path(&dir);
    write_atomic(&path, b"a damaged model").unwrap();
    let err = prepare(&dir).await.unwrap_err();
    assert!(format!("{err:#}").contains("503"), "{err:#}");
    assert!(!path.exists());
    assert_eq!(server.requests_to(MODEL_URL).len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(feature = "video"))]
#[tokio::test]
async fn without_video_there_is_no_voice_isolation() {
    let dir = std::env::temp_dir();
    assert!(prepare(&dir).await.is_err());
    assert!(!ready());
}
