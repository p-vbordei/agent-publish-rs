//! Build the release manifest object (mirrors src/manifest.ts).

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::{json, Map, Value};
use thiserror::Error;

use crate::config::{PublishConfig, RegistrySpec};

pub const SCHEMA: &str = "agent-publish/release-manifest/v1";

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("jcs serialization: {0}")]
    Jcs(String),
}

/// A single registry's result inside a manifest. Field absence is serialized as
/// omission (matches TS behaviour where `undefined` keys are dropped).
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct RegistryResult {
    pub name: String, // "npm" | "github-release"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseManifest {
    pub schema: String,
    pub version: String,
    pub repo: String,
    pub tagged_at: String,
    pub registries: Vec<RegistryResult>,
}

/// Mirror JavaScript `Date.toISOString()` — millisecond precision, trailing `Z`.
pub fn iso_ms(dt: &DateTime<Utc>) -> String {
    dt.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

fn infer_repo(cfg: &PublishConfig) -> String {
    cfg.registries
        .iter()
        .find_map(|r| match r {
            RegistrySpec::GithubRelease(g) => Some(g.repo.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "<unknown>".into())
}

pub fn build_manifest(
    cfg: &PublishConfig,
    version: &str,
    tagged_at: DateTime<Utc>,
    results: Vec<RegistryResult>,
) -> ReleaseManifest {
    ReleaseManifest {
        schema: SCHEMA.into(),
        version: version.into(),
        repo: infer_repo(cfg),
        tagged_at: iso_ms(&tagged_at),
        registries: results,
    }
}

pub fn empty_results_for(cfg: &PublishConfig) -> Vec<RegistryResult> {
    cfg.registries
        .iter()
        .map(|r| match r {
            RegistrySpec::Npm(npm) => RegistryResult {
                name: "npm".into(),
                package: npm.package.clone(),
                provenance: Some(npm.provenance),
                ..Default::default()
            },
            RegistrySpec::GithubRelease(_) => RegistryResult {
                name: "github-release".into(),
                ..Default::default()
            },
        })
        .collect()
}

/// Pretty-print manifest JSON in TS-compatible order (matches `JSON.stringify(m, null, 2)`).
/// Uses `serde_json` with `preserve_order` so the declared field order is honored.
pub fn manifest_to_pretty_json(m: &ReleaseManifest) -> String {
    // Build an ordered map to match TS field declaration order.
    let mut top = Map::new();
    top.insert("schema".into(), Value::String(m.schema.clone()));
    top.insert("version".into(), Value::String(m.version.clone()));
    top.insert("repo".into(), Value::String(m.repo.clone()));
    top.insert("tagged_at".into(), Value::String(m.tagged_at.clone()));
    let regs: Vec<Value> = m.registries.iter().map(registry_to_value).collect();
    top.insert("registries".into(), Value::Array(regs));
    serde_json::to_string_pretty(&Value::Object(top)).expect("manifest pretty json")
}

fn registry_to_value(r: &RegistryResult) -> Value {
    let mut o = Map::new();
    o.insert("name".into(), Value::String(r.name.clone()));
    if let Some(url) = &r.url {
        o.insert("url".into(), Value::String(url.clone()));
    }
    if let Some(pkg) = &r.package {
        o.insert("package".into(), Value::String(pkg.clone()));
    }
    if let Some(v) = &r.version {
        o.insert("version".into(), Value::String(v.clone()));
    }
    if let Some(s) = &r.sha256 {
        o.insert("sha256".into(), Value::String(s.clone()));
    }
    if let Some(p) = r.provenance {
        o.insert("provenance".into(), Value::Bool(p));
    }
    Value::Object(o)
}

/// RFC 8785 JCS canonical bytes for the manifest. No need for the
/// `normalize_numbers` workaround here — every numeric field in the manifest is
/// represented as a string (semver), so the 2^53 gotcha doesn't apply.
pub fn canonical_manifest_bytes(m: &ReleaseManifest) -> Result<Vec<u8>, ManifestError> {
    let value: Value = json!({
        "schema": m.schema,
        "version": m.version,
        "repo": m.repo,
        "tagged_at": m.tagged_at,
        "registries": m.registries.iter().map(registry_to_value).collect::<Vec<_>>(),
    });
    serde_jcs::to_string(&value)
        .map(|s| s.into_bytes())
        .map_err(|e| ManifestError::Jcs(e.to_string()))
}
