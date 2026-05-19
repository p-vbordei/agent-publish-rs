//! Mirrors tests/changelog.test.ts.

use agent_publish::{extract_section, ChangelogError};

const MD: &str = "# Changelog\n\n## [Unreleased]\n\n## [0.2.0] - 2026-04-25\n\n### Added\n- thing one\n- thing two\n\n### Fixed\n- bug\n\n## [0.1.0] - 2026-04-20\n\n### Added\n- initial\n";

#[test]
fn extracts_requested_version() {
    let out = extract_section(MD, "0.2.0").unwrap();
    assert!(out.contains("### Added"));
    assert!(out.contains("thing one"));
    assert!(out.contains("### Fixed"));
    assert!(!out.contains("## [0.1.0]"));
    assert!(!out.contains("initial"));
}

#[test]
fn extracts_last_section() {
    let out = extract_section(MD, "0.1.0").unwrap();
    assert!(out.contains("initial"));
    assert!(!out.contains("thing one"));
}

#[test]
fn throws_when_missing() {
    let err = extract_section(MD, "0.9.9").unwrap_err();
    assert!(matches!(err, ChangelogError::Missing(_)));
}

#[test]
fn no_date_suffix() {
    let md = "## [1.0.0]\n\n### Added\n- thing\n";
    assert!(extract_section(md, "1.0.0").unwrap().contains("thing"));
}

#[test]
fn returns_trimmed() {
    let out = extract_section(MD, "0.2.0").unwrap();
    assert!(!out.starts_with(' ') && !out.starts_with('\n'));
    assert!(!out.ends_with(' ') && !out.ends_with('\n'));
}
