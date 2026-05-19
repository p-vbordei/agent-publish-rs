//! npm publish adapter (mirrors src/registries/npm.ts).
//!
//! CLI invocation is delegated to a `SpawnFn` boxed closure so tests can stub
//! out `npm` without ever running it.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use thiserror::Error;

use crate::manifest::RegistryResult;

#[derive(Debug, Error)]
#[error("[{registry}] {message}")]
pub struct RegistryError {
    pub registry: String,
    pub message: String,
}

impl RegistryError {
    pub fn new(registry: impl Into<String>, message: impl Into<String>) -> Self {
        RegistryError {
            registry: registry.into(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SpawnResult {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

pub type Env = HashMap<String, String>;
pub type SpawnFn = Box<dyn Fn(&str, &[String], &Env) -> SpawnResult>;

pub struct NpmPublishOpts<'a> {
    pub cwd: &'a str,
    pub package_name: &'a str,
    pub version: &'a str,
    pub provenance: bool,
    pub trusted_publisher: bool,
    pub dry_run: bool,
    pub spawn: &'a SpawnFn,
    pub env: &'a Env,
}

pub fn npm_publish(opts: NpmPublishOpts) -> Result<RegistryResult, RegistryError> {
    let mut args: Vec<String> = vec!["publish".into()];
    if opts.provenance {
        args.push("--provenance".into());
    }
    if opts.dry_run {
        args.push("--dry-run".into());
    }
    args.push("--access".into());
    args.push("public".into());

    let mut tmp_dir: Option<PathBuf> = None;
    let result: Result<RegistryResult, RegistryError> = (|| {
        if !opts.trusted_publisher {
            let token = opts.env.get("NPM_TOKEN").cloned().unwrap_or_default();
            if token.is_empty() {
                return Err(RegistryError::new(
                    "npm",
                    "NPM_TOKEN required when trusted_publisher: false",
                ));
            }
            let dir = make_tmpdir("agent-publish-npmrc-")?;
            let userconfig = dir.join(".npmrc");
            write_npmrc(&userconfig, &token)?;
            args.push("--userconfig".into());
            args.push(userconfig.display().to_string());
            tmp_dir = Some(dir);
        }

        let r = (opts.spawn)("npm", &args, opts.env);
        if r.code != 0 {
            let merged = if r.stderr.is_empty() {
                &r.stdout
            } else {
                &r.stderr
            };
            let trimmed = merged.trim();
            let start = trimmed.len().saturating_sub(500);
            let tail = &trimmed[start..];
            return Err(RegistryError::new(
                "npm",
                format!("npm publish exited {}: {tail}", r.code),
            ));
        }

        if opts.dry_run {
            return Ok(RegistryResult {
                name: "npm".into(),
                package: Some(opts.package_name.into()),
                version: Some(opts.version.into()),
                provenance: Some(opts.provenance),
                ..Default::default()
            });
        }

        let view_args: Vec<String> = vec![
            "view".into(),
            format!("{}@{}", opts.package_name, opts.version),
            "dist.integrity".into(),
            "--json".into(),
        ];
        let view = (opts.spawn)("npm", &view_args, opts.env);
        let mut integrity = String::new();
        if view.code == 0 && !view.stdout.trim().is_empty() {
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(view.stdout.trim()) {
                if let Some(s) = parsed.as_str() {
                    integrity = s.to_string();
                }
            }
        }
        Ok(RegistryResult {
            name: "npm".into(),
            package: Some(opts.package_name.into()),
            version: Some(opts.version.into()),
            url: Some(format!(
                "https://www.npmjs.com/package/{}/v/{}",
                opts.package_name, opts.version
            )),
            sha256: Some(integrity),
            provenance: Some(opts.provenance),
        })
    })();

    if let Some(d) = tmp_dir {
        let _ = fs::remove_dir_all(d);
    }
    result
}

fn make_tmpdir(prefix: &str) -> Result<PathBuf, RegistryError> {
    let base = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = base.join(format!("{prefix}{nanos}"));
    fs::create_dir_all(&dir).map_err(|e| RegistryError::new("npm", format!("mkdir: {e}")))?;
    Ok(dir)
}

fn write_npmrc(path: &std::path::Path, token: &str) -> Result<(), RegistryError> {
    let mut f = fs::File::create(path)
        .map_err(|e| RegistryError::new("npm", format!("write npmrc: {e}")))?;
    writeln!(f, "//registry.npmjs.org/:_authToken={token}")
        .map_err(|e| RegistryError::new("npm", format!("write npmrc: {e}")))?;
    let mut perms = f
        .metadata()
        .map_err(|e| RegistryError::new("npm", format!("chmod npmrc: {e}")))?
        .permissions();
    perms.set_mode(0o600);
    fs::set_permissions(path, perms)
        .map_err(|e| RegistryError::new("npm", format!("chmod npmrc: {e}")))?;
    Ok(())
}
