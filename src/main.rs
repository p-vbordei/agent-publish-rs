//! CLI entry point (mirrors src/index.ts).

use std::collections::HashMap;
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

use agent_publish::manifest::manifest_to_pretty_json;
use agent_publish::registries::npm::{Env, SpawnFn, SpawnResult};
use agent_publish::{
    build_manifest, detect_version, empty_results_for, extract_section, github_release,
    load_publish_config, npm_publish, precheck, ChangelogError, GithubReleaseOpts, NpmPublishOpts,
    PublishConfigError, RegistryResult, RegistrySpec,
};
use chrono::Utc;

fn usage() -> ! {
    eprintln!("Usage: agent-publish <publish|manifest> [args]");
    exit(64);
}

fn real_spawn() -> SpawnFn {
    Box::new(|cmd: &str, args: &[String], env: &Env| {
        let out = Command::new(cmd).args(args).envs(env.iter()).output();
        match out {
            Ok(o) => SpawnResult {
                stdout: String::from_utf8_lossy(&o.stdout).to_string(),
                stderr: String::from_utf8_lossy(&o.stderr).to_string(),
                code: o.status.code().unwrap_or(-1),
            },
            Err(e) => SpawnResult {
                stdout: String::new(),
                stderr: format!("spawn {cmd} failed: {e}"),
                code: -1,
            },
        }
    })
}

fn env_map() -> Env {
    env::vars().collect::<HashMap<_, _>>()
}

fn cmd_manifest(cwd: &str) -> i32 {
    let cfg_path = PathBuf::from(cwd).join("publish.yaml");
    let cfg = match load_publish_config(&cfg_path.display().to_string()) {
        Ok(c) => c,
        Err(PublishConfigError::Io { path, source })
            if source.kind() == std::io::ErrorKind::NotFound =>
        {
            eprintln!("publish.yaml not found at {path}");
            return 1;
        }
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let version = match detect_version(cwd) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let ch_path = PathBuf::from(cwd).join("CHANGELOG.md");
    let ch_text = match std::fs::read_to_string(&ch_path) {
        Ok(t) => t,
        Err(_) => {
            eprintln!("CHANGELOG.md not found at {}", ch_path.display());
            return 1;
        }
    };
    if let Err(ChangelogError::Missing(_)) = extract_section(&ch_text, &version) {
        eprintln!("version {version} not found in CHANGELOG.md");
        return 1;
    }
    let manifest = build_manifest(&cfg, &version, Utc::now(), empty_results_for(&cfg));
    println!("{}", manifest_to_pretty_json(&manifest));
    0
}

fn cmd_publish(cwd: &str, argv: &[String]) -> i32 {
    let dry_run = argv.iter().any(|a| a == "--dry-run");
    let from_tag = argv
        .iter()
        .position(|a| a == "--from-tag")
        .and_then(|i| argv.get(i + 1).cloned());
    let cfg_path = PathBuf::from(cwd).join("publish.yaml");
    let cfg = match load_publish_config(&cfg_path.display().to_string()) {
        Ok(c) => c,
        Err(PublishConfigError::Io { path, source })
            if source.kind() == std::io::ErrorKind::NotFound =>
        {
            eprintln!("publish.yaml not found at {path}");
            return 1;
        }
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let version = match detect_version(cwd) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let ch_text = match std::fs::read_to_string(PathBuf::from(cwd).join("CHANGELOG.md")) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let notes = match extract_section(&ch_text, &version) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    if let Err(e) = precheck(cwd, &version, from_tag.as_deref()) {
        eprintln!("{e}");
        return 2;
    }

    let env = env_map();
    let spawn = real_spawn();
    let mut results: Vec<RegistryResult> = vec![];
    let mut failed = false;
    for reg in &cfg.registries {
        let outcome: Result<RegistryResult, agent_publish::RegistryError> = match reg {
            RegistrySpec::Npm(npm) => {
                let pkg = npm
                    .package
                    .clone()
                    .unwrap_or_else(|| cfg.package.name.clone());
                npm_publish(NpmPublishOpts {
                    cwd,
                    package_name: &pkg,
                    version: &version,
                    provenance: npm.provenance,
                    trusted_publisher: npm.trusted_publisher,
                    dry_run,
                    spawn: &spawn,
                    env: &env,
                })
            }
            RegistrySpec::GithubRelease(gh) => github_release(GithubReleaseOpts {
                repo: &gh.repo,
                version: &version,
                notes: &notes,
                draft: gh.draft,
                prerelease: gh.prerelease,
                dry_run,
                spawn: &spawn,
                env: &env,
                cwd,
            }),
        };
        match outcome {
            Ok(r) => results.push(r),
            Err(e) => {
                failed = true;
                eprintln!("{e}");
            }
        }
    }
    let manifest = build_manifest(&cfg, &version, Utc::now(), results);
    println!("{}", manifest_to_pretty_json(&manifest));
    if failed {
        3
    } else {
        0
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let cwd = env::current_dir().expect("cwd").display().to_string();
    let code = match args[0].as_str() {
        "manifest" => cmd_manifest(&cwd),
        "publish" => cmd_publish(&cwd, &args[1..]),
        _ => usage(),
    };
    exit(code);
}
