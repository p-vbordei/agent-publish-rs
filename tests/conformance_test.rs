//! Conformance C1-C5 (mirrors conformance/*.test.ts).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::process::Command;

use agent_publish::manifest::manifest_to_pretty_json;
use agent_publish::registries::npm::{Env, SpawnFn, SpawnResult};
use agent_publish::{
    build_manifest, empty_results_for, github_release, npm_publish, GithubReleaseOpts,
    GithubReleaseRegistry, NpmPublishOpts, NpmRegistry, PackageSpec, PublishConfig, RegistryResult,
    RegistrySpec,
};
use chrono::{TimeZone, Utc};

// ---- C1 ----------------------------------------------------------------

fn setup_c1_fixture() -> tempfile::TempDir {
    let d = tempfile::Builder::new().prefix("c1-").tempdir().unwrap();
    fs::write(
        d.path().join("package.json"),
        r#"{"name":"agent-id","version":"0.2.0"}"#,
    )
    .unwrap();
    fs::write(
        d.path().join("CHANGELOG.md"),
        "# Changelog\n\n## [0.2.0] - 2026-04-27\n\n### Added\n- thing\n",
    )
    .unwrap();
    fs::write(
        d.path().join("publish.yaml"),
        "version: 1\npackage:\n  name: agent-id\n  language: typescript-bun\nregistries:\n  - kind: npm\n    package: agent-id\n  - kind: github-release\n    repo: p-vbordei/agent-id\n",
    )
    .unwrap();
    d
}

fn run_manifest_cli(cwd: &std::path::Path) -> (String, i32) {
    let exe = env!("CARGO_BIN_EXE_agent-publish");
    let out = Command::new(exe)
        .arg("manifest")
        .current_dir(cwd)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        out.status.code().unwrap_or(-1),
    )
}

