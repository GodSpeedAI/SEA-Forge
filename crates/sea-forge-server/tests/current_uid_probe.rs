//! #117 hardening: the uid probe must not trust a file another local user planted at its predictable path.
#![cfg(target_os = "linux")]

/// Removes the planted link even when an assertion panics.
struct Cleanup(std::path::PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn a_planted_probe_file_is_never_adopted() {
    // The write target lives in an isolated temporary directory, never at a predictable path.
    let sandbox = tempfile::tempdir().unwrap();
    let target = sandbox.path().join("target");
    std::fs::write(&target, b"x").unwrap();
    // The legacy probe path, planted as a symlink the probe must not follow or reuse.
    let probe = std::env::temp_dir().join(format!("sea-forge-uid-probe-{}", std::process::id()));
    let _ = std::fs::remove_file(&probe);
    std::os::unix::fs::symlink(&target, &probe).unwrap();
    let _cleanup = Cleanup(probe);
    let uid = sea_forge_server::identity::current_uid();
    let own = std::fs::metadata("/proc/self").map(|m| {
        use std::os::unix::fs::MetadataExt;
        m.uid()
    });
    assert_eq!(
        std::fs::read(&target).unwrap(),
        b"x",
        "the planted target must not be written through"
    );
    assert_eq!(uid, own.ok());
}

#[test]
fn concurrent_calls_all_report_the_uid() {
    let want = sea_forge_server::identity::current_uid().expect("uid");
    let handles: Vec<_> = (0..16)
        .map(|_| {
            std::thread::spawn(|| {
                (0..200).all(|_| sea_forge_server::identity::current_uid().is_some())
            })
        })
        .collect();
    for handle in handles {
        assert!(handle.join().unwrap(), "a concurrent probe reported no uid");
    }
    assert_eq!(sea_forge_server::identity::current_uid(), Some(want));
}
