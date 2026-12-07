use config_replay::{canonicalize::Snapshot, diff, redact::Redactor, report};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

fn snapshot(settings: Value, rules: Value) -> Snapshot {
    serde_json::from_value(json!({
        "version": 1, "adapter": "test", "settings": settings, "rules": rules
    }))
    .unwrap()
}

#[test]
fn canonicalizes_object_order_and_compares_equal_priority_rule_order() {
    let one = json!({"id": "a", "priority": 7, "effect": {"x": 1, "y": 2}});
    let two = json!({"id": "b", "priority": 7, "effect": {"keep": true}});
    let result = diff::compare(
        snapshot(json!({}), json!([one, two])),
        snapshot(json!({}), json!([two, one])),
        &Redactor::default(),
    )
    .unwrap();
    assert_eq!(result.summary.rule_diverged, 2);
    assert!(
        result
            .entries
            .iter()
            .filter(|item| item.status == diff::Status::RuleDiverged)
            .all(|item| item.path.ends_with("/order"))
    );
}

#[test]
fn independent_column_rules_ignore_order_and_accept_qualified_identifiers() {
    let id = ["s".repeat(63), "t".repeat(63), "c".repeat(63)].join(".");
    let first = json!({"id": id, "priority": 0, "effect": {"action": "keep"}});
    let second =
        json!({"id": "public.people.email", "priority": 0, "effect": {"action": "redact"}});
    let unordered = |rules| {
        serde_json::from_value::<Snapshot>(json!({
            "version": 1, "adapter": "cloakdb", "rule_order": "independent",
            "settings": {}, "rules": rules
        }))
        .unwrap()
    };
    let result = diff::compare(
        unordered(json!([first, second])),
        unordered(json!([second, first])),
        &Redactor::default(),
    )
    .unwrap();
    assert_eq!(result.summary.rule_diverged, 0);
    assert!(
        result
            .entries
            .iter()
            .all(|entry| !entry.path.ends_with("/order"))
    );
}

#[test]
fn redaction_covers_nested_custom_paths_and_secret_field_names() {
    let before = snapshot(
        json!({"auth": {"origin": "explicit", "value": {
            "apiKey": "old-fake-token", "credentials": {"name": "old-fake-user"},
            "endpoint": "old-fake-endpoint", "label": "<script>example</script>"
        }}}),
        json!([]),
    );
    let after = snapshot(
        json!({"auth": {"origin": "explicit", "value": {
            "apiKey": "new-fake-token", "credentials": {"name": "new-fake-user"},
            "endpoint": "new-fake-endpoint", "label": "<script>example</script>"
        }}}),
        json!([]),
    );
    let redact = Redactor::new(&["/settings/auth/endpoint".into()]).unwrap();
    let result = diff::compare(before, after, &redact).unwrap();
    assert_eq!(result.summary.redacted_changed, 3);
    let json = report::json(&result).unwrap();
    let html = report::html(&result).unwrap();
    assert!(!json.contains("-fake-") && !html.contains("-fake-"));
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(!json.contains("credentials/name"));
}

