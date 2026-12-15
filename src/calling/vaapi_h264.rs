// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! H.264 encoded on the GPU (VA-API), as browsers encode a call's video
//! where the graphics chip can: the CPU only copies each frame in, and the
//! chip's encoder does motion search, transform and entropy coding.
//!
//! Constrained baseline, CBR, one reference frame (the last), no B
//! frames: what WebRTC peers decode everywhere, at the lowest latency.
//! The driver writes each slice (with its header); the sequence and
//! picture parameter sets are written here, since drivers don't write
//! them, and go before every IDR, as OpenH264 sends them.
//!
//! codec::H264Encoder uses this when the GPU has an encoder and falls back
//! to OpenH264 when it hasn't, or when a frame fails to encode.
//!
//! Struct layouts follow libva 2.x's va.h and va_enc_h264.h.

use std::ffi::{c_int, c_void};

use super::vaapi::{ATTRIB_RT_FORMAT, ConfigAttrib, Device, Image, OK, PROGRESSIVE, RT_YUV420};
use super::vaapi::{call, fourcc};

const PROFILE_CONSTRAINED_BASELINE: c_int = 13;
const ENTRYPOINT_ENC_SLICE: c_int = 6;
const ATTRIB_RATE_CONTROL: c_int = 5;
const RC_CBR: u32 = 0x2;

const CODED: c_int = 21;
const SEQUENCE_PARAMETER: c_int = 22;
const PICTURE_PARAMETER: c_int = 23;
const SLICE_PARAMETER: c_int = 24;
const MISC_PARAMETER: c_int = 27;
const MISC_FRAME_RATE: u32 = 0;
const MISC_RATE_CONTROL: u32 = 1;
const MISC_MAX_FRAME_SIZE: u32 = 4;
const MISC_HRD: u32 = 5;

const PICTURE_INVALID: u32 = 0x1;
const PICTURE_SHORT_TERM_REFERENCE: u32 = 0x8;
const INVALID_SURFACE: u32 = 0xffff_ffff;
const SLICE_P: u8 = 0;
const SLICE_I: u8 = 2;

/// frame_num counts modulo 2^8 (log2_max_frame_num_minus4 = 4).
const LOG2_MAX_FRAME_NUM: u32 = 8;
/// The QP the rate control starts a stream at.
const INITIAL_QP: u8 = 26;
/// The largest frame, in average frames: a keyframe is held to this so
/// it doesn't hold up the frames after it on the wire.
const MAX_FRAME: u32 = 4;
/// A coded segment's slice overflow bits (va.h's
/// VA_CODED_BUF_STATUS_SLICE_OVERFLOW_MASK): the frame didn't fit.
const CODED_SLICE_OVERFLOW: u32 = 0xF00;
/// The largest frame H.264's levels take (level 5.2's MaxFS, 16x16
/// macroblocks): larger sizes are left to OpenH264.
const MAX_FS: u32 = 36864;

