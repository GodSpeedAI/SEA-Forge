use sea_forge_core::timefmt;

#[test]
fn leap_seconds_are_ordered_for_comparison_but_rejected_for_storage() {
    let before = timefmt::parse_rfc3339("2016-12-31T23:59:59.999999998Z").unwrap();
    let leap = timefmt::parse_rfc3339("2016-12-31T23:59:60.5Z").unwrap();
    let next = timefmt::parse_rfc3339("2017-01-01T00:00:00Z").unwrap();
    assert!(before < leap && leap < next);
    assert_eq!(
        leap,
        timefmt::parse_rfc3339("2016-12-31T23:59:59.999999999Z").unwrap()
    );
    assert_eq!(
        leap,
        timefmt::parse_rfc3339("2016-12-31T23:59:60.1Z").unwrap()
    );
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

#[test]
fn duration_serializers_reject_outside_chrono_bounds() {
    #[derive(serde::Serialize)]
    struct Required {
        #[serde(with = "timefmt::serde_duration")]
        value: time::Duration,
    }
    #[derive(serde::Serialize)]
    struct Optional {
        #[serde(with = "timefmt::serde_duration_option")]
        value: Option<time::Duration>,
    }
    let limit = time::Duration::milliseconds(i64::MAX);
    for value in [limit, -limit] {
        assert!(serde_json::to_value(Required { value }).is_ok());
        assert!(serde_json::to_value(Optional { value: Some(value) }).is_ok());
    }
    for value in [
        limit + time::Duration::nanoseconds(1),
        -limit - time::Duration::nanoseconds(1),
        time::Duration::MIN,
        time::Duration::MAX,
    ] {
        assert!(serde_json::to_value(Required { value }).is_err());
        assert!(serde_json::to_value(Optional { value: Some(value) }).is_err());
    }
    assert_eq!(
        serde_json::to_value(Optional { value: None }).unwrap()["value"],
        serde_json::Value::Null
    );
}
