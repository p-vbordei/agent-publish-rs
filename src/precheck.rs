//! Verify clean tree + HEAD matches tag (mirrors src/precheck.ts).

use std::process::Command;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PrecheckError {
    #[error("{0}")]
    Other(String),
}

fn git(args: &[&str], cwd: &str) -> (String, i32) {
    let out = Command::new("git").args(args).current_dir(cwd).output();
    match out {
        Ok(o) => (
            String::from_utf8_lossy(&o.stdout).trim().to_string(),
            o.status.code().unwrap_or(-1),
        ),
        Err(_) => (String::new(), -1),
    }
}

pub fn precheck(cwd: &str, version: &str, from_tag: Option<&str>) -> Result<(), PrecheckError> {
    let (_status_out, status_code) = git(&["status", "--porcelain"], cwd);
    if status_code != 0 {
        return Err(PrecheckError::Other(format!(
            "not a git repository at {cwd}"
        )));
    }
    let (status_out, _) = git(&["status", "--porcelain"], cwd);
    if !status_out.is_empty() {
        return Err(PrecheckError::Other(
            "working tree is dirty; commit or stash before publishing".into(),
        ));
    }
    let expected_tag = match from_tag {
        Some(t) => t.to_string(),
        None => format!("v{version}"),
    };
    let (tag_sha, tag_code) = git(&["rev-list", "-n", "1", &expected_tag], cwd);
    if tag_code != 0 {
        return Err(PrecheckError::Other(format!(
            "tag {expected_tag} not found"
        )));
    }
    let (head_sha, _) = git(&["rev-parse", "HEAD"], cwd);
    if tag_sha != head_sha {
        let h: &str = head_sha.get(..7).unwrap_or(&head_sha);
        let t: &str = tag_sha.get(..7).unwrap_or(&tag_sha);
        return Err(PrecheckError::Other(format!(
            "HEAD ({h}) does not match tag {expected_tag} ({t})"
        )));
    }
    Ok(())
}
