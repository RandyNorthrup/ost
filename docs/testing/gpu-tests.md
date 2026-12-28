# GPU tests

The VA-API codecs' tests (`src/calling/vaapi_h264_dec.rs`, `vaapi_h264.rs`
and `vaapi_jpeg.rs`) decode and encode on a GPU, and compare the pictures
with OpenH264's and the CPU JPEG decoder's. CI's runners have no VA-API
device, so there they print "no VA-API … here: skipped" and pass.

**`OST_GPU_TESTS=1`** asks for the GPU: a test that finds no VA-API device,
or no decoder or encoder it needs on it, fails instead of skipping. Set it
on every run meant for a GPU, or a missing driver reads as a pass. Unset,
empty or `0`, the tests skip.

Their streams and pictures (`src/calling/testdata`) are built into the test
executable with `include_bytes!`. It needs no source tree, no fixed
directory and no root: copy it to the machine and run it from anywhere.

## On a machine with a GPU

The user needs to be able to open the render node (`/dev/dri/renderD128`;
the `render` group on Debian and Ubuntu, or a desktop session's own access),
and libva with the GPU's driver installed (`intel-media-va-driver` for
Intel's iHD); `vainfo` lists what the driver offers.

From a source tree:

```sh
OST_GPU_TESTS=1 cargo test --features audio,video --lib calling::vaapi -- --nocapture
```

With a test executable built elsewhere (the Agent build workflow's
`tests-bin` task with the filter `teams-cli`, or
`cargo test --release --no-run --features audio,video --lib`), copied to
the machine:

```sh
cd /tmp && OST_GPU_TESTS=1 ./teams_cli-<hash> calling::vaapi --nocapture
```

`calling::vaapi` runs the three codecs' tests and nothing else. The same
command without a device must fail; `OST_VAAPI=0`, which turns the GPU off,
shows that it does:

```sh
OST_VAAPI=0 OST_GPU_TESTS=1 ./teams_cli-<hash> calling::vaapi
```

## Chips without an encoder OST can use

The encoder needs a constant bitrate (`VA_RC_CBR`). Intel's iHD driver on
a CometLake chip (10th generation Core, iHD 26.1.2) offers H.264 encoding
with a constant quality only: `vainfo -a` says
`VAConfigAttribRateControl: VA_RC_CQP`. On such a machine three tests fail
with "no VA-API H.264 encoder here", and that is right: they need another
chip or driver. The rest of the run, leaving them out:

```sh
OST_GPU_TESTS=1 ./teams_cli-<hash> calling::vaapi --nocapture \
  --skip the_encoder_keeps_its_bitrate_within_its_level \
  --skip the_gpu_encodes_what_openh264_decodes \
  --skip our_gpu_encoders_stream_is_bit_exact
```
