// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `--box-pictures-test=<dir>` (test-harness builds): every kind of
//! picture a message box can hold, in the real ComposeBox with the real
//! backends, offscreen: an emoji and a sticker from the picker, a custom
//! emoji, a pasted picture, a kept draft's, an edited message's, and the
//! preview of a conflicting draft. Each box's text is saved as a picture
//! in `<dir>`, and the run passes when each shows its picture: as many
//! coloured pixels as the picture has at least. A box whose emoji never
//! comes keeps its text and sends it (the QML's own check).
//!
//! The emoji and the sticker come from Teams' static hosts. The run puts
//! pictures of its own where the engine keeps those, so it needs no
//! network; `--box-pictures-live` leaves that out, and the real ones are
//! fetched.

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

const EMOJI: &str = "https://statics.teams.cdn.office.net/evergreen-assets/personal-expressions/v2/assets/emoticons/smile/default/20_f.png";
const STICKER: &str = "https://teams.public.onecdn.static.microsoft/evergreen-assets/funstuff/stickers/en-us/assets/Teamsquatch/Preview/Teamsquatch_BrokenMrCopy.png?v=5";

/// The kinds, and the fewest coloured pixels each must show: most of a
/// 20 px emoji, of our own picture (20 px, or its own 40 x 30) and a
/// tenth of a 180 px sticker (much of a real one is grey or empty).
const KINDS: [(&str, usize); 10] = [
    ("emoji", 200),
    ("custom", 300),
    ("sticker", 3200),
    ("pasted", 1000),
    ("draft-emoji", 200),
    ("draft-sticker", 3200),
    ("edit-emoji", 300),
    ("edit-sticker", 3200),
    ("edit-picture", 1000),
    ("preview", 3200),
];

pub struct Run {
    /// The QML to load.
    pub qml: String,
    dir: PathBuf,
}

/// A red picture of our own, 40 x 30.
fn red() -> Vec<u8> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, 40, 30);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().expect("png header");
    w.write_image_data(&[0xd0, 0x10, 0x10].repeat(40 * 30))
        .expect("png data");
    drop(w);
    out
}

/// Where the engine keeps the picture from `url` (emoticons.rs's
/// `picture_base`).
fn kept(url: &str, cache: &Path) -> PathBuf {
    let mut h = std::hash::DefaultHasher::new();
    url.hash(&mut h);
    cache
        .join("card-images")
        .join(format!("{:016x}.png", h.finish()))
}

/// Starts the run if `args` ask for it.
pub fn start(args: &[String]) -> Option<Run> {
    let dir = args
        .iter()
        .find_map(|a| a.strip_prefix("--box-pictures-test="))
        .map(PathBuf::from)?;
    let live = args.iter().any(|a| a == "--box-pictures-live");
    std::fs::create_dir_all(&dir).ok()?;
    let cache = crate::backend::cache_base();
    let own = cache.join("box-pictures-test").join("own.png");
    std::fs::create_dir_all(own.parent()?).ok()?;
    std::fs::write(&own, red()).ok()?;
    if !live {
        for url in [EMOJI, STICKER] {
            let file = kept(url, &cache);
            std::fs::create_dir_all(file.parent()?).ok()?;
            std::fs::write(&file, red()).ok()?;
        }
    }
    let qml = include_str!("box_pictures_test.qml")
        .replace("%DIR%", &dir.display().to_string())
        .replace("%OWN%", &format!("file://{}", own.display()))
        .replace("%EMOJI%", EMOJI)
        .replace("%STICKER%", STICKER)
        .replace("%WAIT%", if live { "15000" } else { "3000" });
    Some(Run { qml, dir })
}

/// How many pixels of the picture `file` are coloured and solid (text and
/// an empty box are grey).
fn coloured(file: &Path) -> Option<usize> {
    let picture = std::io::BufReader::new(std::fs::File::open(file).ok()?);
    let mut d = png::Decoder::new(picture);
    d.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut r = d.read_info().ok()?;
    let mut px = vec![0; r.output_buffer_size()?];
    r.next_frame(&mut px).ok()?;
    Some(
        px.chunks_exact(4)
            .filter(|p| {
                let (most, least) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
                p[3] > 128 && most - least > 60
            })
            .count(),
    )
}

/// After the run: a BOXPICTURES line per kind and the exit status, 0 only
/// when every box shows its picture.
pub fn finish(run: &Run, qml_status: i32) -> i32 {
    let mut ok = qml_status == 0;
    for (kind, least) in KINDS {
        let n = coloured(&run.dir.join(format!("{kind}.png")));
        let shown = n.is_some_and(|n| n >= least);
        println!(
            "BOXPICTURES {kind} {} coloured={n:?} least={least}",
            if shown { "shown" } else { "MISSING" }
        );
        ok &= shown;
    }
    println!(
        "BOXPICTURES {} qml-status={qml_status}",
        if ok { "PASS" } else { "FAIL" }
    );
    i32::from(!ok)
}
