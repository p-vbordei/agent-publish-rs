//! Extract a single version's notes from CHANGELOG.md (mirrors src/changelog.ts).
//!
//! The TS reference uses a regex with a positive lookahead; the Rust `regex`
//! crate doesn't support lookaround, so we do a manual line scan instead.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ChangelogError {
    #[error("version {0} not found in CHANGELOG.md")]
    Missing(String),
}

pub fn extract_section(content: &str, version: &str) -> Result<String, ChangelogError> {
    let header_prefix = format!("## [{version}]");
    let mut lines = content.lines();
    // Find the header line for the requested version.
    let mut found = false;
    for line in lines.by_ref() {
        if line.starts_with(&header_prefix) {
            found = true;
            break;
        }
    }
    if !found {
        return Err(ChangelogError::Missing(version.to_string()));
    }
    // Collect lines until the next "## [" header or EOF.
    let mut body = String::new();
    for line in lines {
        if line.starts_with("## [") {
            break;
        }
        body.push_str(line);
        body.push('\n');
    }
    Ok(body.trim().to_string())
}