fn strip_tagged_at(s: &str) -> String {
    let re = regex::Regex::new(r#""tagged_at": "[^"]+""#).unwrap();
    re.replace(s, r#""tagged_at": "<elided>""#).into_owned()
}

#[test]
fn c1_manifest_byte_identical() {
    let d = setup_c1_fixture();
    let (a, ca) = run_manifest_cli(d.path());
    let (b, cb) = run_manifest_cli(d.path());
    assert_eq!(ca, 0, "first run exit");
    assert_eq!(cb, 0, "second run exit");
    assert_eq!(strip_tagged_at(&a), strip_tagged_at(&b));
}

// ---- C2 ----------------------------------------------------------------

#[test]
fn c2_npm_dry_run_only_one_call_no_view() {
    let calls: std::rc::Rc<RefCell<Vec<Vec<String>>>> = std::rc::Rc::new(RefCell::new(vec![]));
    let calls_c = calls.clone();
    let spawn: SpawnFn = Box::new(move |_cmd: &str, args: &[String], _env: &Env| {
        calls_c.borrow_mut().push(args.to_vec());
        SpawnResult {
            stdout: "ok".into(),
            stderr: String::new(),
            code: 0,
        }
    });
    let env: Env = HashMap::new();
    npm_publish(NpmPublishOpts {
        cwd: "/tmp/x",
        package_name: "x",
        version: "1.0.0",
        provenance: true,
        trusted_publisher: true,
        dry_run: true,
        spawn: &spawn,
        env: &env,
    })
    .unwrap();
    assert_eq!(calls.borrow().len(), 1);
    assert!(calls.borrow()[0].iter().any(|a| a == "--dry-run"));
}

#[test]
fn c2_github_release_dry_run_never_invokes_gh() {
    let called: std::rc::Rc<RefCell<bool>> = std::rc::Rc::new(RefCell::new(false));
    let called_c = called.clone();
    let spawn: SpawnFn = Box::new(move |_cmd, _args, _env| {
        *called_c.borrow_mut() = true;
        SpawnResult {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        }
    });
    let env: Env = HashMap::new();
    github_release(GithubReleaseOpts {
        repo: "o/r",
        version: "1.0.0",
        notes: "x",
        draft: false,
        prerelease: false,
        dry_run: true,
        spawn: &spawn,
        env: &env,
        cwd: "/tmp/x",
    })
    .unwrap();
    assert!(!*called.borrow());
}

// ---- C3 ----------------------------------------------------------------

#[test]
fn c3_partial_failure_manifest_only_includes_successes() {
    let cfg = PublishConfig {
        version: 1,
        package: PackageSpec {
            name: "x".into(),
            language: "typescript-bun".into(),
        },
        registries: vec![
            RegistrySpec::Npm(NpmRegistry {
                package: Some("x".into()),
                provenance: true,
                trusted_publisher: true,
            }),
            RegistrySpec::GithubRelease(GithubReleaseRegistry {
                repo: "o/r".into(),
                draft: false,
                prerelease: false,
            }),
        ],
    };
    let partial = vec![RegistryResult {
        name: "npm".into(),
        package: Some("x".into()),
        version: Some("1.0.0".into()),
        url: Some("https://www.npmjs.com/package/x/v/1.0.0".into()),
        sha256: Some("sha512-abc==".into()),
        provenance: Some(true),
    }];
    let m = build_manifest(
        &cfg,
        "1.0.0",
        Utc.with_ymd_and_hms(2026, 4, 27, 12, 0, 0).unwrap(),
        partial,
    );
    assert_eq!(m.registries.len(), 1);
    assert_eq!(m.registries[0].name, "npm");
    assert!(!m.registries.iter().any(|r| r.name == "github-release"));
}

// ---- C4 ----------------------------------------------------------------

#[test]
fn c4_manifest_validates() {
    let cfg = PublishConfig {
        version: 1,
        package: PackageSpec {
            name: "agent-id".into(),
            language: "typescript-bun".into(),
        },
        registries: vec![
            RegistrySpec::Npm(NpmRegistry {
                package: Some("agent-id".into()),
                provenance: true,
                trusted_publisher: true,
            }),
            RegistrySpec::GithubRelease(GithubReleaseRegistry {
                repo: "p-vbordei/agent-id".into(),
                draft: false,
                prerelease: false,
            }),
        ],
    };
    let m = build_manifest(
        &cfg,
        "0.2.0",
        Utc.with_ymd_and_hms(2026, 4, 27, 12, 0, 0).unwrap(),
        vec![
            RegistryResult {
                name: "npm".into(),
                package: Some("agent-id".into()),
                version: Some("0.2.0".into()),
                url: Some("https://www.npmjs.com/package/agent-id/v/0.2.0".into()),
                sha256: Some("sha512-abc==".into()),
                provenance: Some(true),
            },
            RegistryResult {
                name: "github-release".into(),
                url: Some("https://github.com/p-vbordei/agent-id/releases/tag/v0.2.0".into()),
                ..Default::default()
            },
        ],
    );
    let json = manifest_to_pretty_json(&m);
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    let obj = parsed.as_object().unwrap();
    let allowed: std::collections::BTreeSet<&str> =
        ["schema", "version", "repo", "tagged_at", "registries"]
            .into_iter()
            .collect();
    for k in obj.keys() {
        assert!(allowed.contains(k.as_str()), "extra top-level key: {k}");
    }
    assert_eq!(obj["schema"], "agent-publish/release-manifest/v1");
    let allowed_reg: std::collections::BTreeSet<&str> =
        ["name", "url", "package", "version", "sha256", "provenance"]
            .into_iter()
            .collect();
    for reg in obj["registries"].as_array().unwrap() {
        for k in reg.as_object().unwrap().keys() {
            assert!(allowed_reg.contains(k.as_str()), "extra reg key: {k}");
        }
    }
}

#[test]
fn c4_empty_results_validate() {
    let cfg = PublishConfig {
        version: 1,
        package: PackageSpec {
            name: "x".into(),
            language: "typescript-bun".into(),
        },
        registries: vec![RegistrySpec::Npm(NpmRegistry {
            package: None,
            provenance: true,
            trusted_publisher: true,
        })],
    };
    let m = build_manifest(&cfg, "1.0.0", Utc::now(), empty_results_for(&cfg));
    let json = manifest_to_pretty_json(&m);
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["schema"], "agent-publish/release-manifest/v1");
}

// ---- C5 ----------------------------------------------------------------

#[test]
fn c5_rejects_empty_registries() {
    let yaml = "version: 1\npackage:\n  name: x\n  language: typescript-bun\nregistries: []\n";
    let mut f = tempfile::Builder::new()
        .prefix("c5-")
        .suffix(".yaml")
        .tempfile()
        .unwrap();
    use std::io::Write;
    f.write_all(yaml.as_bytes()).unwrap();
    let err = agent_publish::load_publish_config(f.path().to_str().unwrap()).unwrap_err();
    assert!(matches!(err, agent_publish::PublishConfigError::Invalid(_)));
}

#[test]
fn c5_rejects_missing_version_key() {
    let yaml = "package:\n  name: x\n  language: typescript-bun\nregistries:\n  - kind: npm\n";
    let mut f = tempfile::Builder::new()
        .prefix("c5-")
        .suffix(".yaml")
        .tempfile()
        .unwrap();
    use std::io::Write;
    f.write_all(yaml.as_bytes()).unwrap();
    assert!(agent_publish::load_publish_config(f.path().to_str().unwrap()).is_err());
}

#[test]
fn c5_rejects_malformed_github_release_repo() {
    let yaml = "version: 1\npackage:\n  name: x\n  language: typescript-bun\nregistries:\n  - kind: github-release\n    repo: norepo\n";
    let mut f = tempfile::Builder::new()
        .prefix("c5-")
        .suffix(".yaml")
        .tempfile()
        .unwrap();
    use std::io::Write;
    f.write_all(yaml.as_bytes()).unwrap();
    let err = agent_publish::load_publish_config(f.path().to_str().unwrap()).unwrap_err();
    assert!(format!("{err}").contains("repo"));
}

#[test]
fn c5_rejects_unknown_language() {
    let yaml =
        "version: 1\npackage:\n  name: x\n  language: rust-cargo\nregistries:\n  - kind: npm\n";
    let mut f = tempfile::Builder::new()
        .prefix("c5-")
        .suffix(".yaml")
        .tempfile()
        .unwrap();
    use std::io::Write;
    f.write_all(yaml.as_bytes()).unwrap();
    assert!(agent_publish::load_publish_config(f.path().to_str().unwrap()).is_err());
}
