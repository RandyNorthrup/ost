// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! web_gpu.rs: the choice for each kind of driver and each setting, and the
//! question asked in a process of its own.

use super::*;
use std::collections::HashMap;

/// A start with these variables and arguments, on a PC with a DRM render
/// node or not, and WSL's GPU device or not.
fn at(env: &[(&str, &str)], args: &[&str], dxg: bool, render_node: bool) -> Situation {
    let env: HashMap<&str, OsString> = env.iter().map(|(k, v)| (*k, v.into())).collect();
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let flags = env.get("QTWEBENGINE_CHROMIUM_FLAGS").cloned();
    Situation::read(|k| env.get(k).cloned(), flags, &args, dxg, render_node)
}

fn driver(renderer: &str, vendor: &str, exports: bool) -> Found {
    Found {
        renderer: renderer.into(),
        vendor: vendor.into(),
        imports: exports,
        exports,
        gbm: exports,
        qt: (6, 10, 2),
    }
}

const WAYLAND: (&str, &str) = ("WAYLAND_DISPLAY", "wayland-0");
const X11: (&str, &str) = ("DISPLAY", ":0");

/// Each driver, asked: only one that can't share, and that Qt WebEngine and
/// Chromium have no way of their own for, gets the flag.
#[test]
fn the_choice_for_each_driver() {
    let d3d12_intel = driver("D3D12 (Example Intel GPU)", "Microsoft Corporation", false);
    let d3d12_nvidia = driver("D3D12 (NVIDIA Example)", "Microsoft Corporation", false);
    let imports_only = |qt| Found {
        imports: true,
        gbm: true,
        qt,
        ..driver("Example GPU", "Example", false)
    };
    for (what, found, falls_back, says) in [
        (
            "Mesa's D3D12",
            d3d12_intel,
            true,
            "D3D12 (Example Intel GPU) can't",
        ),
        (
            "D3D12 on an NVIDIA GPU",
            d3d12_nvidia,
            true,
            "D3D12 (NVIDIA Example) can't",
        ),
        (
            "D3D12 beside a device of the X server's",
            driver("D3D12 (Example GPU)", "Microsoft Corporation", true),
            true,
            "D3D12 (Example GPU) can't",
        ),
        (
            "llvmpipe that can't export",
            driver("llvmpipe (LLVM 21, 256 bits)", "Mesa", false),
            false,
            "draws in software",
        ),
        (
            "llvmpipe that can",
            driver("llvmpipe (LLVM 21, 256 bits)", "Mesa", true),
            false,
            "can share",
        ),
        (
            "softpipe",
            driver("softpipe", "Mesa", false),
            false,
            "draws in software",
        ),
        (
            "a native GPU",
            driver("Mesa Intel(R) Example", "Intel", true),
            false,
            "can share",
        ),
        (
            "NVIDIA's driver",
            driver("NVIDIA Example/PCIe/SSE2", "NVIDIA Corporation", false),
            false,
            "its own way",
        ),
        (
            "NVIDIA's driver, its renderer not told",
            driver("", "NVIDIA Corporation", false),
            false,
            "its own way",
        ),
        (
            "another GPU without an export",
            driver("zink Vulkan 1.3 (Example GPU)", "Mesa", false),
            true,
            "zink Vulkan 1.3 (Example GPU) can't",
        ),
        ("no name", driver("", "", false), false, "couldn't tell"),
        // GBM without the EGL export serves Qt WebEngine from Qt 6.11.1 on.
        (
            "GBM only, Qt 6.10.2",
            imports_only((6, 10, 2)),
            true,
            "can't share",
        ),
        (
            "GBM only, Qt 6.11.0",
            imports_only((6, 11, 0)),
            true,
            "can't share",
        ),
        (
            "GBM only, Qt 6.11.1",
            imports_only((6, 11, 1)),
            false,
            "can share",
        ),
        (
            "GBM only, Qt 6.12.1",
            imports_only((6, 12, 1)),
            false,
            "can share",
        ),
    ] {
        let decision = decide(&at(&[WAYLAND], &[], true, false), |_| Ok(found.clone()));
        assert_eq!(decision.fall_back, falls_back, "{what}: {}", decision.line);
        assert!(decision.line.contains(says), "{what}: {}", decision.line);
        assert_eq!(decision.line.contains(FALLBACK), falls_back, "{what}");
    }
}

