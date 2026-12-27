// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What OST and the process that draws a PDF's pages (pdf_child.rs) say to
//! each other, and how large a page may be drawn (TASK-1284). Both sides
//! read it here: OST before it asks and again on the answer, the child from
//! the page's own size in the document.
//!
//! Every message is a few little-endian `u32`s. OST asks
//! `[MAGIC, page, width]`; the child answers
//! `[MAGIC, status, a, b, bytes]`, once on its own when it has opened the
//! document (`a`: how many pages), then once for each page asked for (`a` x
//! `b` pixels, then `bytes` bytes of them, premultiplied ARGB32).

/// The first word of every message.
pub const MAGIC: u32 = 0x3150_534F;
/// The words of a question and of an answer.
pub const ASK_WORDS: usize = 3;
pub const ANSWER_WORDS: usize = 5;

/// Drawn, or opened.
pub const OK: u32 = 0;
/// This page, or the document, can't be read (damaged, a password).
pub const UNREADABLE: u32 = 1;
/// Qt's PDF image plugin isn't installed.
pub const NO_PLUGIN: u32 = 2;

/// The most pages a document may have: PDFium's own limit.
pub const MAX_PAGES: u32 = 1 << 20;
/// The longest side of a drawn page: the largest texture common GPUs take.
pub const MAX_SIDE: u32 = 16_384;
/// The most pixels of a drawn page (64 MB). A page as wide as the preview
/// draws it (818 px, at twice that) stays sharp up to 6 times as tall as it
/// is wide: every paper size, A0 plans included.
pub const MAX_PIXELS: u32 = 16 << 20;

/// `words` as the bytes that go through the socket.
pub fn pack<const N: usize>(words: [u32; N]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// `N` words of a message that starts with [`MAGIC`].
pub fn unpack<const N: usize>(bytes: &[u8]) -> Option<[u32; N]> {
    let mut words = [0u32; N];
    if bytes.len() != N * 4 {
        return None;
    }
    for (word, b) in words.iter_mut().zip(bytes.chunks_exact(4)) {
        *word = u32::from_le_bytes(b.try_into().ok()?);
    }
    (words[0] == MAGIC).then_some(words)
}

/// The size a `page` (its own width and height, in any unit) is drawn at to
/// be `width` pixels wide: in its own ratio, and smaller where that would be
/// more than [`MAX_SIDE`] or [`MAX_PIXELS`]. None for a page without a size.
pub fn fit(page: (i32, i32), width: u32) -> Option<(u32, u32)> {
    if page.0 <= 0 || page.1 <= 0 {
        return None;
    }
    let width = f64::from(width.clamp(1, MAX_SIDE));
    let height = width * f64::from(page.1) / f64::from(page.0);
    let shrink = (f64::from(MAX_SIDE) / height)
        .min((f64::from(MAX_PIXELS) / (width * height)).sqrt())
        .min(1.0);
    let side = |v: f64| {
        let v = v * shrink;
        // (Rounded down where a limit applies, so it stays within it.)
        (if shrink < 1.0 { v.floor() } else { v.round() }).max(1.0) as u32
    };
    Some((side(width), side(height)))
}

/// Whether an answer's picture is one that was asked for: within the limits,
/// no wider than `width`, and as many bytes as its pixels take. Checked
/// before anything is allocated for it.
pub fn plausible(width: u32, w: u32, h: u32, bytes: u32) -> bool {
    let pixels = u64::from(w) * u64::from(h);
    (1..=width.min(MAX_SIDE)).contains(&w)
        && (1..=MAX_SIDE).contains(&h)
        && pixels <= u64::from(MAX_PIXELS)
        && u64::from(bytes) == pixels * 4
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_page_keeps_its_ratio_and_stays_within_the_limits() {
        // A4 and an A0 plan (points), at the preview's own width: whole.
        assert_eq!(fit((595, 842), 1636), Some((1636, 2315)));
        assert_eq!(fit((2384, 3370), 1636), Some((1636, 2313)));
        assert_eq!(fit((3370, 2384), 1636), Some((1636, 1157)));
        // Kilometres wide: as wide as asked, a line high.
        assert_eq!(fit((i32::MAX, 842), 1636), Some((1636, 1)));
        // Too tall to draw at that width: smaller, in its ratio.
        let (w, h) = fit((100, 2000), 1636).unwrap();
        assert!(
            w < 1636 && w * h <= MAX_PIXELS && h <= MAX_SIDE,
            "{w} x {h}"
        );
        assert!(
            (f64::from(h) / f64::from(w) - 20.0).abs() < 0.05,
            "{w} x {h}"
        );
        for page in [(1, i32::MAX), (10, 100_000), (1, 1), (i32::MAX, i32::MAX)] {
            for width in [0, 1, 1636, u32::MAX] {
                let (w, h) = fit(page, width).unwrap();
                assert!(
                    plausible(width.max(1), w, h, w * h * 4),
                    "{page:?} {width}: {w} x {h}"
                );
            }
        }
        assert_eq!(fit((0, 842), 1636), None);
        assert_eq!(fit((595, -1), 1636), None);
    }

    #[test]
    fn an_answers_size_must_match_its_bytes_and_the_question() {
        assert!(plausible(100, 100, 50, 20_000));
        for (w, h, bytes) in [
            (100, 50, 19_999),
            (100, 50, u32::MAX),
            (101, 50, 20_200),
            (0, 50, 0),
            (100, 0, 0),
            (100, MAX_SIDE + 1, 400 * (MAX_SIDE + 1)),
            // 4 * 65536 * 65536 is 0 in 32 bits.
            (65_536, 65_536, 0),
        ] {
            assert!(!plausible(100, w, h, bytes), "{w} x {h}, {bytes}");
        }
        assert!(!plausible(
            u32::MAX,
            MAX_SIDE,
            MAX_SIDE,
            MAX_SIDE * MAX_SIDE * 4
        ));
    }

    #[test]
    fn messages_are_read_only_whole_and_with_their_first_word() {
        let sent = pack([MAGIC, 3, 1636]);
        assert_eq!(unpack::<3>(&sent), Some([MAGIC, 3, 1636]));
        assert_eq!(unpack::<3>(&sent[..11]), None);
        assert_eq!(unpack::<5>(&sent), None);
        assert_eq!(unpack::<3>(&pack([MAGIC + 1, 3, 1636])), None);
    }
}
