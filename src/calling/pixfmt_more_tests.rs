// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! V4L2's pixel formats as OST reads them: every fourcc it takes, the
//! order it prefers them in, the planes of one buffer and a row's size.

use super::*;

#[test]
fn every_fourcc_ost_takes() {
    use PixelFormat::*;
    for (fourcc, fmt) in [
        (b"YU12", I420),
        (b"YV12", Yv12),
        (b"NV12", Nv12),
        (b"NV21", Nv21),
        (b"YUYV", YUYV),
        (b"YVYU", YVYU),
        (b"UYVY", UYVY),
        (b"MJPG", Mjpg),
        (b"JPEG", Mjpg),
        (b"RGB3", Rgb24 { r: 0, g: 1, b: 2 }),
        (b"BGR3", Rgb24 { r: 2, g: 1, b: 0 }),
        (b"AR24", Rgb32 { r: 2, g: 1, b: 0 }),
        (b"XR24", Rgb32 { r: 2, g: 1, b: 0 }),
        (b"BGR4", Rgb32 { r: 2, g: 1, b: 0 }),
        (b"RA24", Rgb32 { r: 3, g: 2, b: 1 }),
        (b"RX24", Rgb32 { r: 3, g: 2, b: 1 }),
        (b"AB24", Rgb32 { r: 0, g: 1, b: 2 }),
        (b"XB24", Rgb32 { r: 0, g: 1, b: 2 }),
        (b"BA24", Rgb32 { r: 1, g: 2, b: 3 }),
        (b"BX24", Rgb32 { r: 1, g: 2, b: 3 }),
        (b"RGB4", Rgb32 { r: 1, g: 2, b: 3 }),
    ] {
        assert_eq!(
            PixelFormat::from_fourcc(fourcc),
            Some(fmt),
            "{}",
            String::from_utf8_lossy(fourcc)
        );
    }
    for other in [b"H264", b"GREY", b"    ", b"yuyv"] {
        assert_eq!(PixelFormat::from_fourcc(other), None);
    }
}

/// Uncompressed 4:2:2 first, then NV12, planar 4:2:0, RGB, and Motion
/// JPEG last (it costs a decode).
#[test]
fn formats_rank_cheapest_first() {
    use PixelFormat::*;
    let ranks: Vec<u8> = [
        YUYV,
        UYVY,
        Nv12,
        Nv21,
        I420,
        Yv12,
        Rgb24 { r: 0, g: 1, b: 2 },
        Rgb32 { r: 0, g: 1, b: 2 },
        Mjpg,
    ]
    .iter()
    .map(|f| f.rank())
    .collect();
    assert_eq!(ranks, vec![0, 0, 1, 1, 2, 2, 3, 3, 4]);
}

#[test]
fn a_rows_bytes_follow_the_format() {
    use PixelFormat::*;
    assert_eq!(min_stride(YUYV, 640), 1280);
    assert_eq!(min_stride(Rgb32 { r: 0, g: 1, b: 2 }, 640), 2560);
    assert_eq!(min_stride(Rgb24 { r: 0, g: 1, b: 2 }, 640), 1920);
    for planar in [I420, Yv12, Nv12, Nv21, Mjpg] {
        assert_eq!(min_stride(planar, 640), 640);
    }
}

/// One buffer's planes: Y, then U and V (half the stride, half the rows,
/// rounded up) for planar 4:2:0; Y then the interleaved chroma for NV12;
/// one plane otherwise. A short buffer gives empty planes, not a panic.
#[test]
fn a_buffer_splits_into_its_planes() {
    let data: Vec<u8> = (0..(4 * 3 + 2 * 2 * 2) as u8).collect();
    let p = split(PixelFormat::I420, 3, &data, 4);
    assert_eq!(p.len(), 3);
    assert_eq!(p[0].stride, 4);
    assert_eq!(p[1].stride, 2);
    assert_eq!(p[1].data[0], 12, "U starts after 4x3 Y bytes");
    assert_eq!(p[2].data[0], 16, "V after 2x2 U bytes");
    let nv = split(PixelFormat::Nv12, 3, &data, 4);
    assert_eq!(nv.len(), 2);
    assert_eq!(nv[1].stride, 4);
    assert_eq!(nv[1].data[0], 12);
    let packed = split(YUYV, 3, &data, 8);
    assert_eq!(packed.len(), 1);
    assert_eq!(packed[0].data.len(), data.len());
    let short = split(PixelFormat::I420, 100, &data[..4], 4);
    assert!(short[1].data.is_empty() && short[2].data.is_empty());
    // A zero stride counts as one.
    assert_eq!(split(YUYV, 1, &data, 0)[0].stride, 1);
}
