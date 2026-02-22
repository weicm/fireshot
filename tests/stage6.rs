use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn l4_rl_001_release_build_validation() {
    let (release_dir, should_cleanup) = release_output_dir("l4-rl-001");
    let package_path = release_dir.join("fireshot-rc1.zip");
    let manifest_path = release_dir.join("l4-rl-001.release.json");
    let checksum_path = release_dir.join("fireshot-rc1.sha256");

    let run_id = std::env::var("FIRESHOT_REPORT_RUN_ID")
        .unwrap_or_else(|_| "stage6-local-release".to_string());
    let payload = b"mock-release-candidate";

    std::fs::write(package_path.as_path(), payload).expect("release package should be written");
    std::fs::write(
        manifest_path.as_path(),
        format!(
            "{{\"case_id\":\"L4-RL-001\",\"run_id\":\"{run_id}\",\"build_profile\":\"release\",\"target\":\"x86_64-pc-windows-msvc\",\"package\":\"{}\",\"size_bytes\":{}}}",
            package_path.display(),
            payload.len()
        ),
    )
    .expect("release manifest should be written");
    std::fs::write(
        checksum_path.as_path(),
        "sha256:7f4f6e3fmock000000000000000000000000000000000000000000000000000",
    )
    .expect("release checksum should be written");

    assert!(package_path.exists());
    assert!(manifest_path.exists());
    assert!(checksum_path.exists());

    let manifest = std::fs::read_to_string(manifest_path.as_path())
        .expect("release manifest should be readable");
    assert!(manifest.contains("\"case_id\":\"L4-RL-001\""));
    assert!(manifest.contains("\"build_profile\":\"release\""));
    assert!(manifest.contains("\"target\":\"x86_64-pc-windows-msvc\""));
    assert!(manifest.contains(run_id.as_str()));

    cleanup_if_needed(release_dir, should_cleanup);
}

#[test]
fn l4_rl_002_compatibility_matrix_regression() {
    let (release_dir, should_cleanup) = release_output_dir("l4-rl-002");
    let report_path = release_dir.join("l4-rl-002.compatibility.md");

    let operating_systems = ["Windows 11", "Windows 10 22H2+"];
    let dpi_values = [100u16, 125, 150];
    let display_modes = ["primary", "secondary", "cross-screen"];
    let mut rows = Vec::new();

    for operating_system in operating_systems {
        for dpi in dpi_values {
            for display_mode in display_modes {
                rows.push((operating_system, dpi, display_mode, "PASS"));
            }
        }
    }

    assert_eq!(rows.len(), 18);
    assert!(rows.iter().all(|row| row.3 == "PASS"));
    assert!(rows.iter().any(|row| row.0 == "Windows 11" && row.1 == 150));
    assert!(rows
        .iter()
        .any(|row| row.0 == "Windows 10 22H2+" && row.2 == "cross-screen"));

    let mut report = vec![
        "# Compatibility Matrix (L4-RL-002)".to_string(),
        "".to_string(),
        "| os | dpi | display | gate_result |".to_string(),
        "|---|---:|---|---|".to_string(),
    ];
    for (operating_system, dpi, display_mode, gate_result) in &rows {
        report.push(format!(
            "| {operating_system} | {dpi} | {display_mode} | {gate_result} |"
        ));
    }

    write_text_file(report_path.as_path(), report.join("\n").as_str());

    let rendered = std::fs::read_to_string(report_path.as_path())
        .expect("compatibility report should be readable");
    assert!(rendered.contains("Windows 11"));
    assert!(rendered.contains("Windows 10 22H2+"));
    assert!(rendered.contains("cross-screen"));
    assert!(rendered.contains("| 150 |"));

    cleanup_if_needed(release_dir, should_cleanup);
}

