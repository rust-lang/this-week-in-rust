use std::{
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_twir-events"))
        .args(args)
        .output()
        .expect("failed to run twir-events")
}

fn output_text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn temporary_copy(name: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("twir-events-{}-{unique}.md", std::process::id()));
    std::fs::copy(fixture(name), &path).expect("failed to create temporary draft");
    path
}

#[test]
fn lint_is_read_only_for_valid_and_invalid_drafts() {
    for (name, succeeds) in [("valid.md", true), ("invalid.md", false)] {
        let draft = temporary_copy(name);
        let original = std::fs::read_to_string(&draft).unwrap();
        let output = run(&["lint", "--draft", draft.to_str().unwrap()]);
        let unchanged = std::fs::read_to_string(&draft).unwrap();
        std::fs::remove_file(&draft).unwrap();
        let stderr = output_text(&output.stderr);

        assert_eq!(output.status.success(), succeeds, "stderr: {stderr}");
        assert_eq!(unchanged, original);
        assert!(output.stdout.is_empty());
        if succeeds {
            assert!(stderr.contains("lgtm!"));
        } else {
            assert!(
                stderr
                    .contains("event date '2024-10-01' does not fall within newsletter date range")
            );
            assert!(stderr.contains("line #8"), "stderr: {stderr}");
        }
    }
}

#[test]
fn update_cleans_up_without_sources_and_is_idempotent() {
    for name in ["fixable.md", "fixable-ordering.md"] {
        let draft = temporary_copy(name);
        let first = run(&["update", "--draft", draft.to_str().unwrap()]);
        let fixed = std::fs::read_to_string(&draft).unwrap();
        let second = run(&["update", "--draft", draft.to_str().unwrap()]);
        let fixed_again = std::fs::read_to_string(&draft).unwrap();
        let lint = run(&["lint", "--draft", draft.to_str().unwrap()]);
        std::fs::remove_file(&draft).unwrap();

        for output in [&first, &second, &lint] {
            assert!(
                output.status.success(),
                "stderr: {}",
                output_text(&output.stderr)
            );
            assert!(output.stdout.is_empty());
        }
        assert!(!fixed.contains("Old Event"));
        assert_eq!(fixed_again, fixed);
        if name == "fixable.md" {
            assert!(!fixed.contains("### Europe"));
            assert!(fixed.contains("Test Event"));
        } else {
            assert!(fixed.find("Earlier Group").unwrap() < fixed.find("Later Group").unwrap());
            assert!(fixed.contains(
                "    * [**Earlier Event**](https://example.com/events/earlier/) + [**Workshop**](https://example.com/events/workshop/)"
            ));
        }
    }
}

#[test]
fn failed_update_reports_original_line_numbers_without_writing() {
    let draft = temporary_copy("partially-fixable.md");
    let original = std::fs::read_to_string(&draft).unwrap();
    let output = run(&["update", "--draft", draft.to_str().unwrap()]);
    let unchanged = std::fs::read_to_string(&draft).unwrap();
    std::fs::remove_file(&draft).unwrap();
    let stderr = output_text(&output.stderr);

    assert!(!output.status.success());
    assert_eq!(unchanged, original);
    assert!(stderr.contains("duplicate event 'Duplicate Event'"));
    assert!(stderr.contains("no changes written"), "stderr: {stderr}");
    assert!(stderr.contains("Diagnostics refer to the original file"));
    assert!(stderr.contains("line #13"), "stderr: {stderr}");
    assert!(
        original
            .lines()
            .nth(12)
            .unwrap()
            .contains("Duplicate Event")
    );
}

#[test]
fn update_plans_complete_regions_after_the_default_error_limit() {
    let draft = temporary_copy("valid.md");
    let mut original = String::from(
        "## Upcoming Events\n\nRusty Events between 2024-10-23 - 2024-11-20 🦀\n\n### Europe\n",
    );
    for index in 0..20 {
        original.push_str(&format!(
            "* 2024-10-01 | Berlin, DE | [Old Group](https://example.com/old/)\n    * [**Old Event {index}**](https://example.com/events/old/{index})\n"
        ));
    }
    original.push_str(concat!(
        "* 2024-10-27 | Paris, FR | [Later Group](https://example.com/later/)\n",
        "    * [**Later Event**](https://example.com/events/later/)\n",
        "* 2024-10-25 | Berlin, DE | [Earlier Group](https://example.com/earlier/)\n",
        "    * [**Earlier Event**](https://example.com/events/earlier/)\n\n",
        "If you are running a Rust event please add it to the [calendar] to get\n",
        "it mentioned here. Please remember to add a link to the event too.\n",
    ));
    std::fs::write(&draft, &original).unwrap();

    let first = run(&["update", "--draft", draft.to_str().unwrap()]);
    let fixed = std::fs::read_to_string(&draft).unwrap();
    let lint = run(&["lint", "--draft", draft.to_str().unwrap()]);
    let second = run(&["update", "--draft", draft.to_str().unwrap()]);
    let fixed_again = std::fs::read_to_string(&draft).unwrap();
    std::fs::remove_file(&draft).unwrap();

    for output in [&first, &lint, &second] {
        assert!(
            output.status.success(),
            "stderr: {}",
            output_text(&output.stderr)
        );
    }
    assert!(!fixed.contains("Old Event"));
    assert!(fixed.find("Earlier Group").unwrap() < fixed.find("Later Group").unwrap());
    assert_eq!(fixed_again, fixed);
}

#[test]
fn collection_failure_does_not_write_safe_fixes() {
    for sources in ["empty-event-sources.json", "malformed-events.json"] {
        let draft = temporary_copy("fixable.md");
        let original = std::fs::read_to_string(&draft).unwrap();
        let output = run(&[
            "update",
            "--draft",
            draft.to_str().unwrap(),
            "--event-sources",
            fixture(sources).to_str().unwrap(),
        ]);
        let unchanged = std::fs::read_to_string(&draft).unwrap();
        std::fs::remove_file(&draft).unwrap();

        assert!(!output.status.success());
        assert_eq!(unchanged, original);
        let stderr = output_text(&output.stderr);
        assert!(
            stderr.contains(if sources == "empty-event-sources.json" {
                "no event sources configured"
            } else {
                "failed to parse"
            }),
            "stderr: {stderr}"
        );
    }
}

#[test]
fn missing_events_header_reports_an_error() {
    let output = run(&[
        "lint",
        "--draft",
        fixture("missing-header.md").to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(output_text(&output.stderr).contains("header '## Upcoming Events' not found"));
}

#[test]
fn cli_requires_a_mode_and_rejects_removed_or_misplaced_flags() {
    let draft = fixture("valid.md");
    assert!(!run(&["--draft", draft.to_str().unwrap()]).status.success());
    for flag in ["--fix", "--in-place", "--new-events-file"] {
        let output = run(&["update", "--draft", draft.to_str().unwrap(), flag]);
        assert!(!output.status.success());
        assert!(output_text(&output.stderr).contains("unexpected argument"));
    }
    let output = run(&[
        "lint",
        "--draft",
        draft.to_str().unwrap(),
        "--event-sources",
        "sources.json",
    ]);
    assert!(!output.status.success());
    assert!(output_text(&output.stderr).contains("unexpected argument"));
}
