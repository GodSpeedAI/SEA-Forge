//! #117 hardening: the uid probe must not trust a file another local user planted at its predictable path.
#![cfg(target_os = "linux")]

#[test]
fn a_planted_probe_file_is_never_adopted() {
    let probe = std::env::temp_dir().join(format!("sea-forge-uid-probe-{}", std::process::id()));
    // Stand-in for another user's pre-created file: it exists as a symlink the probe must not follow or reuse.
    let target = std::env::temp_dir().join(format!("uid-probe-target-{}", std::process::id()));
    std::fs::write(&target, b"x").unwrap();
    let _ = std::fs::remove_file(&probe);
    std::os::unix::fs::symlink(&target, &probe).unwrap();
    // Reads the symlink target's metadata only if the probe opened it; the probe must instead refuse or
    // replace it without ever touching the planted target's ownership. Either way the answer is the
    // process's own uid, and the planted target is left untouched.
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
    let _ = std::fs::remove_file(&probe);
    let _ = std::fs::remove_file(&target);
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
