#!/bin/bash
# va654.sh: #654's test binary (teams-cli lib, video feature) and camera_bench (release), kept in ~/va654 on the
# box that built them (fetched to the laptop's ~/.cache/ost-agents/callbar/va654 after) for the GPU runs.
set -u
mkdir -p ~/va654
cargo build --release -j 4 --locked --features video --example camera_bench 2>&1 | tail -1
cp target/release/examples/camera_bench ~/va654/camera_bench-654
T=$(cargo test --release -j 4 --locked --features video --lib --no-run 2>&1 | grep -o 'target/release/deps/teams_cli-[0-9a-f]*' | tail -1)
echo "test binary: $T"; cp "$T" ~/va654/teams_cli_tests-654
ls -la ~/va654
