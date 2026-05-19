//! github-release adapter (mirrors src/registries/github-release.ts).

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use regex::Regex;

use crate::manifest::RegistryResult;
use crate::registries::npm::{Env, RegistryError, SpawnFn};

pub struct GithubReleaseOpts<'a> {
    pub repo: &'a str,
    pub version: &'a str,
    pub notes: &'a str,
    pub draft: bool,
    pub prerelease: bool,
    pub dry_run: bool,
    pub spawn: &'a SpawnFn,
    pub env: &'a Env,
    pub cwd: &'a str,
}

pub fn github_release(opts: GithubReleaseOpts) -> Result<RegistryResult, RegistryError> {
    let tag = format!("v{}", opts.version);
    if opts.dry_run {
        return Ok(RegistryResult {
            name: "github-release".into(),
            url: Some(format!(
                "https://github.com/{}/releases/tag/{}",
                opts.repo, tag
            )),
            ..Default::default()
        });
    }
    let dir = make_tmpdir("agent-publish-notes-")?;
    let notes_path = dir.join("notes.md");
    let res: Result<RegistryResult, RegistryError> = (|| {
        let mut f = fs::File::create(&notes_path)
            .map_err(|e| RegistryError::new("github-release", format!("write notes: {e}")))?;
        f.write_all(opts.notes.as_bytes())
            .map_err(|e| RegistryError::new("github-release", format!("write notes: {e}")))?;
        let mut args: Vec<String> = vec![
            "release".into(),
            "create".into(),
            tag.clone(),
            "--repo".into(),
            opts.repo.into(),
            "--title".into(),
            tag.clone(),
            "--notes-file".into(),
            notes_path.display().to_string(),
        ];
        if opts.draft {
            args.push("--draft".into());
        }
        if opts.prerelease {
            args.push("--prerelease".into());
        }
        let r = (opts.spawn)("gh", &args, opts.env);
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
                "github-release",
                format!("gh release create exited {}: {tail}", r.code),
            ));
        }
        let url_re = Regex::new(r"https://github\.com/[^\s]+").expect("url regex");
        let url = url_re
            .find(&r.stdout)
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| format!("https://github.com/{}/releases/tag/{}", opts.repo, tag));
        Ok(RegistryResult {
            name: "github-release".into(),
            url: Some(url),
            ..Default::default()
        })
    })();
    let _ = fs::remove_dir_all(&dir);
    res
}

fn make_tmpdir(prefix: &str) -> Result<PathBuf, RegistryError> {
    let base = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = base.join(format!("{prefix}{nanos}"));
    fs::create_dir_all(&dir)
        .map_err(|e| RegistryError::new("github-release", format!("mkdir: {e}")))?;
    Ok(dir)
}
