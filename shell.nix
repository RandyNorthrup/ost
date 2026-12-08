# A development shell with everything OST builds with: the desktop app
# (Qt 6, QtWebEngine, FFmpeg, PipeWire, webrtc-audio-processing, lld) and
# teams-cli (with call audio and video). The same dependencies as
# desktop/packaging/debian/control and docs/desktop.md, from nixpkgs 25.11:
#
#   nix-shell --run 'cargo build -p ost-desktop'
#
# "25.11" is nixpkgs' release tag (commit 871b9fd2, tagged 2025-11-30), not
# a branch: the tarball doesn't move, so its sha256 holds.
{ pkgs ? (import (builtins.fetchTarball {
  url = "https://github.com/nixos/nixpkgs/tarball/25.11";
  sha256 = "1zn1lsafn62sz6azx6j735fh4vwwghj8cc9x91g5sx2nrg23ap9k";
}) {}) }:

let
  # One Qt prefix with every module OST uses, so qmake (which CXX-Qt asks
  # where Qt is) finds them all, as in a distribution's /usr.
  qt = pkgs.qt6.env "ost-qt-${pkgs.qt6.qtbase.version}" (with pkgs.qt6; [
    qtdeclarative
    qtmultimedia
    qtwebengine
    qtwebchannel
    qtpositioning
    qtsvg
    qtwayland
    qtimageformats
    qtshadertools
  ]);
in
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
  ];

  buildInputs = with pkgs; [
    # Qt 6 and the modules the desktop app uses (one prefix, above)
    qt
    # OpenGL (libGLX, libOpenGL), which Qt's link names.
    libGL

    # Media and devices
    ffmpeg
    alsa-lib
    pipewire
    libopus
    webrtc-audio-processing_1
    dbus
    openssl

    # teams-cli's video-capture viewer (V4L2, SDL2)
    v4l-utils
    linuxHeaders
    SDL2
  ];

  shellHook = ''
    export QMAKE="${qt}/bin/qmake"
    export LIBCLANG_PATH="${pkgs.llvmPackages.libclang.lib}/lib"
    export BINDGEN_EXTRA_CLANG_ARGS="-I${pkgs.linuxHeaders}/include -I${pkgs.glibc.dev}/include"
  '';
}
