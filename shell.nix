# A development shell with everything OST builds with: the desktop app
# (Qt 6, QtWebEngine, FFmpeg, PipeWire, webrtc-audio-processing, lld) and
# teams-cli (with call audio and video). The same dependencies as
# desktop/packaging/debian/control and docs/desktop.md, from nixpkgs 25.11:
#
#   nix-shell --run 'cargo build -p ost-desktop'
{ pkgs ? (import (builtins.fetchTarball {
  url = "https://github.com/nixos/nixpkgs/tarball/25.11";
  sha256 = "1zn1lsafn62sz6azx6j735fh4vwwghj8cc9x91g5sx2nrg23ap9k";
}) {}) }:

pkgs.mkShell {
  name = "ost";

  nativeBuildInputs = with pkgs; [
    # General tools
    just
    jq
    ripgrep
    fd
    gh

    # Rust
    rustc
    cargo
    rust-analyzer
    clippy
    rustfmt

    # Build tools: CXX-Qt's C++ (clang), the link (lld: GNU ld drops some
    # of the Qt and FFmpeg objects), openh264 (nasm), bindgen (libclang)
    gnumake
    cmake
    pkg-config
    nasm
    clang
    lld
    llvmPackages.libclang
    qt6.qtshadertools
  ];

  buildInputs = with pkgs; [
    # Qt 6 and the modules the desktop app uses
    qt6.qtbase
    qt6.qtdeclarative
    qt6.qtmultimedia
    qt6.qtwebengine
    qt6.qtwebchannel
    qt6.qtsvg
    qt6.qtwayland
    qt6.qtimageformats

    # Media and devices
    ffmpeg
    alsa-lib
    pipewire
    opus
    webrtc-audio-processing_1
    dbus
    openssl

    # teams-cli's video-capture viewer (V4L2, SDL2)
    v4l-utils
    linuxHeaders
    SDL2
  ];

  shellHook = ''
    export QMAKE="${pkgs.qt6.qtbase}/bin/qmake"
    export LIBCLANG_PATH="${pkgs.llvmPackages.libclang.lib}/lib"
    export BINDGEN_EXTRA_CLANG_ARGS="-I${pkgs.linuxHeaders}/include -I${pkgs.glibc.dev}/include"
  '';
}
