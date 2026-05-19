//! Mirrors tests/version.test.ts.

use agent_publish::{detect_version, VersionError};
use std::fs;

fn write_pkg(contents: &str) -> tempfile::TempDir {
    let d = tempfile::Builder::new()
        .prefix("ap-ver-")
        .tempdir()
        .unwrap();
    fs::write(d.path().join("package.json"), contents).unwrap();
    d
}

#[test]
fn reads_valid_semver() {
    let d = write_pkg(r#"{"name":"x","version":"1.2.3"}"#);
    assert_eq!(detect_version(d.path().to_str().unwrap()).unwrap(), "1.2.3");
}

#[test]
fn reads_prerelease() {
    let d = write_pkg(r#"{"name":"x","version":"1.2.3-rc.1"}"#);
    assert_eq!(
        detect_version(d.path().to_str().unwrap()).unwrap(),
        "1.2.3-rc.1"
    );
}

#[test]
fn rejects_missing_version() {
    let d = write_pkg(r#"{"name":"x"}"#);
    let err = detect_version(d.path().to_str().unwrap()).unwrap_err();
    assert!(matches!(err, VersionError::Other(_)));
}

#[test]
fn rejects_non_semver() {
    let d = write_pkg(r#"{"name":"x","version":"banana"}"#);
    let err = detect_version(d.path().to_str().unwrap()).unwrap_err();
    assert!(format!("{err}").contains("semver"));
}

#[test]
fn rejects_malformed_json() {
    let d = write_pkg("{not json");
    let err = detect_version(d.path().to_str().unwrap()).unwrap_err();
    assert!(matches!(err, VersionError::Json { .. }));
}

#[test]
fn rejects_missing_package_json() {
    let d = tempfile::Builder::new()
        .prefix("ap-ver-")
        .tempdir()
        .unwrap();
    let err = detect_version(d.path().to_str().unwrap()).unwrap_err();
    assert!(matches!(err, VersionError::Io { .. }));
}
