//! Mirrors tests/manifest.test.ts.

use agent_publish::{
    build_manifest, canonical_manifest_bytes, empty_results_for, GithubReleaseRegistry,
    NpmRegistry, PackageSpec, PublishConfig, RegistrySpec,
};
use chrono::{TimeZone, Utc};

fn cfg() -> PublishConfig {
    PublishConfig {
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
    }
}

#[test]
fn produces_v1_schema_shape() {
    let m = build_manifest(
        &cfg(),
        "0.2.0",
        Utc.with_ymd_and_hms(2026, 4, 27, 12, 0, 0).unwrap(),
        empty_results_for(&cfg()),
    );
    assert_eq!(m.schema, "agent-publish/release-manifest/v1");
    assert_eq!(m.version, "0.2.0");
    assert_eq!(m.repo, "p-vbordei/agent-id");
    assert_eq!(m.tagged_at, "2026-04-27T12:00:00.000Z");
    assert_eq!(m.registries.len(), 2);
}

#[test]
fn includes_provenance_flag_for_npm() {
    let c = cfg();
    let m = build_manifest(&c, "0.2.0", Utc::now(), empty_results_for(&c));
    let npm = m.registries.iter().find(|r| r.name == "npm").unwrap();
    assert_eq!(npm.provenance, Some(true));
    assert_eq!(npm.package.as_deref(), Some("agent-id"));
}

#[test]
fn infers_repo_unknown_for_npm_only() {
    let c = PublishConfig {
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
    let m = build_manifest(&c, "0.2.0", Utc::now(), empty_results_for(&c));
    assert_eq!(m.repo, "<unknown>");
}

#[test]
fn canonical_bytes_are_deterministic() {
    let m = build_manifest(
        &cfg(),
        "0.2.0",
        Utc.with_ymd_and_hms(2026, 4, 27, 12, 0, 0).unwrap(),
        empty_results_for(&cfg()),
    );
    let a = canonical_manifest_bytes(&m).unwrap();
    let b = canonical_manifest_bytes(&m).unwrap();
    assert_eq!(a, b);
    assert!(
        String::from_utf8_lossy(&a).contains("\"schema\":\"agent-publish/release-manifest/v1\"")
    );
}
