//! Mirrors tests/precheck.test.ts.

use agent_publish::{precheck, PrecheckError};
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(args: &[&str], cwd: &Path) {
    let r = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap();
    assert!(
        r.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&r.stderr)
    );
}

struct Setup {
    dir: tempfile::TempDir,
}

fn setup(tag_name: Option<&str>, dirty: bool, tag_at_first: bool) -> Setup {
    let d = tempfile::Builder::new()
        .prefix("ap-pre-")
        .tempdir()
        .unwrap();
    let p = d.path();
    git(&["init", "-b", "main"], p);
    git(&["config", "user.email", "test@example.com"], p);
    git(&["config", "user.name", "Test"], p);
    fs::write(p.join("README.md"), "# x\n").unwrap();
    git(&["add", "."], p);
    git(&["commit", "-m", "initial"], p);
    if tag_at_first {
        if let Some(t) = tag_name {
            git(&["tag", "-a", t, "-m", t], p);
            fs::write(p.join("README.md"), "# x v2\n").unwrap();
            git(&["add", "."], p);
            git(&["commit", "-m", "second"], p);
        }
    } else if let Some(t) = tag_name {
        git(&["tag", "-a", t, "-m", t], p);
    }
    if dirty {
        fs::write(p.join("README.md"), "# dirty\n").unwrap();
    }
    Setup { dir: d }
}

#[test]
fn passes_clean_and_matching_tag() {
    let s = setup(Some("v0.1.0"), false, false);
    precheck(s.dir.path().to_str().unwrap(), "0.1.0", None).unwrap();
}

#[test]
fn rejects_dirty_tree() {
    let s = setup(Some("v0.1.0"), true, false);
    let err = precheck(s.dir.path().to_str().unwrap(), "0.1.0", None).unwrap_err();
    let PrecheckError::Other(msg) = err;
    assert!(msg.contains("dirty"));
}

#[test]
fn rejects_missing_tag() {
    let s = setup(None, false, false);
    let err = precheck(s.dir.path().to_str().unwrap(), "0.1.0", None).unwrap_err();
    let PrecheckError::Other(msg) = err;
    assert!(msg.contains("v0.1.0"));
}

#[test]
fn rejects_head_does_not_match_tag() {
    let s = setup(Some("v0.1.0"), false, true);
    let err = precheck(s.dir.path().to_str().unwrap(), "0.1.0", None).unwrap_err();
    let PrecheckError::Other(msg) = err;
    assert!(msg.contains("does not match"));
}

#[test]
fn honors_from_tag_override() {
    let s = setup(Some("release-0.1.0"), false, false);
    precheck(
        s.dir.path().to_str().unwrap(),
        "0.1.0",
        Some("release-0.1.0"),
    )
    .unwrap();
}