/// A struct whose all-zero bytes are a valid value.
///
/// # Safety
/// Only for `#[repr(C)]` structs of integers and arrays of them.
unsafe trait Zeroed: Sized {
    fn zeroed() -> Self {
        // SAFETY: the trait's promise: every field is an integer, for
        // which zero is a value.
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Picture {
    id: u32,
    frame_idx: u32,
    flags: u32,
    top_order: i32,
    bottom_order: i32,
    reserved: [u32; 4],
}

impl Picture {
    const NONE: Picture = Picture {
        id: INVALID_SURFACE,
        frame_idx: 0,
        flags: PICTURE_INVALID,
        top_order: 0,
        bottom_order: 0,
        reserved: [0; 4],
    };
}

#[repr(C)]
struct SequenceParameter {
    seq_parameter_set_id: u8,
    level_idc: u8,
    intra_period: u32,
    intra_idr_period: u32,
    ip_period: u32,
    bits_per_second: u32,
    max_num_ref_frames: u32,
    width_in_mbs: u16,
    height_in_mbs: u16,
    seq_fields: u32,
    bit_depth_luma_minus8: u8,
    bit_depth_chroma_minus8: u8,
    num_ref_frames_in_pic_order_cnt_cycle: u8,
    offset_for_non_ref_pic: i32,
    offset_for_top_to_bottom_field: i32,
    offset_for_ref_frame: [i32; 256],
    frame_cropping_flag: u8,
    crop: [u32; 4],
    vui_parameters_present_flag: u8,
    vui_fields: u32,
    aspect_ratio_idc: u8,
    sar_width: u32,
    sar_height: u32,
    num_units_in_tick: u32,
    time_scale: u32,
    reserved: [u32; 4],
}
// SAFETY: integers and arrays of them.
unsafe impl Zeroed for SequenceParameter {}

#[repr(C)]
struct PictureParameter {
    current: Picture,
    references: [Picture; 16],
    coded_buf: u32,
    pic_parameter_set_id: u8,
    seq_parameter_set_id: u8,
    last_picture: u8,
    frame_num: u16,
    pic_init_qp: u8,
    num_ref_idx_l0_active_minus1: u8,
    num_ref_idx_l1_active_minus1: u8,
    chroma_qp_index_offset: i8,
    second_chroma_qp_index_offset: i8,
    pic_fields: u32,
    reserved: [u32; 4],
}
// SAFETY: integers and arrays of them.
unsafe impl Zeroed for PictureParameter {}

#[repr(C)]
struct SliceParameter {
    macroblock_address: u32,
    num_macroblocks: u32,
    macroblock_info: u32,
    slice_type: u8,
    pic_parameter_set_id: u8,
    idr_pic_id: u16,
    pic_order_cnt_lsb: u16,
    delta_pic_order_cnt_bottom: i32,
    delta_pic_order_cnt: [i32; 2],
    direct_spatial_mv_pred_flag: u8,
    num_ref_idx_active_override_flag: u8,
    num_ref_idx_l0_active_minus1: u8,
    num_ref_idx_l1_active_minus1: u8,
    ref_pic_list0: [Picture; 32],
    ref_pic_list1: [Picture; 32],
    luma_log2_weight_denom: u8,
    chroma_log2_weight_denom: u8,
    luma_weight_l0_flag: u8,
    luma_weight_l0: [i16; 32],
    luma_offset_l0: [i16; 32],
    chroma_weight_l0_flag: u8,
    chroma_weight_l0: [[i16; 2]; 32],
    chroma_offset_l0: [[i16; 2]; 32],
    luma_weight_l1_flag: u8,
    luma_weight_l1: [i16; 32],
    luma_offset_l1: [i16; 32],
    chroma_weight_l1_flag: u8,
    chroma_weight_l1: [[i16; 2]; 32],
    chroma_offset_l1: [[i16; 2]; 32],
    cabac_init_idc: u8,
    slice_qp_delta: i8,
    disable_deblocking_filter_idc: u8,
    slice_alpha_c0_offset_div2: i8,
    slice_beta_offset_div2: i8,
    reserved: [u32; 4],
}
// SAFETY: integers and arrays of them.
unsafe impl Zeroed for SliceParameter {}

/// A misc parameter buffer: its type, then the parameters.
#[repr(C)]
struct Misc<T> {
    kind: u32,
    data: T,
}

#[repr(C)]
struct RateControl {
    bits_per_second: u32,
    target_percentage: u32,
    window_size: u32,
    initial_qp: u32,
    min_qp: u32,
    basic_unit_size: u32,
    rc_flags: u32,
    icq_quality_factor: u32,
    max_qp: u32,
    quality_factor: u32,
    target_frame_size: u32,
    reserved: [u32; 4],
}
// SAFETY: integers and arrays of them.
unsafe impl Zeroed for RateControl {}

#[repr(C)]
struct FrameRate {
    framerate: u32,
    flags: u32,
    reserved: [u32; 4],
}

#[repr(C)]
struct Hrd {
    initial_buffer_fullness: u32,
    buffer_size: u32,
    reserved: [u32; 4],
}

#[repr(C)]
struct MaxFrameSize {
    /// (Deprecated in libva: the misc buffer's own type is what counts.)
    kind: u32,
    /// In bits.
    max_frame_size: u32,
    reserved: [u32; 4],
}

#[repr(C)]
struct CodedSegment {
    size: u32,
    bit_offset: u32,
    status: u32,
    reserved: u32,
    buf: *mut c_void,
    next: *mut c_void,
    va_reserved: [u32; 4],
}

/// An H.264 encoder on the GPU.
pub struct Encoder {
    dev: Device,
    config: u32,
    context: u32,
    /// The surface each frame is copied into.
    input: u32,
    /// Reconstructed frames: the one being made and the reference.
    recon: [u32; 2],
    coded: u32,
    /// Its size in bytes.
    coded_size: usize,
    width: u32,
    height: u32,
    fps: u32,
    kbps: u32,
    keyframe_every: u32,
    /// Frames since the last IDR (that frame is 0).
    since_idr: u32,
    idrs: u16,
    /// Which of `recon` the next frame is made in.
    current: usize,
    keyframe_next: bool,
    rate_changed: bool,
    sps: Vec<u8>,
    pps: Vec<u8>,
}

impl Encoder {
    /// An encoder for `width` x `height` I420 frames (both even) at `fps`,
    /// `kbps`, an IDR every `keyframe_every` frames (0: only the first).
    /// None when there's no GPU encoder (or VA-API is turned off).
    pub fn new(width: u32, height: u32, fps: u32, kbps: u32, keyframe_every: u32) -> Option<Self> {
        if width == 0
            || height == 0
            || width % 2 == 1
            || height % 2 == 1
            || width.div_ceil(16).saturating_mul(height.div_ceil(16)) > MAX_FS
        {
            return None;
        }
        let dev = Device::open(|d| {
            let c = config(d);
            if let Some(c) = c {
                call!(d, destroy_config, c);
            }
            c.is_some()
        })?;
        let config = config(&dev)?;
        // (From here on, Drop frees what was made: ids still 0 aren't.)
        let mut e = Encoder {
            dev,
            config,
            context: 0,
            input: 0,
            recon: [0; 2],
            coded: 0,
            coded_size: 0,
            width,
            height,
            fps: fps.max(1),
            kbps: kbps.max(1),
            keyframe_every: if keyframe_every == 0 {
                u32::MAX
            } else {
                keyframe_every
            },
            since_idr: 0,
            idrs: 0,
            current: 0,
            keyframe_next: true,
            rate_changed: false,
            sps: Vec::new(),
            pps: Vec::new(),
        };
        let none = std::ptr::null_mut();
        if call!(
            e.dev,
            create_surfaces,
            RT_YUV420,
            width,
            height,
            &mut e.input,
            1,
            none,
            0
        ) != OK
        {
            return None;
        }
        let recon = e.recon.as_mut_ptr();
        if call!(
            e.dev,
            create_surfaces,
            RT_YUV420,
            width,
            height,
            recon,
            2,
            none,
            0
        ) != OK
        {
            e.recon = [0; 2];
            return None;
        }
        let (w, h) = (width as c_int, height as c_int);
        let s = call!(
            e.dev,
            create_context,
            config,
            w,
            h,
            PROGRESSIVE,
            recon,
            2,
            &mut e.context
        );
        if s != OK {
            return None;
        }
        // Room for a frame no smaller than its raw size, and headers.
        let size = (width as usize * height as usize * 3 / 2) + (64 << 10);
        e.coded = e.dev.bytes(e.context, CODED, none, size)?;
        e.coded_size = size;
        e.sps = nal(0x67, &sps(width, height, fps));
        e.pps = nal(0x68, &pps());
        Some(e)
    }

    /// Change the target bitrate from the next frame on (no keyframe).
    pub fn set_bitrate(&mut self, kbps: u32) {
        if kbps.max(1) != self.kbps {
            self.kbps = kbps.max(1);
            self.rate_changed = true;
        }
    }

    /// Make the next frame an IDR.
    pub fn force_keyframe(&mut self) {
        self.keyframe_next = true;
    }

    /// Encode an I420 frame: its NAL units, without start codes (SPS and
    /// PPS first on an IDR). None if the GPU failed it.
    pub fn encode(&mut self, i420: &[u8]) -> Option<Vec<Vec<u8>>> {
        let (w, h) = (self.width as usize, self.height as usize);
        if i420.len() < w * h * 3 / 2 {
            return None;
        }
        self.upload(i420)?;

        let idr = self.keyframe_next || self.since_idr >= self.keyframe_every;
        if idr {
            self.since_idr = 0;
            self.keyframe_next = false;
        }
        let mut bufs = Vec::with_capacity(6);
        let made = self.parameters(idr, &mut bufs);
        let n = bufs.len() as c_int;
        let (ctx, input) = (self.context, self.input);
        let began = made.is_some() && call!(self.dev, begin_picture, ctx, input) == OK;
        let rendered = if began {
            call!(self.dev, render_picture, ctx, bufs.as_mut_ptr(), n)
        } else {
            OK
        };
        // A begun picture is always ended, so the context isn't left in
        // the middle of one (it is destroyed on the way to OpenH264).
        let ended = if began {
            call!(self.dev, end_picture, ctx)
        } else {
            OK
        };
        let synced = if began && rendered == OK && ended == OK {
            call!(self.dev, sync_surface, input)
        } else {
            OK
        };
        let encoded = began && rendered == OK && ended == OK && synced == OK;
        if !encoded {
            // What failed, for drivers other than the one measured on.
            tracing::debug!(
                parameters = made.is_some(),
                began,
                render = rendered,
                end = ended,
                sync = synced,
                "VA-API H.264: frame failed"
            );
        }
        for b in bufs {
            call!(self.dev, destroy_buffer, b);
        }
        if !encoded {
            return None;
        }
        let stream = self.coded_bytes()?;

        let mut nals = Vec::new();
        if idr {
            self.idrs = self.idrs.wrapping_add(1);
            nals.push(self.sps.clone());
            nals.push(self.pps.clone());
        }
        nals.extend(nal_units(&stream));
        self.since_idr = self.since_idr.saturating_add(1);
        self.current ^= 1;
        Some(nals)
    }

    /// Copy the I420 frame into the input surface (NV12).
    fn upload(&self, i420: &[u8]) -> Option<()> {
        let (w, h) = (self.width as usize, self.height as usize);
        let mut image = Image::default();
        if call!(self.dev, derive_image, self.input, &mut image) != OK {
            return None;
        }
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let done = if image.format.fourcc == fourcc(b"NV12")
            && call!(self.dev, map_buffer, image.buf, &mut ptr) == OK
        {
            let ok = !ptr.is_null() && {
                // SAFETY: a mapped image buffer is data_size writable bytes
                // until it is unmapped, below, after the last use of `data`.
                let data = unsafe {
                    std::slice::from_raw_parts_mut(ptr as *mut u8, image.data_size as usize)
                };
                write_nv12(&image, data, i420, w, h).is_some()
            };
            call!(self.dev, unmap_buffer, image.buf);
            ok
        } else {
            false
        };
        call!(self.dev, destroy_image, image.id);
        done.then_some(())
    }

    /// The parameter buffers of the next frame, made into `bufs`.
    fn parameters(&mut self, idr: bool, bufs: &mut Vec<u32>) -> Option<()> {
        let (ctx, bps) = (self.context, self.kbps.saturating_mul(1000));
        let (mbw, mbh) = (self.width.div_ceil(16), self.height.div_ceil(16));
        if idr {
            let mut seq = SequenceParameter::zeroed();
            seq.level_idc = level(mbw * mbh, self.fps);
            seq.intra_period = self.keyframe_every;
            seq.intra_idr_period = self.keyframe_every;
            seq.ip_period = 1;
            seq.bits_per_second = bps;
            seq.max_num_ref_frames = 1;
            seq.width_in_mbs = mbw as u16;
            seq.height_in_mbs = mbh as u16;
            // chroma_format_idc 1 (4:2:0), frame_mbs_only, direct_8x8,
            // log2_max_frame_num_minus4, pic_order_cnt_type 2.
            seq.seq_fields = 1 | 1 << 2 | 1 << 5 | (LOG2_MAX_FRAME_NUM - 4) << 6 | 2 << 10;
            if mbw * 16 != self.width || mbh * 16 != self.height {
                seq.frame_cropping_flag = 1;
                seq.crop = [
                    0,
                    (mbw * 16 - self.width) / 2,
                    0,
                    (mbh * 16 - self.height) / 2,
                ];
            }
            bufs.push(self.dev.buffer(ctx, SEQUENCE_PARAMETER, &mut seq)?);
            let mut rate = Misc {
                kind: MISC_FRAME_RATE,
                data: FrameRate {
                    framerate: self.fps,
                    flags: 0,
                    reserved: [0; 4],
                },
            };
            bufs.push(self.dev.buffer(ctx, MISC_PARAMETER, &mut rate)?);
        }
        if idr || self.rate_changed {
            self.rate_changed = false;
            let mut rc = RateControl::zeroed();
            rc.bits_per_second = bps;
            rc.target_percentage = 100;
            rc.window_size = 1000;
            rc.initial_qp = INITIAL_QP as u32;
            rc.min_qp = 10;
            rc.max_qp = 51;
            // disable_frame_skip: every frame is sent.
            rc.rc_flags = 1 << 1;
            let mut rc = Misc {
                kind: MISC_RATE_CONTROL,
                data: rc,
            };
            bufs.push(self.dev.buffer(ctx, MISC_PARAMETER, &mut rc)?);
            // A quarter second's bits of buffer: a keyframe can't burst
            // far above the rate (and hold up the frames after it).
            let mut hrd = Misc {
                kind: MISC_HRD,
                data: Hrd {
                    initial_buffer_fullness: bps / 8,
                    buffer_size: bps / 4,
                    reserved: [0; 4],
                },
            };
            bufs.push(self.dev.buffer(ctx, MISC_PARAMETER, &mut hrd)?);
            let mut max = Misc {
                kind: MISC_MAX_FRAME_SIZE,
                data: MaxFrameSize {
                    kind: MISC_MAX_FRAME_SIZE,
                    max_frame_size: (bps / self.fps).saturating_mul(MAX_FRAME),
                    reserved: [0; 4],
                },
            };
            bufs.push(self.dev.buffer(ctx, MISC_PARAMETER, &mut max)?);
        }

        let frame_num = self.since_idr % (1 << LOG2_MAX_FRAME_NUM);
        let order = (self.since_idr.wrapping_mul(2) & 0x7fff_ffff) as i32;
        let reference = (!idr).then(|| Picture {
            id: self.recon[self.current ^ 1],
            frame_idx: frame_num.wrapping_sub(1) % (1 << LOG2_MAX_FRAME_NUM),
            flags: PICTURE_SHORT_TERM_REFERENCE,
            top_order: order.saturating_sub(2),
            bottom_order: 0,
            reserved: [0; 4],
        });

        let mut pic = PictureParameter::zeroed();
        pic.current = Picture {
            id: self.recon[self.current],
            frame_idx: frame_num,
            flags: 0,
            top_order: order,
            bottom_order: 0,
            reserved: [0; 4],
        };
        pic.references = [Picture::NONE; 16];
        if let Some(r) = reference {
            pic.references[0] = r;
        }
        pic.coded_buf = self.coded;
        pic.frame_num = frame_num as u16;
        pic.pic_init_qp = INITIAL_QP;
        // idr_pic_flag, reference_pic_flag 1,
        // deblocking_filter_control_present_flag.
        pic.pic_fields = u32::from(idr) | 1 << 1 | 1 << 9;
        bufs.push(self.dev.buffer(ctx, PICTURE_PARAMETER, &mut pic)?);

        let mut slice = SliceParameter::zeroed();
        slice.num_macroblocks = mbw * mbh;
        slice.macroblock_info = INVALID_SURFACE;
        slice.slice_type = if idr { SLICE_I } else { SLICE_P };
        slice.idr_pic_id = self.idrs;
        slice.ref_pic_list0 = [Picture::NONE; 32];
        slice.ref_pic_list1 = [Picture::NONE; 32];
        if let Some(r) = reference {
            slice.ref_pic_list0[0] = r;
        }
        bufs.push(self.dev.buffer(ctx, SLICE_PARAMETER, &mut slice)?);
        Some(())
    }

    /// The coded buffer's bytes (Annex B).
    fn coded_bytes(&self) -> Option<Vec<u8>> {
        let mut seg: *mut c_void = std::ptr::null_mut();
        if call!(self.dev, map_buffer, self.coded, &mut seg) != OK {
            return None;
        }
        let Some(first) = std::ptr::NonNull::new(seg.cast::<CodedSegment>()) else {
            call!(self.dev, unmap_buffer, self.coded);
            return None;
        };
        let mut out = Vec::new();
        // A frame is never larger than its coded buffer: more (a driver
        // fault, a cycle in the list) fails the frame.
        let mut ok = true;
        let mut next = Some(first);
        while let Some(p) = next {
            // SAFETY: a mapped coded buffer is a list of segments, each
            // pointing at `size` bytes and at the next (or null), valid
            // until the unmap below; `p` is not null.
            let s = unsafe { p.as_ref() };
            if s.status & CODED_SLICE_OVERFLOW != 0
                || out.len().saturating_add(s.size as usize) > self.coded_size
            {
                ok = false;
                break;
            }
            if !s.buf.is_null() {
                // SAFETY: as above; `buf` is not null.
                out.extend_from_slice(unsafe {
                    std::slice::from_raw_parts(s.buf as *const u8, s.size as usize)
                });
            }
            next = std::ptr::NonNull::new(s.next.cast::<CodedSegment>());
        }
        call!(self.dev, unmap_buffer, self.coded);
        ok.then_some(out)
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        if self.coded != 0 {
            call!(self.dev, destroy_buffer, self.coded);
        }
        if self.context != 0 {
            call!(self.dev, destroy_context, self.context);
        }
        if self.recon[0] != 0 {
            call!(self.dev, destroy_surfaces, self.recon.as_mut_ptr(), 2);
        }
        if self.input != 0 {
            call!(self.dev, destroy_surfaces, &mut self.input, 1);
        }
        call!(self.dev, destroy_config, self.config);
    }
}

/// An encoder config: constrained baseline, CBR, 4:2:0.
fn config(d: &Device) -> Option<u32> {
    let mut attribs = [
        ConfigAttrib {
            kind: ATTRIB_RT_FORMAT,
            value: RT_YUV420,
        },
        ConfigAttrib {
            kind: ATTRIB_RATE_CONTROL,
            value: RC_CBR,
        },
    ];
    d.config(
        PROFILE_CONSTRAINED_BASELINE,
        ENTRYPOINT_ENC_SLICE,
        &mut attribs,
    )
}

/// I420 into a mapped NV12 image (luma rows, then interleaved chroma).
fn write_nv12(image: &Image, data: &mut [u8], i420: &[u8], w: usize, h: usize) -> Option<()> {
    let (cw, ch) = (w / 2, h / 2);
    if w == 0 || h == 0 || i420.len() < w * h + 2 * cw * ch {
        return None;
    }
    let (y, c) = i420.split_at(w * h);
    let (u, v) = c.split_at(cw * ch);
    let (y_off, y_pitch) = (image.offsets[0] as usize, image.pitches[0] as usize);
    let (c_off, c_pitch) = (image.offsets[1] as usize, image.pitches[1] as usize);
    if y_pitch < w || c_pitch < w {
        return None;
    }
    let luma = data.get_mut(y_off..y_off.checked_add(y_pitch * (h - 1) + w)?)?;
    for (dst, src) in luma.chunks_mut(y_pitch).zip(y.chunks_exact(w)) {
        dst[..w].copy_from_slice(src);
    }
    let chroma = data.get_mut(c_off..c_off.checked_add(c_pitch * (ch - 1) + w)?)?;
    for ((dst, u), v) in chroma
        .chunks_mut(c_pitch)
        .zip(u.chunks_exact(cw))
        .zip(v.chunks_exact(cw))
    {
        for ((pair, &u), &v) in dst[..w].as_chunks_mut::<2>().0.iter_mut().zip(u).zip(v) {
            *pair = [u, v];
        }
    }
    Some(())
}

/// The lowest level (A.3.1, table A-1) that takes `mbs` macroblocks a
/// frame at `fps`.
fn level(mbs: u32, fps: u32) -> u8 {
    // (MaxFS, MaxMBPS, level_idc)
    const LEVELS: [(u32, u32, u8); 15] = [
        (99, 1485, 10),
        (396, 3000, 11),
        (396, 6000, 12),
        (396, 11880, 13),
        (792, 19800, 21),
        (1620, 20250, 22),
        (1620, 40500, 30),
        (3600, 108000, 31),
        (5120, 216000, 32),
        (8192, 245760, 40),
        (8192, 245760, 41),
        (8704, 522240, 42),
        (22080, 589824, 50),
        (36864, 983040, 51),
        (36864, 2073600, 52),
    ];
    let rate = mbs.saturating_mul(fps);
    LEVELS
        .iter()
        .find(|&&(fs, mbps, _)| mbs <= fs && rate <= mbps)
        .map_or(52, |l| l.2)
}

/// Bits written MSB first, as H.264's syntax has them.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    byte: u8,
    used: u32,
}

impl Bits {
    /// `n` bits of `v`.
    fn u(&mut self, n: u32, v: u32) {
        for i in (0..n).rev() {
            self.byte = self.byte << 1 | (v >> i & 1) as u8;
            self.used += 1;
            if self.used == 8 {
                self.out.push(self.byte);
                (self.byte, self.used) = (0, 0);
            }
        }
    }

