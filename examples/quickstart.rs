//! Quickstart: build a release manifest and print canonical JCS bytes.
//!
//! Runs entirely offline. The npm adapter is invoked with a stubbed `SpawnFn`
//! so neither network calls nor a real `npm` binary are needed.
//!
//! Run:
//!     cargo run --example quickstart

use std::collections::HashMap;

use agent_publish::{
    build_manifest, canonical_manifest_bytes,
    config::{GithubReleaseRegistry, NpmRegistry, PackageSpec, PublishConfig, RegistrySpec},
    npm_publish,
    registries::npm::{Env, NpmPublishOpts, SpawnFn, SpawnResult},
};
use chrono::{TimeZone, Utc};

fn fake_spawn() -> SpawnFn {
    Box::new(|cmd: &str, args: &[String], _env: &Env| {
        if cmd == "npm" && args.first().map(String::as_str) == Some("publish") {
            return SpawnResult {
                stdout: "+ agent-id@0.1.0\n".into(),
                stderr: String::new(),
                code: 0,
            };
        }
        if cmd == "npm" && args.first().map(String::as_str) == Some("view") {
            return SpawnResult {
                stdout: "\"sha512-Ki1ScEwgQ8K0bV2W9k7CWnHFq2x8K3T8sZ3X7K0Ld5g=\"\n".into(),
                stderr: String::new(),
                code: 0,
            };
        }
        SpawnResult {
            stdout: String::new(),
            stderr: "unexpected".into(),
            code: 1,
        }
    })
}

fn main() {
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

    let spawn = fake_spawn();
    let env: Env = HashMap::new();

    let npm_result = npm_publish(NpmPublishOpts {
        cwd: ".",
        package_name: "agent-id",
        version: "0.1.0",
        provenance: true,
        trusted_publisher: true,
        dry_run: false,
        spawn: &spawn,
        env: &env,
    })
    .expect("npm publish");

    let tagged_at = Utc.with_ymd_and_hms(2025, 1, 1, 0, 0, 0).unwrap();
    let manifest = build_manifest(&cfg, "0.1.0", tagged_at, vec![npm_result]);

    let bytes = canonical_manifest_bytes(&manifest).expect("jcs");
    println!("{}", String::from_utf8(bytes).expect("utf-8"));
}
