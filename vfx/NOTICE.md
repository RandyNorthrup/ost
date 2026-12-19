# Third-party files

| File | Source | Licence |
|---|---|---|
| `selfie_segmentation_landscape.onnx` (SHA-256 `7a0adcfdb1715d3b0ff0f61486d8a181c33f4a208343a5abfccbc6540e872d24`, 462,338 bytes) | MediaPipe Selfie Segmentation, landscape (Google, [MediaPipe](https://github.com/google-ai-edge/mediapipe)), as exported to ONNX for Transformers.js in [onnx-community/mediapipe_selfie_segmentation_landscape](https://huggingface.co/onnx-community/mediapipe_selfie_segmentation_landscape) (`onnx/model.onnx`) | Apache License 2.0 |

The model is a data file that tract reads, not code: it holds the network's
weights and its graph of standard ONNX operators. It is byte for byte the
file the repository above publishes; to check, download its
`onnx/model.onnx` and compare its SHA-256 with the one above (checked on
2026-12-14). It replaced PP-HumanSeg 2023mar (OpenCV Zoo), which took
45 ms a mask on one core against this one's 6 to 7 ms.

## Downloaded at run time

These aren't in the repository or shipped with OST. OST downloads them on first need into its cache folder (`~/.cache/ost/models/`, or `$XDG_CACHE_HOME/ost/models/`), checks each against a pinned SHA-256 and uses it only if it matches.

| File | Source | Licence |
|---|---|---|
| `3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx` (voice isolation; SHA-256 `98daf9bcf1c8abf3db374fec4c27a5eda7c58705bb3f180d057b085a72a88bb5`, 29,596,979 bytes) | CAM++ speaker verification model trained on VoxCeleb, from [3D-Speaker](https://github.com/modelscope/3D-Speaker) (Alibaba DAMO Academy speech lab; ModelScope `iic/speech_campplus_sv_en_voxceleb_16k`), as exported to ONNX by sherpa-onnx; downloaded from sherpa-onnx's [speaker-recongition-models](https://github.com/k2-fsa/sherpa-onnx/releases/tag/speaker-recongition-models) release | Apache License 2.0 |

| `movenet_singlepose_lightning.onnx` (sign language detection; SHA-256 `1ad4f8d6c2f776a9967db3993c9ca740bc350104f9d37c151dc183fc29a464ad`, 9,413,268 bytes) | MoveNet SinglePose Lightning (Google; [TensorFlow Hub](https://www.kaggle.com/models/google/movenet)), as exported to ONNX for Transformers.js in [Xenova/movenet-singlepose-lightning](https://huggingface.co/Xenova/movenet-singlepose-lightning) (`onnx/model.onnx` at commit `ed0f314bb7356fd1dbf1e4f52c2d40791bf6534f`) | Apache License 2.0 |

The models run with [tract](https://github.com/sonos/tract) (MIT or Apache 2.0).

The voice isolation tests that need its model load it from the path in `OST_VOICE_ISOLATION_MODEL` and are skipped without it; the sign language detection tests likewise from `OST_SIGN_DETECTION_MODEL`.

`testdata/*.wav` are synthetic speech made with [Piper](https://github.com/rhasspy/piper) voice en_US libritts_r (medium; trained on LibriTTS-R, CC BY 4.0), speakers 100 and 5.
