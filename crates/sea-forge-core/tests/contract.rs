use sea_forge_core::contract::*;
use std::{fs, path::Path};

const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn list(kind: &str, extra: &str, header: &str, rows: &[String]) -> String {
    let cols = header.split('|').count();
    let sep = vec!["---"; cols].join("|");
    format!(
        "---\ntype: {kind}\n{extra}---\n| {} |\n|{sep}|\n{}",
        header.replace('|', " | "),
        rows.iter()
            .map(|r| format!("| {r} |\n"))
            .collect::<String>()
    )
}

pub fn write_draft(dir: &Path, task_rows: usize) {
    fs::create_dir_all(dir).unwrap();
    let claims = vec![
        "C1 | pass rate holds | yes | empirical | paired_noninferiority(margin=0.05, level=0.90) | runner report".to_string(),
        "C2 | tokens fall | yes | conformance | static_ratio(max=0.90) | TE estimate".to_string(),
        "C3 | regressions pass | no | empirical | regression_majority(min=2) | runner report".to_string(),
    ];
    fs::write(
        dir.join(CRITERIA_FILE),
        list(
            TYPE_CRITERIA,
            "contract_version: 1\n",
            "claim_id|statement|mandatory|ground|rule|evidence",
            &claims,
        ),
    )
    .unwrap();
    let tasks: Vec<String> = (0..task_rows)
        .map(|i| format!("T{i} | commit {i}"))
        .collect();
    fs::write(
        dir.join(TASKS_FILE),
        list(TYPE_TASKS, "", "task_id|input", &tasks),
    )
    .unwrap();
    fs::write(
        dir.join(REGRESSION_FILE),
        list(
            TYPE_REGRESSION,
            "",
            "task_id|input",
            &["R1 | x".to_string()],
        ),
    )
    .unwrap();
    fs::write(
        dir.join(PREDICTION_FILE),
        list(
            TYPE_PREDICTION,
            "",
            "claim_id|prediction",
            &["C1 | holds".to_string()],
        ),
    )
    .unwrap();
}

#[test]
fn parses_a_list_file() {
    let f =
        parse_list_file("---\ntype: t\nk: v\n---\nprose\n| a | b |\n|---|:-:|\n| 1 | x\\|y |\n")
            .unwrap();
    assert_eq!(f.kind, "t");
    assert_eq!(f.meta["k"], "v");
    assert_eq!(f.rows[0]["b"], "x|y");
}

#[test]
fn refuses_two_tables() {
    let t = "---\ntype: t\n---\n| a |\n|---|\n| 1 |\n\ntext\n\n| b |\n|---|\n| 2 |\n";
    assert!(parse_list_file(t)
        .unwrap_err()
        .to_string()
        .contains("second table"));
}

#[test]
fn refuses_missing_type() {
    let t = "---\nk: v\n---\n| a |\n|---|\n| 1 |\n";
    assert!(parse_list_file(t).unwrap_err().to_string().contains("type"));
}

#[test]
fn refuses_ragged_row() {
    let t = "---\ntype: t\n---\n| a | b |\n|---|---|\n| 1 |\n";
    assert!(parse_list_file(t)
        .unwrap_err()
        .to_string()
        .contains("ragged"));
}

#[test]
fn refuses_no_table() {
    assert!(parse_list_file("---\ntype: t\n---\nnothing\n").is_err());
}

#[test]
fn the_six_rules_parse_and_unknown_is_refused() {
    for (text, name) in [
        (
            "paired_noninferiority(margin=0.05, level=0.90)",
            "paired_noninferiority",
        ),
        ("static_ratio(max=0.9)", "static_ratio"),
        ("regression_majority(min=2)", "regression_majority"),
        (&format!("reference_match(source={SHA})"), "reference_match"),
        ("fields_present(fields=a;b)", "fields_present"),
        ("human_judgment", "human_judgment"),
    ] {
        let r = Rule::parse(text).unwrap();
        assert_eq!(r.name(), name);
        assert_eq!(
            Rule::parse(&r.to_string()).unwrap(),
            r,
            "display round-trips"
        );
    }
    assert!(Rule::parse("magic(x=1)")
        .unwrap_err()
        .to_string()
        .contains("unknown rule"));
    assert!(Rule::parse("static_ratio(max=0.9, extra=1)").is_err());
    assert!(Rule::parse("static_ratio").is_err());
    assert!(Rule::parse("static_ratio(max=2)").is_err());
}

#[test]
fn scope_values() {
    assert_eq!(Scope::parse("owner").unwrap(), Scope::Owner);
    assert_eq!(Scope::parse("global").unwrap(), Scope::Global);
    assert_eq!(
        Scope::parse("client:acme").unwrap().to_string(),
        "client:acme"
    );
    assert!(Scope::parse("client:").is_err());
    assert!(Scope::parse("client:../x").is_err());
    assert!(Scope::parse("team").is_err());
}