    fn flag(&mut self, f: bool) {
        self.u(1, u32::from(f));
    }

    /// ue(v): Exp-Golomb.
    fn ue(&mut self, v: u32) {
        let x = u64::from(v) + 1;
        let len = 64 - x.leading_zeros();
        self.u(len - 1, 0);
        for i in (0..len).rev() {
            self.u(1, (x >> i & 1) as u32);
        }
    }

    /// se(v): signed Exp-Golomb.
    fn se(&mut self, v: i32) {
        let m = if v > 0 {
            2 * v.unsigned_abs() - 1
        } else {
            2 * v.unsigned_abs()
        };
        self.ue(m);
    }

    /// rbsp_trailing_bits: a 1, then zeros to the byte.
    fn finish(mut self) -> Vec<u8> {
        self.u(1, 1);
        while self.used != 0 {
            self.u(1, 0);
        }
        self.out
    }
}

/// The sequence parameter set (7.3.2.1.1) the driver's slices fit.
fn sps(width: u32, height: u32, fps: u32) -> Vec<u8> {
    let (mbw, mbh) = (width.div_ceil(16), height.div_ceil(16));
    let mut b = Bits::default();
    b.u(8, 66); // profile_idc: baseline
    // constraint_set0 and set1: constrained baseline.
    b.u(8, 0b1100_0000);
    b.u(8, u32::from(level(mbw * mbh, fps)));
    b.ue(0); // seq_parameter_set_id
    b.ue(LOG2_MAX_FRAME_NUM - 4);
    b.ue(2); // pic_order_cnt_type
    b.ue(1); // max_num_ref_frames
    b.flag(false); // gaps_in_frame_num_value_allowed_flag
    b.ue(mbw - 1);
    b.ue(mbh - 1);
    b.flag(true); // frame_mbs_only_flag
    b.flag(true); // direct_8x8_inference_flag
    let crop = (mbw * 16 - width, mbh * 16 - height);
    b.flag(crop != (0, 0));
    if crop != (0, 0) {
        // In 4:2:0's units of two samples: left, right, top, bottom.
        b.ue(0);
        b.ue(crop.0 / 2);
        b.ue(0);
        b.ue(crop.1 / 2);
    }
    b.flag(true); // vui_parameters_present_flag
    b.flag(false); // aspect_ratio_info_present_flag
    b.flag(false); // overscan_info_present_flag
    b.flag(false); // video_signal_type_present_flag
    b.flag(false); // chroma_loc_info_present_flag
    b.flag(false); // timing_info_present_flag
    b.flag(false); // nal_hrd_parameters_present_flag
    b.flag(false); // vcl_hrd_parameters_present_flag
    b.flag(false); // pic_struct_present_flag
    // bitstream_restriction: no reordering, one frame buffered, so a
    // decoder shows each frame as soon as it's decoded.
    b.flag(true);
    b.flag(true); // motion_vectors_over_pic_boundaries_flag
    b.ue(0); // max_bytes_per_pic_denom
    b.ue(0); // max_bits_per_mb_denom
    b.ue(15); // log2_max_mv_length_horizontal
    b.ue(15); // log2_max_mv_length_vertical
    b.ue(0); // max_num_reorder_frames
    b.ue(1); // max_dec_frame_buffering
    b.finish()
}

/// The picture parameter set (7.3.2.2) the driver's slices fit.
fn pps() -> Vec<u8> {
    let mut b = Bits::default();
    b.ue(0); // pic_parameter_set_id
    b.ue(0); // seq_parameter_set_id
    b.flag(false); // entropy_coding_mode_flag: CAVLC
    b.flag(false); // bottom_field_pic_order_in_frame_present_flag
    b.ue(0); // num_slice_groups_minus1
    b.ue(0); // num_ref_idx_l0_default_active_minus1
    b.ue(0); // num_ref_idx_l1_default_active_minus1
    b.flag(false); // weighted_pred_flag
    b.u(2, 0); // weighted_bipred_idc
    b.se(i32::from(INITIAL_QP) - 26); // pic_init_qp_minus26
    b.se(0); // pic_init_qs_minus26
    b.se(0); // chroma_qp_index_offset
    b.flag(true); // deblocking_filter_control_present_flag
    b.flag(false); // constrained_intra_pred_flag
    b.flag(false); // redundant_pic_cnt_present_flag
    b.finish()
}

/// A NAL unit: its header byte, then the RBSP with emulation prevention.
fn nal(header: u8, rbsp: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rbsp.len() + 4);
    out.push(header);
    let mut zeros = 0;
    for &b in rbsp {
        if zeros >= 2 && b <= 3 {
            out.push(3);
            zeros = 0;
        }
        out.push(b);
        zeros = if b == 0 { zeros + 1 } else { 0 };
    }
    out
}

/// An Annex B stream's NAL units, start codes (and the zero bytes before
/// them) stripped.
fn nal_units(stream: &[u8]) -> Vec<Vec<u8>> {
    let mut starts = Vec::new();
    let mut i = 0;
    while i + 3 <= stream.len() {
        if stream[i] == 0 && stream[i + 1] == 0 && stream[i + 2] == 1 {
            starts.push(i + 3);
            i += 3;
        } else {
            i += 1;
        }
    }
    starts
        .iter()
        .enumerate()
        .filter_map(|(n, &s)| {
            let mut end = starts.get(n + 1).map_or(stream.len(), |&next| next - 3);
            while end > s && stream[end - 1] == 0 {
                end -= 1;
            }
            (end > s).then(|| stream[s..end].to_vec())
        })
        .collect()
}

#[cfg(test)]
#[path = "vaapi_h264_tests.rs"]
mod tests;