/// What the person set wins, and nothing is asked: even a switch a release
/// build drops, and an empty value.
#[test]
fn what_the_person_set_wins_unasked() {
    for (name, value) in [
        ("QTWEBENGINE_CHROMIUM_FLAGS", "--disable-gpu"),
        ("QTWEBENGINE_CHROMIUM_FLAGS", "--remote-debugging-port=9333"),
        ("QTWEBENGINE_CHROMIUM_FLAGS", ""),
        ("QTWEBENGINE_FORCE_USE_GBM", "0"),
        ("QTWEBENGINE_FORCE_USE_GBM", "1"),
    ] {
        let decision = decide(&at(&[WAYLAND, (name, value)], &[], true, false), |_| {
            panic!("asked, with {name}={value}")
        });
        assert!(!decision.fall_back, "{name}={value}");
        assert!(decision.line.contains(name), "{}", decision.line);
    }
}

/// Where web views don't take the way that can fail, or there is no display,
/// nothing is asked and nothing changes.
#[test]
fn what_is_not_asked() {
    for (what, env, args) in [
        (
            "software",
            vec![WAYLAND, ("QT_QUICK_BACKEND", "software")],
            vec![],
        ),
        (
            "software, old name",
            vec![WAYLAND, ("QMLSCENE_DEVICE", "software")],
            vec![],
        ),
        (
            "Vulkan",
            vec![WAYLAND, ("QSG_RHI_BACKEND", "vulkan")],
            vec![],
        ),
        ("no display", vec![], vec![]),
        (
            "offscreen",
            vec![WAYLAND, X11, ("QT_QPA_PLATFORM", "offscreen")],
            vec![],
        ),
        (
            "offscreen, asked for",
            vec![WAYLAND, X11],
            vec!["-platform", "offscreen"],
        ),
        (
            "X11 without OpenGL",
            vec![X11, ("QT_XCB_GL_INTEGRATION", "none")],
            vec![],
        ),
        (
            "a socket for one client",
            vec![WAYLAND, ("WAYLAND_SOCKET", "7")],
            vec![],
        ),
        ("another X server", vec![X11], vec!["-display", ":7"]),
    ] {
        let decision = decide(&at(&env, &args, true, false), |_| panic!("asked: {what}"));
        assert!(!decision.fall_back, "{what}");
        assert!(decision.line.starts_with("nothing changed: "), "{what}");
    }
    // OpenGL by name, and the GPU backend by name, are the usual way.
    for set in [("QSG_RHI_BACKEND", "opengl"), ("QT_QUICK_BACKEND", "rhi")] {
        assert_eq!(at(&[WAYLAND, set], &[], true, false).skip, None, "{set:?}");
    }
}

/// The ways Qt would draw, in its order.
#[test]
fn the_ways_are_qts() {
    use Way::{EglWayland, EglX11, GlxX11};
    let session = ("XDG_SESSION_TYPE", "wayland");
    for (env, args, ways) in [
        (vec![WAYLAND, X11], vec![], vec![EglWayland, GlxX11]),
        (vec![session, X11], vec![], vec![EglWayland, GlxX11]),
        (vec![X11], vec![], vec![GlxX11]),
        (
            vec![X11, ("QT_XCB_GL_INTEGRATION", "xcb_egl")],
            vec![],
            vec![EglX11],
        ),
        (
            vec![WAYLAND, X11, ("QT_QPA_PLATFORM", "xcb")],
            vec![],
            vec![GlxX11],
        ),
        (
            vec![WAYLAND, X11, ("QT_QPA_PLATFORM", "xcb;wayland")],
            vec![],
            vec![GlxX11, EglWayland],
        ),
        (
            vec![WAYLAND, X11, ("QT_QPA_PLATFORM", "xcb")],
            vec!["-platform", "wayland:x=1"],
            vec![EglWayland],
        ),
    ] {
        assert_eq!(at(&env, &args, true, false).ways, ways, "{env:?} {args:?}");
    }
}

