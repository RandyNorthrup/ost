// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The camera code that runs without a camera: fitting and handing on
//! frames, the avatar camera, and finding a camera in a list.

use super::*;

fn frame(width: u32, height: u32, luma: u8) -> YuvFrame {
    let n = (width * height) as usize;
    let mut data = vec![luma; n];
    data.extend(std::iter::repeat_n(128u8, n / 2));
    YuvFrame {
        width,
        height,
        data,
    }
}

#[test]
fn frames_are_scaled_down_to_fit_and_never_up() {
    // 1280x720 into 640x480: 640x360, the same shape, a whole I420 frame.
    let f = fit(frame(1280, 720, 200), (640, 480));
    assert_eq!((f.width, f.height), (640, 360));
    assert_eq!(f.data.len(), 640 * 360 * 3 / 2);
    assert!(f.data[..640 * 360].iter().all(|&y| y == 200));
    // Smaller than wanted: handed on as it is.
    let small = frame(320, 240, 7);
    let ptr = small.data.as_ptr();
    let f = fit(small, (640, 480));
    assert_eq!((f.width, f.height), (320, 240));
    assert_eq!(f.data.as_ptr(), ptr, "not copied");
    // A wanted size below 2x2 still gives a frame.
    let f = fit(frame(64, 64, 1), (0, 0));
    assert_eq!((f.width, f.height), (2, 2));
}

#[test]
fn frames_are_handed_on_until_nobody_takes_them() {
    let (tx, rx) = mpsc::sync_channel(1);
    assert!(deliver(frame(4, 2, 1), &tx));
    // The receiver is behind: this frame is lost, capture goes on.
    assert!(deliver(frame(4, 2, 2), &tx));
    assert_eq!(rx.try_recv().unwrap().data[0], 1);
    drop(rx);
    assert!(!deliver(frame(4, 2, 3), &tx));
}

#[test]
fn the_avatar_camera_runs_without_a_device_and_stops_when_dropped() {
    // The Avatars app isn't drawing (no avatar chosen): no frames, but the
    // camera runs, and stopping it ends its thread.
    let (cap, rx) = CameraCapture::start(Some(AVATAR_DEVICE), 64, 48, 50).unwrap();
    assert!(matches!(
        rx.recv_timeout(Duration::from_millis(100)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    let started = Instant::now();
    drop(cap);
    assert!(started.elapsed() < STOP_WAIT);
    assert!(matches!(
        rx.recv_timeout(Duration::from_millis(500)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
}

#[test]
fn cameras_are_found_by_id_or_by_a_saved_v4l2_path() {
    let list = vec![
        CameraInfo {
            id: format!("{PIPEWIRE_PREFIX}v4l2_input.usb-cam"),
            name: "USB camera".into(),
            v4l2_path: Some("/dev/video4".into()),
        },
        CameraInfo {
            id: "/dev/video20".into(),
            name: "OST test camera A".into(),
            v4l2_path: Some("/dev/video20".into()),
        },
    ];
    assert_eq!(
        find(&list, "pipewire:v4l2_input.usb-cam").map(|c| c.name.as_str()),
        Some("USB camera")
    );
    // A path saved before PipeWire offered the camera finds it.
    assert_eq!(
        find(&list, "/dev/video4").map(|c| c.id.as_str()),
        Some("pipewire:v4l2_input.usb-cam")
    );
    assert_eq!(
        find(&list, "/dev/video20").map(|c| c.name.as_str()),
        Some("OST test camera A")
    );
    assert!(find(&list, "/dev/video9").is_none());
    // The same ID is the same camera without looking at any.
    assert!(same_camera("/dev/video20", "/dev/video20"));
    // Through V4L2 a camera's node is its own path.
    if !camera_pw::use_portal() {
        assert_eq!(v4l2_path("/dev/video20").as_deref(), Some("/dev/video20"));
        assert_eq!(v4l2_path(AVATAR_DEVICE), None);
    }
}