#[test]
fn digest_is_stable_under_file_order_and_changes_with_one_byte() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    for (n, c) in [("x.md", "1"), ("y.md", "2"), ("z.md", "3")] {
        fs::write(a.path().join(n), c).unwrap();
    }
    for (n, c) in [("z.md", "3"), ("y.md", "2"), ("x.md", "1")] {
        fs::write(b.path().join(n), c).unwrap();
    }
    fs::write(b.path().join(MANIFEST_FILE), "ignored").unwrap();
    let (ma, mb) = (manifest(a.path()).unwrap(), manifest(b.path()).unwrap());
    assert_eq!(ma.digest(), mb.digest());
    assert_eq!(ma.digest(), digest_of_manifest_text(&ma.text()));
    assert_eq!(ma.text().lines().count(), 3);
    fs::write(b.path().join("y.md"), "3").unwrap();
    assert_ne!(ma.digest(), manifest(b.path()).unwrap().digest());
}

#[cfg(unix)]
#[test]
fn manifest_refuses_symlinks_and_subdirectories() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("a.md"), "1").unwrap();
    std::os::unix::fs::symlink("/etc/passwd", d.path().join("link")).unwrap();
    assert!(matches!(
        manifest(d.path()),
        Err(ContractError::NotRegular(_))
    ));
    fs::remove_file(d.path().join("link")).unwrap();
    fs::create_dir(d.path().join("sub")).unwrap();
    assert!(matches!(
        manifest(d.path()),
        Err(ContractError::NotRegular(_))
    ));
}

#[test]
fn loads_a_contract() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("c-1");
    write_draft(&dir, 30);
    let c = load_contract(&dir, Scope::Owner).unwrap();
    assert_eq!(c.id, "c-1");
    assert_eq!(c.criteria.len(), 3);
    assert!(c.criteria[0].mandatory && !c.criteria[2].mandatory);
    assert_eq!(c.task_rows, 30);
    assert_eq!(c.files.len(), 4);
    c.check_freezable().unwrap();
}

#[test]
fn freezable_checks() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("c-1");
    write_draft(&dir, 29);
    let c = load_contract(&dir, Scope::Owner).unwrap();
    assert!(c.check_freezable().unwrap_err().to_string().contains("29"));
    write_draft(&dir, 30);
    let c = load_contract(&dir, Scope::Client("a".into())).unwrap();
    assert!(c
        .check_freezable()
        .unwrap_err()
        .to_string()
        .contains("client_scope_unavailable"));
}

#[test]
fn refuses_no_claims_unknown_rule_and_wrong_type() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("c-1");
    write_draft(&dir, 30);
    let ok = fs::read_to_string(dir.join(CRITERIA_FILE)).unwrap();

    let header_only: String = ok.lines().take(6).map(|l| format!("{l}\n")).collect();
    fs::write(dir.join(CRITERIA_FILE), header_only).unwrap();
    assert!(load_contract(&dir, Scope::Owner)
        .unwrap_err()
        .to_string()
        .contains("no claims"));

    fs::write(
        dir.join(CRITERIA_FILE),
        ok.replace("static_ratio(max=0.90)", "vibes"),
    )
    .unwrap();
    assert!(load_contract(&dir, Scope::Owner)
        .unwrap_err()
        .to_string()
        .contains("unknown rule"));

    fs::write(dir.join(CRITERIA_FILE), ok.replace(TYPE_CRITERIA, "other")).unwrap();
    assert!(load_contract(&dir, Scope::Owner).is_err());

    fs::write(dir.join(CRITERIA_FILE), &ok).unwrap();
    fs::remove_file(dir.join(PREDICTION_FILE)).unwrap();
    assert!(load_contract(&dir, Scope::Owner).is_err());
}

#[test]
fn verify_frozen_detects_change() {
    let d = tempfile::tempdir().unwrap();
    write_draft(d.path(), 30);
    let m = manifest(d.path()).unwrap();
    fs::write(d.path().join(MANIFEST_FILE), m.text()).unwrap();
    assert_eq!(verify_frozen(d.path(), None).unwrap(), m.digest());
    fs::write(d.path().join(TASKS_FILE), "tampered").unwrap();
    assert!(matches!(
        verify_frozen(d.path(), None),
        Err(ContractError::Mismatch(_))
    ));
}

#[cfg(unix)]
#[test]
fn verify_frozen_checks_owner_and_mode() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let d = tempfile::tempdir().unwrap();
    write_draft(d.path(), 30);
    fs::write(
        d.path().join(MANIFEST_FILE),
        manifest(d.path()).unwrap().text(),
    )
    .unwrap();
    let me = fs::metadata(d.path()).unwrap().uid();
    fs::set_permissions(d.path(), fs::Permissions::from_mode(0o755)).unwrap();
    for e in fs::read_dir(d.path()).unwrap() {
        fs::set_permissions(e.unwrap().path(), fs::Permissions::from_mode(0o644)).unwrap();
    }
    verify_frozen(d.path(), Some(me)).unwrap();
    assert!(verify_frozen(d.path(), Some(me.wrapping_add(1))).is_err());
    fs::set_permissions(d.path().join(TASKS_FILE), fs::Permissions::from_mode(0o664)).unwrap();
    assert!(verify_frozen(d.path(), Some(me))
        .unwrap_err()
        .to_string()
        .contains("writable"));
}
