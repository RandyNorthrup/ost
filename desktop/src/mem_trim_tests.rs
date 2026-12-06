use super::*;

#[test]
fn resident_memory_is_read_from_statm() {
    let mb = resident_mb();
    // A test binary with Qt and the engine linked holds a few MB at least.
    assert!(mb > 1.0 && mb < 1024.0 * 1024.0, "{mb}");
}

/// A trim runs on its own thread and lets the next one in when done; a
/// request while one runs is dropped (nothing more is started).
#[test]
fn one_trim_at_a_time() {
    RUNNING.store(true, Ordering::Release);
    trim("dropped");
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert!(
        RUNNING.load(Ordering::Acquire),
        "a request while one runs starts nothing"
    );
    RUNNING.store(false, Ordering::Release);

    trim("test");
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while RUNNING.load(Ordering::Acquire) {
        assert!(std::time::Instant::now() < end, "the trim never finished");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Memory in use counts large blocks, which glibc maps on their own, as
/// well as its arenas' chunks: a 16 MB buffer shows while it lives.
#[test]
fn heap_in_use_counts_mapped_blocks() {
    let before = heap_in_use_mb();
    let buf = std::hint::black_box(vec![1u8; 16 * 1024 * 1024]);
    let during = heap_in_use_mb();
    drop(buf);
    if cfg!(all(target_os = "linux", target_env = "gnu")) {
        assert!(during - before > 15.0, "{before} -> {during}");
    } else {
        assert_eq!(during, 0.0);
    }
}