#[test]
fn refuses_unmatched_redaction_and_masks_scalar_ancestors_on_shape_changes() {
    let old = || {
        snapshot(
            json!({"service": {"origin": "explicit", "value": "old-fake-value"}}),
            json!([]),
        )
    };
    let new = || {
        snapshot(
            json!({"service": {"origin": "explicit", "value": {"endpoint": "new-fake-value"}}}),
            json!([]),
        )
    };
    assert!(
        diff::compare(
            old(),
            new(),
            &Redactor::new(&["/settings/service/typo".into()]).unwrap()
        )
        .is_err()
    );
    let report = diff::compare(
        old(),
        new(),
        &Redactor::new(&["/settings/service/endpoint".into()]).unwrap(),
    )
    .unwrap();
    assert_eq!(report.summary.redacted_changed, 1);
    assert!(!crate::report::json(&report).unwrap().contains("-fake-"));

    let embedded = snapshot(
        json!({"service": {"origin": "explicit", "value": {"token": "new-fake-value"}}}),
        json!([]),
    );
    let automatic = diff::compare(old(), embedded, &Redactor::default()).unwrap();
    assert_eq!(automatic.summary.redacted_changed, 1);
    assert!(!crate::report::json(&automatic).unwrap().contains("-fake-"));
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "config-replay-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_config-replay"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn demo_exports_same_policy_then_detects_default_shift_with_ci_gates() {
    let scratch = Scratch::new();
    let dir = &scratch.0;
    fs::write(
        dir.join("policy.json"),
        include_bytes!("../fixtures/cloakdb-policy.json"),
    )
    .unwrap();
    for (profile, expected) in [
        ("legacy", include_str!("../fixtures/baseline.json")),
        ("current", include_str!("../fixtures/target.json")),
    ] {
        let export = cli(
            dir,
            &[
                "export",
                "--adapter",
                "cloakdb-demo",
                "--profile",
                profile,
                "--input",
                "policy.json",
            ],
        );
        assert!(
            export.status.success(),
            "{}",
            String::from_utf8_lossy(&export.stderr)
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&export.stdout).unwrap(),
            serde_json::from_str::<Value>(expected).unwrap()
        );
        fs::write(dir.join(format!("{profile}.json")), export.stdout).unwrap();
    }
    let mut last = None;
    for (gate, code) in [("default-shift", 1), ("any", 1), ("none", 0)] {
        let result = cli(
            dir,
            &[
                "--baseline",
                "legacy.json",
                "--target",
                "current.json",
                "--fail-on",
                gate,
            ],
        );
        assert_eq!(
            result.status.code(),
            Some(code),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let bytes = fs::read(dir.join("report.json")).unwrap();
        if let Some(before) = last {
            assert_eq!(bytes, before);
        }
        last = Some(bytes);
    }
    let report: Value =
        serde_json::from_slice(&fs::read(dir.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["summary"]["default_shifted"], 1);
    assert_eq!(report["summary"]["rule_diverged"], 0);
    assert!(
        fs::read_to_string(dir.join("report.html"))
            .unwrap()
            .contains("default_shifted")
    );
}

#[test]
fn rejects_duplicate_keys_and_output_overwriting_input_without_echoing_input() {
    let scratch = Scratch::new();
    let dir = &scratch.0;
    fs::write(
        dir.join("target.json"),
        include_bytes!("../fixtures/target.json"),
    )
    .unwrap();
    fs::write(
        dir.join("baseline.json"),
        br#"{"apiKey":"fake-secret-value","apiKey":"other-fake-value"}"#,
    )
    .unwrap();
    let result = cli(
        dir,
        &["--baseline", "baseline.json", "--target", "target.json"],
    );
    assert_eq!(result.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&result.stderr).contains("fake-"));
    assert!(!dir.join("report.json").exists());
    let result = cli(
        dir,
        &[
            "--baseline",
            "baseline.json",
            "--target",
            "target.json",
            "--out-json",
            "target.json",
        ],
    );
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(
        fs::read(dir.join("target.json")).unwrap(),
        include_bytes!("../fixtures/target.json")
    );
}

fn import(dir: &Path, from: &str, fixture: &str, out: &str, extra: &[&str]) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/real")
        .join(fixture);
    let mut args = vec![
        "import",
        "--from",
        from,
        "--input",
        source.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    let result = cli(dir, &args);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    fs::write(dir.join(out), result.stdout).unwrap();
}

#[test]
fn postgresql_17_to_18_reports_real_default_shifts_and_pins_them() {
    let scratch = Scratch::new();
    let dir = &scratch.0;
    import(dir, "postgresql", "postgresql-17.csv", "a.json", &[]);
    import(dir, "postgresql", "postgresql-18.csv", "b.json", &[]);
    let args = [
        "--baseline",
        "a.json",
        "--target",
        "b.json",
        "--fail-on",
        "upgrade",
        "--out-md",
        "notes.md",
        "--pin-out",
        "keep.conf",
        "--pin-format",
        "postgresql",
    ];
    let result = cli(dir, &args);
    assert_eq!(
        result.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: Value =
        serde_json::from_slice(&fs::read(dir.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["version"], 2);
    assert_eq!(report["summary"]["default_shifted"], 4);
    assert_eq!(report["summary"]["redacted_changed"], 0);
    assert_eq!(report["summary"]["removed"], 1);
    let pins = fs::read_to_string(dir.join("keep.conf")).unwrap();
    assert!(pins.contains("effective_io_concurrency = 1\n"), "{pins}");
    assert!(pins.contains("maintenance_io_concurrency = 10\n"));
    assert!(pins.contains("# data_checksums: chosen when the cluster is created"));
    let notes = fs::read_to_string(dir.join("notes.md")).unwrap();
    assert!(
        notes.contains("| `/settings/ssl_ecdh_curve` | `prime256v1` | — |"),
        "{notes}"
    );
    // Shared memory sizes and version numbers are not configuration.
    assert!(!notes.contains("server_version") && !notes.contains("shared_memory_size"));
}

#[test]
fn postgresql_13_to_17_shows_policy_settings_the_name_heuristic_would_hide() {
    let scratch = Scratch::new();
    let dir = &scratch.0;
    import(dir, "postgresql", "postgresql-13.csv", "a.json", &[]);
    import(dir, "postgresql", "postgresql-17.csv", "b.json", &[]);
    let result = cli(
        dir,
        &[
            "--baseline",
            "a.json",
            "--target",
            "b.json",
            "--fail-on",
            "none",
        ],
    );
    assert_eq!(result.status.code(), Some(0));
    let report: Value =
        serde_json::from_slice(&fs::read(dir.join("report.json")).unwrap()).unwrap();
    let entry = report["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["path"] == "/settings/password_encryption")
        .unwrap();
    assert_eq!(entry["status"], "default_shifted");
    assert_eq!(entry["before"]["value"], "md5");
    assert_eq!(entry["after"]["value"], "scram-sha-256");
    assert_eq!(entry["before_origin"], "default");
}

#[test]
fn mysql_8_0_to_8_4_flags_innodb_defaults_and_names_the_new_optimizer_flag() {
    let scratch = Scratch::new();
    let dir = &scratch.0;
    let ignore = ["--ignore", "performance_schema_*"];
    import(dir, "mysql", "mysql-8.0.tsv", "a.json", &ignore);
    import(dir, "mysql", "mysql-8.4.tsv", "b.json", &ignore);
    let result = cli(
        dir,
        &[
            "--baseline",
            "a.json",
            "--target",
            "b.json",
            "--fail-on",
            "default-shift",
            "--out-md",
            "notes.md",
            "--pin-out",
            "my.cnf",
            "--pin-format",
            "mysql",
        ],
    );
    assert_eq!(result.status.code(), Some(1));
    let report: Value =
        serde_json::from_slice(&fs::read(dir.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["summary"]["default_shifted"], 14);
    let notes = fs::read_to_string(dir.join("notes.md")).unwrap();
    assert!(notes.contains("| `/settings/innodb_flush_method` | `fsync` | `O_DIRECT` |"));
    assert!(notes.contains("| `/settings/optimizer_switch/hash_set_operations` | — | `on` |"));
    // Host names and release numbers are neutralised before comparison.
    assert!(!notes.contains("`/settings/relay_log`") && !notes.contains("lc_messages_dir"));
    // key_buffer_size is a size, not a key: the MySQL importer turns the
    // name heuristic off.
    assert!(notes.contains("0 redacted changes") && !notes.contains("*redacted*"));
    let pins = fs::read_to_string(dir.join("my.cnf")).unwrap();
    assert!(pins.contains("[mysqld]\n") && pins.contains("innodb_change_buffering = all\n"));
    assert!(pins.contains("optimizer_switch = batched_key_access=off,"));
}

#[test]
fn key_value_import_uses_a_defaults_dump_and_rejects_misuse() {
    let scratch = Scratch::new();
    let dir = &scratch.0;
    fs::write(
        dir.join("defaults-old.txt"),
        "port 22\nx11forwarding no\nciphers a,b\n",
    )
    .unwrap();
    fs::write(
        dir.join("old.txt"),
        "port 2222\nx11forwarding no\nciphers a,b\n",
    )
    .unwrap();
    fs::write(
        dir.join("defaults-new.txt"),
        "port 22\nx11forwarding no\nciphers b,c\n",
    )
    .unwrap();
    fs::write(
        dir.join("new.txt"),
        "port 2222\nx11forwarding no\nciphers b,c\n",
    )
    .unwrap();
    for (input, defaults, out) in [
        ("old.txt", "defaults-old.txt", "a.json"),
        ("new.txt", "defaults-new.txt", "b.json"),
    ] {
        let result = cli(
            dir,
            &[
                "import",
                "--from",
                "key-value",
                "--input",
                input,
                "--defaults",
                defaults,
            ],
        );
        assert!(result.status.success());
        fs::write(dir.join(out), result.stdout).unwrap();
    }
    let result = cli(
        dir,
        &[
            "--baseline",
            "a.json",
            "--target",
            "b.json",
            "--fail-on",
            "default-shift",
            "--pin-out",
            "keep.conf",
            "--pin-format",
            "key-value",
        ],
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(
        fs::read_to_string(dir.join("keep.conf"))
            .unwrap()
            .contains("ciphers a,b\n")
    );
    let misuse = cli(
        dir,
        &[
            "import",
            "--from",
            "postgresql",
            "--input",
            "old.txt",
            "--defaults",
            "old.txt",
        ],
    );
    assert_eq!(misuse.status.code(), Some(2));
    let same = cli(
        dir,
        &[
            "--baseline",
            "a.json",
            "--target",
            "b.json",
            "--out-md",
            "report.json",
        ],
    );
    assert_eq!(same.status.code(), Some(2));
}

#[test]
fn mariadb_10_11_to_11_4_reports_the_new_default_collation() {
    let scratch = Scratch::new();
    let dir = &scratch.0;
    let ignore = ["--ignore", "performance_schema_*"];
    import(dir, "mariadb", "mariadb-10.11.tsv", "a.json", &ignore);
    import(dir, "mariadb", "mariadb-11.4.tsv", "b.json", &ignore);
    let args = [
        "--baseline",
        "a.json",
        "--target",
        "b.json",
        "--fail-on",
        "upgrade",
        "--pin-out",
        "keep.cnf",
        "--pin-format",
        "mariadb",
    ];
    let result = cli(dir, &args);
    assert_eq!(
        result.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let snapshot: Value = serde_json::from_slice(&fs::read(dir.join("b.json")).unwrap()).unwrap();
    let settings = &snapshot["settings"];
    // Volatile build and replication state is dropped; names are lower case.
    for gone in [
        "version",
        "hostname",
        "server_uid",
        "gtid_binlog_state",
        "VERSION",
    ] {
        assert!(settings.get(gone).is_none(), "{gone}");
    }
    assert_eq!(settings["max_connections"]["origin"], "explicit");
    // Sized by the server, not chosen by the operator.
    assert_eq!(settings["thread_cache_size"]["origin"], "default");
    assert_eq!(
        settings["character_set_collations"]["value"]["utf8mb4"],
        "utf8mb4_uca1400_ai_ci"
    );
    let report: Value =
        serde_json::from_slice(&fs::read(dir.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["summary"]["default_shifted"], 12);
    let pins = fs::read_to_string(dir.join("keep.cnf")).unwrap();
    assert!(
        pins.starts_with("# my.cnf: keep the previous defaults (review each line)\n[mariadb]\n"),
        "{pins}"
    );
    assert!(
        pins.contains("collation_server = utf8mb4_general_ci\n"),
        "{pins}"
    );
    assert!(pins.contains("# have_ssl: read-only"), "{pins}");
    assert!(
        pins.contains("# character_sets_dir: a path of this installation, not pinned\n"),
        "{pins}"
    );
}
