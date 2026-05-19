//! publish.yaml loader + strict validator (mirrors src/config.ts).

use std::collections::BTreeSet;
use std::fs;

use regex::Regex;
use serde_yaml::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PublishConfigError {
    #[error("invalid publish.yaml: {0}")]
    Invalid(String),
    #[error("failed to read or parse {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to read or parse {path}: {source}")]
    Yaml {
        path: String,
        #[source]
        source: serde_yaml::Error,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct NpmRegistry {
    pub package: Option<String>,
    pub provenance: bool,
    pub trusted_publisher: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GithubReleaseRegistry {
    pub repo: String,
    pub draft: bool,
    pub prerelease: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RegistrySpec {
    Npm(NpmRegistry),
    GithubRelease(GithubReleaseRegistry),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PackageSpec {
    pub name: String,
    pub language: String, // "typescript-bun" only in v0.1
}

#[derive(Debug, Clone, PartialEq)]
pub struct PublishConfig {
    pub version: i64, // 1 only in v0.1
    pub package: PackageSpec,
    pub registries: Vec<RegistrySpec>,
}

fn npm_package_re() -> Regex {
    Regex::new(r"^(@[^/]+/)?[a-z0-9][a-z0-9._-]*$").expect("npm package regex")
}

fn package_name_re() -> Regex {
    Regex::new(r"^[a-z0-9][a-z0-9-]*$").expect("package name regex")
}

fn repo_re() -> Regex {
    Regex::new(r"^[^/]+/[^/]+$").expect("repo regex")
}

fn require_mapping<'a>(
    v: &'a Value,
    ctx: &str,
) -> Result<&'a serde_yaml::Mapping, PublishConfigError> {
    v.as_mapping()
        .ok_or_else(|| PublishConfigError::Invalid(format!("{ctx}: must be a mapping")))
}

fn as_bool(v: &Value, ctx: &str) -> Result<bool, PublishConfigError> {
    v.as_bool()
        .ok_or_else(|| PublishConfigError::Invalid(format!("{ctx}: must be bool")))
}

fn map_keys(m: &serde_yaml::Mapping) -> BTreeSet<String> {
    m.iter()
        .filter_map(|(k, _)| k.as_str().map(String::from))
        .collect()
}

fn check_extra_keys(
    m: &serde_yaml::Mapping,
    allowed: &[&str],
    ctx: &str,
) -> Result<(), PublishConfigError> {
    let allowed: BTreeSet<String> = allowed.iter().map(|s| (*s).to_string()).collect();
    let actual = map_keys(m);
    let extra: Vec<_> = actual.difference(&allowed).cloned().collect();
    if !extra.is_empty() {
        return Err(PublishConfigError::Invalid(format!(
            "{ctx}: unknown keys {extra:?}"
        )));
    }
    Ok(())
}

fn parse_npm(m: &serde_yaml::Mapping, idx: usize) -> Result<NpmRegistry, PublishConfigError> {
    let ctx = format!("registries.{idx}");
    check_extra_keys(
        m,
        &["kind", "package", "provenance", "trusted_publisher"],
        &ctx,
    )?;
    let package = match m.get("package") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => {
            if !npm_package_re().is_match(s) {
                return Err(PublishConfigError::Invalid(format!(
                    "{ctx}.package: invalid npm package name"
                )));
            }
            Some(s.clone())
        }
        _ => {
            return Err(PublishConfigError::Invalid(format!(
                "{ctx}.package: must be string"
            )))
        }
    };
    let provenance = match m.get("provenance") {
        None => true,
        Some(v) => as_bool(v, &format!("{ctx}.provenance"))?,
    };
    let trusted_publisher = match m.get("trusted_publisher") {
        None => true,
        Some(v) => as_bool(v, &format!("{ctx}.trusted_publisher"))?,
    };
    Ok(NpmRegistry {
        package,
        provenance,
        trusted_publisher,
    })
}

fn parse_github_release(
    m: &serde_yaml::Mapping,
    idx: usize,
) -> Result<GithubReleaseRegistry, PublishConfigError> {
    let ctx = format!("registries.{idx}");
    check_extra_keys(m, &["kind", "repo", "draft", "prerelease"], &ctx)?;
    let repo = match m.get("repo") {
        Some(Value::String(s)) if repo_re().is_match(s) => s.clone(),
        _ => {
            return Err(PublishConfigError::Invalid(format!(
                "{ctx}.repo: must be \"owner/name\""
            )))
        }
    };
    let draft = match m.get("draft") {
        None => false,
        Some(v) => as_bool(v, &format!("{ctx}.draft"))?,
    };
    let prerelease = match m.get("prerelease") {
        None => false,
        Some(v) => as_bool(v, &format!("{ctx}.prerelease"))?,
    };
    Ok(GithubReleaseRegistry {
        repo,
        draft,
        prerelease,
    })
}

fn parse_registry(v: &Value, idx: usize) -> Result<RegistrySpec, PublishConfigError> {
    let m = require_mapping(v, &format!("registries.{idx}"))?;
    let kind = m
        .get("kind")
        .and_then(|x| x.as_str())
        .ok_or_else(|| PublishConfigError::Invalid(format!("registries.{idx}.kind: required")))?;
    match kind {
        "npm" => Ok(RegistrySpec::Npm(parse_npm(m, idx)?)),
        "github-release" => Ok(RegistrySpec::GithubRelease(parse_github_release(m, idx)?)),
        other => Err(PublishConfigError::Invalid(format!(
            "registries.{idx}.kind: unknown registry kind {other:?}"
        ))),
    }
}

fn parse_package(v: &Value) -> Result<PackageSpec, PublishConfigError> {
    let m = require_mapping(v, "package")?;
    check_extra_keys(m, &["name", "language"], "package")?;
    let name = match m.get("name") {
        Some(Value::String(s)) if package_name_re().is_match(s) => s.clone(),
        _ => {
            return Err(PublishConfigError::Invalid(
                "package.name: invalid name".into(),
            ))
        }
    };
    let language = match m.get("language") {
        Some(Value::String(s)) if s == "typescript-bun" => s.clone(),
        _ => {
            return Err(PublishConfigError::Invalid(
                "package.language: must be 'typescript-bun'".into(),
            ))
        }
    };
    Ok(PackageSpec { name, language })
}

fn parse_root(v: &Value) -> Result<PublishConfig, PublishConfigError> {
    let m = require_mapping(v, "root")?;
    check_extra_keys(m, &["version", "package", "registries"], "<root>")?;
    let version = m
        .get("version")
        .ok_or_else(|| PublishConfigError::Invalid("version: required".into()))?
        .as_i64()
        .ok_or_else(|| PublishConfigError::Invalid("version: must be 1".into()))?;
    if version != 1 {
        return Err(PublishConfigError::Invalid("version: must be 1".into()));
    }
    let package = parse_package(
        m.get("package")
            .ok_or_else(|| PublishConfigError::Invalid("package: required".into()))?,
    )?;
    let registries_v = m
        .get("registries")
        .ok_or_else(|| PublishConfigError::Invalid("registries: required".into()))?;
    let arr = registries_v.as_sequence().ok_or_else(|| {
        PublishConfigError::Invalid("registries: must contain at least one entry".into())
    })?;
    if arr.is_empty() {
        return Err(PublishConfigError::Invalid(
            "registries: must contain at least one entry".into(),
        ));
    }
    let registries = arr
        .iter()
        .enumerate()
        .map(|(i, v)| parse_registry(v, i))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PublishConfig {
        version,
        package,
        registries,
    })
}

pub fn load_publish_config(path: &str) -> Result<PublishConfig, PublishConfigError> {
    let text = fs::read_to_string(path).map_err(|e| PublishConfigError::Io {
        path: path.into(),
        source: e,
    })?;
    let raw: Value = serde_yaml::from_str(&text).map_err(|e| PublishConfigError::Yaml {
        path: path.into(),
        source: e,
    })?;
    parse_root(&raw)
}
