//! Rendering the recorder's edit (src/clipedit.cpp, FFmpeg): the parts of
//! the recordings in order, cut and joined, with music under them.

use std::ffi::CString;

unsafe extern "C" {
    fn ost_clip_render(
        graph: *const core::ffi::c_char,
        out: *const core::ffi::c_char,
        width: i32,
        height: i32,
        error: *mut core::ffi::c_char,
        error_len: i32,
    ) -> i32;
}

/// Render `graph` (outputs [v] and [a]) to the MP4 `out`.
pub fn render(graph: &str, out: &str, width: u32, height: u32) -> anyhow::Result<()> {
    let g = CString::new(graph)?;
    let o = CString::new(out)?;
    let mut err = vec![0 as core::ffi::c_char; 512];
    // SAFETY: NUL-terminated inputs; `err` has room for the message.
    let r = unsafe {
        ost_clip_render(
            g.as_ptr(),
            o.as_ptr(),
            width as i32,
            height as i32,
            err.as_mut_ptr(),
            err.len() as i32,
        )
    };
    if r != 0 {
        let msg = unsafe { std::ffi::CStr::from_ptr(err.as_ptr()) }
            .to_string_lossy()
            .to_string();
        anyhow::bail!("Couldn't make the clip: {msg}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_renders_and_a_broken_one_fails_cleanly() {
        let dir = std::env::temp_dir().join(format!("ost-clip-edit-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("clip.mp4");
        let out = out.to_str().unwrap();
        // A generated test pattern and tone (no camera, no microphone).
        render(
            "testsrc=size=64x64:rate=30:duration=0.3,format=yuv420p[v];\
             sine=frequency=440:sample_rate=48000:duration=0.3,\
             aformat=sample_fmts=fltp:sample_rates=48000:channel_layouts=stereo[a]",
            out,
            64,
            64,
        )
        .unwrap();
        assert!(std::fs::metadata(out).unwrap().len() > 0);
        // No [a] output: an error with its reason, not a crash or a hang.
        let e = render("testsrc=size=64x64:duration=0.1[v]", out, 64, 64).unwrap_err();
        assert!(e.to_string().starts_with("Couldn't make the clip: "), "{e}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