/// EGL costs a start its driver's loading: only a cheap sign makes OST ask.
/// GLX asks the X server first, so it always may.
#[test]
fn egl_is_asked_only_on_a_sign() {
    let broken = driver("Example GPU", "Example", false);
    for (env, dxg, render_node, asked) in [
        (WAYLAND, false, true, false),
        (WAYLAND, false, false, true),
        (WAYLAND, true, true, true),
        (X11, false, true, true),
    ] {
        let mut asks = 0;
        let decision = decide(&at(&[env], &[], dxg, render_node), |_| {
            asks += 1;
            Ok(broken.clone())
        });
        let what = format!("{env:?}, dxg {dxg}, render node {render_node}");
        assert_eq!(asks == 1, asked, "{what}");
        assert_eq!(decision.fall_back, asked, "{what}");
    }
}

/// Under WSL an X server that hands out a DRM device doesn't settle it: the
/// driver is asked for its name there too, and nowhere else.
#[test]
fn under_wsl_the_x_servers_word_is_not_enough() {
    // (As the probe answers: the X server alone says no name.)
    let mut asked = Vec::new();
    let mut ask = |way| {
        asked.push(way);
        Ok(match way {
            Way::GlxX11 => driver("", "", true),
            _ => driver("D3D12 (Example GPU)", "Microsoft Corporation", true),
        })
    };
    let wsl = decide(&at(&[X11], &[], true, true), &mut ask);
    assert!(wsl.fall_back, "{}", wsl.line);
    let native = decide(&at(&[X11], &[], false, true), &mut ask);
    assert!(!native.fall_back, "{}", native.line);
    assert_eq!(asked, [Way::GlxX11Named, Way::GlxX11]);
}

/// No answer changes nothing; the next way Qt would try is asked first.
#[test]
fn no_answer_changes_nothing() {
    let both = at(&[WAYLAND, X11], &[], true, false);
    let decision = decide(&both, |way| Err(format!("no {way:?}")));
    assert!(!decision.fall_back);
    assert!(
        decision.line.contains("couldn't tell") && decision.line.contains("no GlxX11"),
        "{}",
        decision.line
    );
    let decision = decide(&both, |way| match way {
        Way::EglWayland => Err("no Wayland display".into()),
        _ => Ok(driver(
            "D3D12 (Example GPU)",
            "Microsoft Corporation",
            false,
        )),
    });
    assert!(decision.fall_back, "{}", decision.line);
}

#[test]
fn an_answer_is_read_whole_or_not_at_all() {
    let whole = "qt=6.12.1\nvendor=Old\nvendor=Example\nrenderer=Example\u{1b}[1m GPU\n\
                 imports=1\nexports=0\ngbm=1\n";
    let found = Found::parse(whole).unwrap();
    // (The last vendor wins; nothing a terminal would act on is kept.)
    assert_eq!(found.renderer, "Example[1m GPU");
    assert_eq!(found.vendor, "Example");
    assert_eq!(
        (found.imports, found.exports, found.gbm),
        (true, false, true)
    );
    assert_eq!(found.qt, (6, 12, 1));
    assert_eq!(
        Found::parse(&format!("{whole}error=no OpenGL context\n")),
        Err("no OpenGL context".into())
    );
    for cut in [
        "",
        "imports=1\nexports=0\n",
        "imports=yes\nexports=0\ngbm=0\n",
    ] {
        assert!(
            Found::parse(cut).unwrap_err().contains("isn't whole"),
            "{cut:?}"
        );
    }
    let long = format!(
        "renderer={}\nimports=0\nexports=0\ngbm=0\n",
        "x".repeat(9000)
    );
    assert_eq!(Found::parse(&long).unwrap().renderer.len(), 120);
}

#[test]
fn the_fallback_joins_osts_own_flags_once() {
    assert_eq!(with_fallback(""), FALLBACK);
    let both = with_fallback("--disable-renderer-backgrounding");
    assert_eq!(both, format!("--disable-renderer-backgrounding {FALLBACK}"));
    assert_eq!(with_fallback(&both), both);
}

