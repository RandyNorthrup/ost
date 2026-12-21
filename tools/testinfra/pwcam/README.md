# pwcam: a PipeWire virtual camera

There's no `/dev/video` in WSL (its kernel has no v4l2loopback), but OST takes PipeWire cameras.
pwcam publishes a `Video/Source` node with `media.role=Camera`, playing a GStreamer test pattern:
SMPTE bars scrolling, or `ball`, `snow`, `black`, or `file:` an image or video. OST lists it, and
`OST_CAMERA_DEVICE=pipewire:<name>` opens it.

```
pwcam.sh start [--name ost-testcam] [--pattern smpte|ball|snow|black|file:PATH] [--size 1280x720] [--fps 30]
pwcam.sh shot [--name N] frame.png      pwcam.sh status      pwcam.sh stop [--name N]
pwcam.sh selftest
```

Needs PipeWire, gstreamer1.0-pipewire and gstreamer1.0-tools.

`pwcam.sh selftest` checks the node's class and role, finds 8 colour bars in a captured frame,
confirms frames are moving, and confirms the node is gone after stop. It passed in a test PC's WSL.
With pwcam running, `ost-desktop --face-camera-test` opened the camera and ran
(`FACECAM running: true` on `pipewire:ost-testcam`).
