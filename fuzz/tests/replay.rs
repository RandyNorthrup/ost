// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Runs every committed input through its target on stable Rust: the
//! seed corpus (`fuzz/seeds/<target>/`) and the minimized inputs of fixed
//! findings (`fuzz/regressions/<target>/`). Inputs of findings not fixed
//! yet sit in `fuzz/regressions/open/<target>/` and are left out until
//! their fix lands (docs/fuzzing.md).
//!
//! `cargo test --manifest-path fuzz/Cargo.toml` (add `--features video` for
//! the desktop's H.264 depacketizer).

use std::path::{Path, PathBuf};

fn inputs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    files
}

#[test]
fn every_seed_and_regression_input_runs_clean() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut ran = 0;
    let mut failed = Vec::new();
    for (name, body) in ost_fuzz::targets() {
        for kind in ["seeds", "regressions"] {
            for file in inputs(&root.join(kind).join(name)) {
                let data = std::fs::read(&file).expect("read input");
                if std::panic::catch_unwind(|| body(&data)).is_err() {
                    failed.push(file.display().to_string());
                }
                ran += 1;
            }
        }
    }
    assert!(ran > 0, "no inputs found under fuzz/seeds");
    assert!(failed.is_empty(), "inputs that panic: {failed:#?}");
}

#[test]
fn every_target_has_seeds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let missing: Vec<&str> = ost_fuzz::targets()
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| inputs(&root.join("seeds").join(name)).is_empty())
        .collect();
    assert!(missing.is_empty(), "targets without seeds: {missing:?}");
}

/// Media and REMBs long enough for a REMB to hold (`builder-remb-holds-*`):
/// without them the replay never runs that branch of the send-side
/// estimator, so each has to get there.
#[test]
fn the_remb_seeds_that_hold_reach_a_remb_that_holds() {
    let seeds: Vec<PathBuf> = inputs(&Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds/remb"))
        .into_iter()
        .filter(|f| f.to_string_lossy().contains("builder-remb-holds-"))
        .collect();
    assert!(!seeds.is_empty(), "no fuzz/seeds/remb/builder-remb-holds-*");
    let not_held: Vec<&PathBuf> = seeds
        .iter()
        .filter(|f| !ost_fuzz::remb_held(&std::fs::read(f).expect("read input")))
        .collect();
    assert!(not_held.is_empty(), "no REMB holds in {not_held:#?}");
}
