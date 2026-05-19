//! Detect a package's semver version from package.json (mirrors src/version.ts).

use std::fs;
use std::path::PathBuf;

use regex::Regex;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum VersionError {
    #[error("cannot read or parse {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot read or parse {path}: {source}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("{0}")]
    Other(String),
}

fn semver_re() -> Regex {
    Regex::new(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[\w.-]+)?(?:\+[\w.-]+)?$")
        .expect("semver regex")
}

pub fn detect_version(repo_dir: &str) -> Result<String, VersionError> {
    let mut pkg_path = PathBuf::from(repo_dir);
    pkg_path.push("package.json");
    let path_str = pkg_path.display().to_string();
    let text = fs::read_to_string(&pkg_path).map_err(|e| VersionError::Io {
        path: path_str.clone(),
        source: e,
    })?;
    let pkg: serde_json::Value = serde_json::from_str(&text).map_err(|e| VersionError::Json {
        path: path_str,
        source: e,
    })?;
    let v = pkg.get("version").and_then(|x| x.as_str()).ok_or_else(|| {
        VersionError::Other("package.json missing string \"version\" field".into())
    })?;
    if !semver_re().is_match(v) {
        return Err(VersionError::Other(format!(
            "package.json version \"{v}\" is not valid semver"
        )));
    }
    Ok(v.to_string())
}