/// A render node counts only when this user can open it.
#[cfg(target_os = "linux")]
#[test]
fn a_render_node_is_one_that_opens() {
    let dir = std::env::temp_dir().join(format!("ost-web-gpu-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    assert!(!has_render_node(&dir.join("dri")));
    std::fs::write(dir.join("card0"), "").unwrap();
    // (Hidden by a sandbox: the name is there and leads nowhere.)
    std::os::unix::fs::symlink("nowhere", dir.join("renderD128")).unwrap();
    assert!(!has_render_node(&dir));
    std::fs::write(dir.join("renderD129"), "").unwrap();
    assert!(has_render_node(&dir));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Runs [`one_start`] with only these variables of OST's concern, and
/// returns its `key: value` lines.
#[cfg(target_os = "linux")]
fn start(stand_in: Option<&str>, env: &[(&str, &str)]) -> HashMap<String, String> {
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child.args([
        "--exact",
        "web_gpu::tests::start_child",
        "--ignored",
        "--nocapture",
    ]);
    for name in [
        "QTWEBENGINE_CHROMIUM_FLAGS",
        "QTWEBENGINE_FORCE_USE_GBM",
        "QT_QUICK_BACKEND",
        "QMLSCENE_DEVICE",
        "QSG_RHI_BACKEND",
        "QT_QPA_PLATFORM",
        "QT_XCB_GL_INTEGRATION",
        "WAYLAND_SOCKET",
    ] {
        child.env_remove(name);
    }
    if let Some(name) = stand_in {
        child.env("OST_TEST_STAND_IN", name);
    }
    let out = child.envs(env.iter().copied()).output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    said.lines()
        .filter_map(|l| l.split_once(": "))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// Runs `f` in a process with one thread, as OST's start is: the test
/// runner's main thread, which only waits here, stays behind.
#[cfg(target_os = "linux")]
fn alone(f: fn()) {
    // SAFETY: the other thread waits for this test's end and holds no lock,
    // so the child may go on by itself; it ends below, never in the runner.
    let child = unsafe { libc::fork() };
    if child == 0 {
        let ok = std::panic::catch_unwind(f).is_ok();
        // SAFETY: ends the child at once (`println!` wrote each line).
        unsafe { libc::_exit(i32::from(!ok)) };
    }
    let mut status = -1;
    // SAFETY: this process's own child; `status` outlives the call.
    assert_eq!(unsafe { libc::waitpid(child, &mut status, 0) }, child);
    assert_eq!(status, 0, "the start failed (above)");
}

/// `main`'s steps around the choice, as one start: OST's own flags, the
/// choice, then what Qt WebEngine reads and what OST's children get.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "a process of its own, which start() runs"]
fn start_child() {
    alone(one_start);
}

#[cfg(target_os = "linux")]
fn one_start() {
    assert!(only_thread(), "not alone: the test would prove nothing");
    // (What a release build keeps of the person's flags.)
    let theirs = std::env::var("QTWEBENGINE_CHROMIUM_FLAGS").unwrap_or_default();
    crate::qt_env::set_web_flags(&crate::webengine_env(false, None, &theirs).chromium_flags);
    let args: Vec<String> = std::env::var("OST_TEST_STAND_IN")
        .iter()
        .map(|n| format!("{TEST_FLAG}{n}"))
        .collect();
    let (line, _) = choose(&args);
    let shown = |v: Option<OsString>| format!("{v:?}");
    println!("\nline: {line}");
    println!(
        "web engine: {}",
        shown(std::env::var_os("QTWEBENGINE_CHROMIUM_FLAGS"))
    );
    // The three ways OST starts programs, each asked what it was given.
    let given = |mut cmd: std::process::Command| {
        let out = cmd
            .args(["-c", "echo \"${QTWEBENGINE_CHROMIUM_FLAGS-none}\""])
            .output()
            .unwrap();
        String::from_utf8(out.stdout)
            .unwrap()
            .trim_end()
            .to_string()
    };
    let mut cmd = std::process::Command::new("sh");
    crate::qt_env::restore_for_child(&mut cmd);
    println!("child: [{}]", given(cmd));
    let mut cmd = std::process::Command::new("sh");
    cmd.envs(crate::qt_env::kept_envs());
    println!("helper: [{}]", given(cmd));
    let cmd = crate::restart_command("/bin/sh".into(), &[], None, crate::qt_env::kept());
    println!("restart: [{}]", given(cmd));
    let first = crate::audio_start::Start::for_tests(1);
    let cmd = crate::audio_restart_command("/bin/sh".into(), &[], &first, &[], None);
    println!("audio restart: [{}]", given(cmd));
}

/// The flag is where Qt WebEngine reads it, and nowhere else: neither the
/// programs OST starts nor OST started again take it for the person's.
#[cfg(target_os = "linux")]
#[test]
fn the_flag_is_osts_own() {
    let said = start(Some("d3d12"), &[]);
    assert_eq!(said["web engine"], format!("Some({FALLBACK:?})"));
    assert_eq!(
        said["line"],
        format!("{FALLBACK} added: D3D12 (Example GPU) can't share pictures with Qt Quick")
    );
    assert_eq!(said["child"], "[none]");
    assert_eq!(said["helper"], "[]");
    assert_eq!(said["restart"], "[none]");
    assert_eq!(said["audio restart"], "[none]");
}

/// The person's flags win over such a driver, and OST's children get them
/// whole, the switch a release build drops included: OST started again
/// still sees that the person set it.
#[cfg(target_os = "linux")]
#[test]
fn the_persons_flags_go_on_whole() {
    let dropped = "--remote-debugging-port=9333";
    let said = start(Some("d3d12"), &[("QTWEBENGINE_CHROMIUM_FLAGS", dropped)]);
    assert_eq!(said["web engine"], "None");
    assert!(said["line"].contains("QTWEBENGINE_CHROMIUM_FLAGS is set"));
    for who in ["child", "helper", "restart", "audio restart"] {
        assert_eq!(said[who], format!("[{dropped}]"), "{who}");
    }
}

/// A driver that can share, one that draws in software and one that crashes
/// leave the start as it was.
#[cfg(target_os = "linux")]
#[test]
fn a_crash_in_the_driver_leaves_the_start_alone() {
    for (name, says) in [
        ("shares", "can share"),
        ("llvmpipe", "in software"),
        ("crash", "the driver crashed, signal 11"),
        ("silent", "isn't whole"),
    ] {
        let said = start(Some(name), &[]);
        assert_eq!(said["web engine"], "None", "{name}");
        assert!(said["line"].contains(says), "{name}: {}", said["line"]);
    }
}

/// The real probe, with no display behind the variables: it can't tell.
#[cfg(target_os = "linux")]
#[test]
fn the_real_probe_without_a_display_cant_tell() {
    for way in [WAYLAND.0, X11.0] {
        // (:4099 is past the X servers a machine has.)
        let there_isnt = [
            ("WAYLAND_DISPLAY", ""),
            ("DISPLAY", ""),
            ("XDG_SESSION_TYPE", ""),
        ]
        .map(|(k, _)| {
            (
                k,
                if k != way {
                    ""
                } else if k == X11.0 {
                    ":4099"
                } else {
                    "ost-none"
                },
            )
        });
        let said = start(None, &there_isnt);
        assert_eq!(said["web engine"], "None", "{way}");
        // (Not asked at all with Wayland where this PC has a render node.)
        assert!(
            said["line"].contains("couldn't tell") || said["line"].contains("render node"),
            "{way}: {}",
            said["line"]
        );
    }
}

/// The real probe on the display the tests run on, if there is one: a
/// software driver changes nothing, and only one that can't share does.
#[cfg(target_os = "linux")]
#[test]
fn the_real_probe_on_this_display() {
    let said = start(None, &[]);
    let falls_back = said["web engine"] != "None";
    assert_eq!(falls_back, said["line"].contains("can't share"), "{said:?}");
    if said["line"].contains("llvmpipe") {
        assert!(!falls_back, "{said:?}");
    }
}

/// A driver that hangs is given up, and its process is gone.
#[cfg(target_os = "linux")]
#[test]
fn a_hang_in_the_driver_is_given_up() {
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    let out = child
        .args([
            "--exact",
            "web_gpu::tests::hang_child",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "a process of its own, which a_hang_in_the_driver_is_given_up runs"]
fn hang_child() {
    alone(one_hang);
}

#[cfg(target_os = "linux")]
fn one_hang() {
    assert!(only_thread());
    let answer = ask_in_a_child(Duration::from_millis(20), |fd| stand_in("hang", fd));
    assert!(
        answer.as_ref().unwrap_err().contains("no answer"),
        "{answer:?}"
    );
    // SAFETY: waits for any child of this process; no status is asked for.
    let left = unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) };
    assert_eq!(left, -1, "a child is left");
}