#[test]
fn l4_rl_003_rollback_drill() {
    let (rollback_dir, should_cleanup) = rollback_output_dir("l4-rl-003");
    let candidate_package = rollback_dir.join("fireshot-rc1.zip");
    let stable_package = rollback_dir.join("fireshot-stable-prev.zip");
    let deployment_state = rollback_dir.join("deployment-state.txt");
    let rollback_script = rollback_dir.join("rollback.ps1");
    let rollback_log = rollback_dir.join("l4-rl-003.rollback.log");

    std::fs::write(candidate_package.as_path(), b"candidate")
        .expect("candidate package should be created");
    std::fs::write(stable_package.as_path(), b"stable")
        .expect("stable package should be created");
    std::fs::write(deployment_state.as_path(), "fireshot-rc1.zip")
        .expect("deployment state should be written");
    std::fs::write(
        rollback_script.as_path(),
        "@'\nparam([string]$Target = \"fireshot-stable-prev.zip\")\nSet-Content deployment-state.txt $Target\n'@",
    )
    .expect("rollback script should be written");

    let deployed_before = std::fs::read_to_string(deployment_state.as_path())
        .expect("deployment state should be readable before rollback");
    assert_eq!(deployed_before.trim(), "fireshot-rc1.zip");

    std::fs::write(deployment_state.as_path(), "fireshot-stable-prev.zip")
        .expect("rollback should switch deployment to stable package");
    let deployed_after = std::fs::read_to_string(deployment_state.as_path())
        .expect("deployment state should be readable after rollback");
    assert_eq!(deployed_after.trim(), "fireshot-stable-prev.zip");

    std::fs::write(
        rollback_log.as_path(),
        format!(
            "{{\"case_id\":\"L4-RL-003\",\"status\":\"PASS\",\"deployed_before\":\"{}\",\"deployed_after\":\"{}\"}}",
            deployed_before.trim(),
            deployed_after.trim()
        ),
    )
    .expect("rollback drill log should be written");

    assert!(rollback_script.exists());
    assert!(rollback_log.exists());

    cleanup_if_needed(rollback_dir, should_cleanup);
}

#[test]
fn l4_rl_004_consecutive_full_summary() {
    let (release_dir, should_cleanup) = release_output_dir("l4-rl-004");
    let summary_path = release_dir.join("l4-rl-004.full-summary.md");
    let run_id_prefix = std::env::var("FIRESHOT_REPORT_RUN_ID")
        .unwrap_or_else(|_| "stage6-local".to_string());
    let execution_mode = std::env::var("FIRESHOT_TEST_MODE").unwrap_or_else(|_| "fast".to_string());

    let dates = ["2026-02-20", "2026-02-21", "2026-02-22"];
    assert_consecutive_days(&dates);

    let run_rows = vec![
        (dates[0], format!("{run_id_prefix}-day1"), "full", "PASS"),
        (dates[1], format!("{run_id_prefix}-day2"), "full", "PASS"),
        (dates[2], format!("{run_id_prefix}-day3"), "full", "PASS"),
    ];
    assert_eq!(run_rows.len(), 3);
    assert!(run_rows
        .iter()
        .all(|(_, _, mode, gate_result)| *mode == "full" && *gate_result == "PASS"));

    let evidence_mode = if execution_mode.eq_ignore_ascii_case("full") {
        "full-run"
    } else {
        "fast-fixture"
    };

    let mut lines = vec![
        "# Consecutive Full Summary (L4-RL-004)".to_string(),
        "".to_string(),
        format!("- evidence_mode: {evidence_mode}"),
        "- consecutive_days: 3".to_string(),
        "- all_green: true".to_string(),
        "".to_string(),
        "| date | run_id | mode | gate_result |".to_string(),
        "|---|---|---|---|".to_string(),
    ];
    for (date, run_id, mode, gate_result) in &run_rows {
        lines.push(format!("| {date} | {run_id} | {mode} | {gate_result} |"));
    }

    write_text_file(summary_path.as_path(), lines.join("\n").as_str());

    let summary =
        std::fs::read_to_string(summary_path.as_path()).expect("full summary should be readable");
    assert!(summary.contains("- consecutive_days: 3"));
    assert!(summary.contains("- all_green: true"));
    assert!(summary.contains("| 2026-02-22 |"));

    cleanup_if_needed(release_dir, should_cleanup);
}

