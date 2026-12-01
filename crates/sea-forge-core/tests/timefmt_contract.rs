use sea_forge_core::timefmt;

#[test]
fn leap_seconds_are_ordered_for_comparison_but_rejected_for_storage() {
    let before = timefmt::parse_rfc3339("2016-12-31T23:59:59.999999998Z").unwrap();
    let leap = timefmt::parse_rfc3339("2016-12-31T23:59:60.5Z").unwrap();
    let next = timefmt::parse_rfc3339("2017-01-01T00:00:00Z").unwrap();
    assert!(before < leap && leap < next);
    assert_eq!(
        timefmt::to_rfc3339(leap),
        "2016-12-31T23:59:59.999999999+00:00"
    );
    assert!(timefmt::parse_rfc3339_exact("2016-12-31T23:59:60.5Z").is_err());
}

#[test]
fn preserves_chrono_fraction_width_and_accepts_offsets() {
    for (input, expected) in [
        ("2024-01-02T03:04:05Z", "2024-01-02T03:04:05+00:00"),
        ("2024-01-02T03:04:05.001Z", "2024-01-02T03:04:05.001+00:00"),
        (
            "2024-01-02T03:04:05.000001Z",
            "2024-01-02T03:04:05.000001+00:00",
        ),
        (
            "2024-01-02T03:04:05.000000001Z",
            "2024-01-02T03:04:05.000000001+00:00",
        ),
        ("2024-01-02T08:34:05+05:30", "2024-01-02T03:04:05+00:00"),
    ] {
        assert_eq!(
            timefmt::to_rfc3339(timefmt::parse_rfc3339_exact(input).unwrap()),
            expected
        );
    }
}