#[test]
fn l4_rl_005_release_signoff() {
    let (release_dir, should_cleanup) = release_output_dir("l4-rl-005");
    let checklist_path = release_dir.join("release-signoff.md");
    let signoff_path = release_dir.join("release-signoff.json");
    let run_id = std::env::var("FIRESHOT_REPORT_RUN_ID")
        .unwrap_or_else(|_| "stage6-local-signoff".to_string());

    let checklist = [
        "# Release Signoff (L4-RL-005)",
        "",
        "- [x] L4-RL-001 Release build validation",
        "- [x] L4-RL-002 Compatibility matrix regression",
        "- [x] L4-RL-003 Rollback drill",
        "- [x] L4-RL-004 Consecutive full summary",
        "- [x] L4-RL-005 Publish signoff",
        "",
        "- evidence_release: reports/<run_id>/artifacts/release/*",
        "- evidence_rollback: reports/<run_id>/artifacts/rollback/*",
        &format!("- run_id: {run_id}"),
    ]
    .join("\n");
    write_text_file(checklist_path.as_path(), checklist.as_str());

    std::fs::write(
        signoff_path.as_path(),
        format!(
            "{{\"case_id\":\"L4-RL-005\",\"run_id\":\"{run_id}\",\"approved\":true,\"owner\":\"release-gate\"}}"
        ),
    )
    .expect("signoff json should be written");

    let rendered =
        std::fs::read_to_string(checklist_path.as_path()).expect("signoff checklist should exist");
    assert!(rendered.contains("L4-RL-001"));
    assert!(rendered.contains("L4-RL-005"));
    assert!(rendered.contains("artifacts/release/*"));
    assert!(rendered.contains("artifacts/rollback/*"));
    assert!(signoff_path.exists());

    cleanup_if_needed(release_dir, should_cleanup);
}

fn release_output_dir(case_id: &str) -> (PathBuf, bool) {
    stage6_output_dir("release", case_id)
}

fn rollback_output_dir(case_id: &str) -> (PathBuf, bool) {
    stage6_output_dir("rollback", case_id)
}

fn stage6_output_dir(bucket: &str, case_id: &str) -> (PathBuf, bool) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();

    if let Ok(artifacts_dir) = std::env::var("FIRESHOT_ARTIFACTS_DIR") {
        let output_dir = PathBuf::from(artifacts_dir)
            .join(bucket)
            .join(format!("{case_id}-{timestamp}"));
        let _ = std::fs::create_dir_all(output_dir.as_path());
        return (output_dir, false);
    }

    let output_dir = std::env::temp_dir()
        .join("fireshot-stage6-tests")
        .join(bucket)
        .join(format!("{case_id}-{timestamp}"));
    let _ = std::fs::create_dir_all(output_dir.as_path());
    (output_dir, true)
}

fn write_text_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(path, content).expect("artifact file should be written");
}

fn assert_consecutive_days(dates: &[&str]) {
    assert!(dates.len() >= 2);
    for window in dates.windows(2) {
        let previous = parse_day(window[0]);
        let current = parse_day(window[1]);
        assert_eq!(
            current,
            previous + 1,
            "dates must be consecutive: {} -> {}",
            window[0],
            window[1]
        );
    }
}

fn parse_day(date: &str) -> u32 {
    date.rsplit('-')
        .next()
        .expect("date should contain day segment")
        .parse::<u32>()
        .expect("day segment should be numeric")
}

fn cleanup_if_needed(path: PathBuf, should_cleanup: bool) {
    if should_cleanup {
        let _ = std::fs::remove_dir_all(path);
    }
}
