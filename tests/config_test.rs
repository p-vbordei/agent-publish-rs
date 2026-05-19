//! Mirrors tests/config.test.ts.

use agent_publish::{load_publish_config, PublishConfigError, RegistrySpec};
use std::io::Write;

const VALID: &str = r#"version: 1
package:
  name: agent-id
  language: typescript-bun
registries:
  - kind: npm
    package: agent-id
    provenance: true
    trusted_publisher: true
  - kind: github-release
    repo: p-vbordei/agent-id
    draft: false
    prerelease: false
"#;

fn write_tmp(yaml: &str) -> String {
    let mut f = tempfile::Builder::new()
        .prefix("ap-cfg-")
        .suffix(".yaml")
        .tempfile()
        .unwrap();
    f.write_all(yaml.as_bytes()).unwrap();
    let path = f.path().display().to_string();
    f.keep().unwrap();
    path
}

#[test]
fn parses_valid_2_registry_config() {
    let cfg = load_publish_config(&write_tmp(VALID)).unwrap();
    assert_eq!(cfg.version, 1);
    assert_eq!(cfg.package.name, "agent-id");
    assert_eq!(cfg.registries.len(), 2);
    assert!(matches!(cfg.registries[0], RegistrySpec::Npm(_)));
    assert!(matches!(cfg.registries[1], RegistrySpec::GithubRelease(_)));
}

#[test]
fn npm_defaults_provenance_and_trusted_publisher_true() {
    let yaml =
        "version: 1\npackage:\n  name: x\n  language: typescript-bun\nregistries:\n  - kind: npm\n";
    let cfg = load_publish_config(&write_tmp(yaml)).unwrap();
    if let RegistrySpec::Npm(npm) = &cfg.registries[0] {
        assert!(npm.provenance);
        assert!(npm.trusted_publisher);
    } else {
        panic!("expected npm");
    }
}

#[test]
fn rejects_empty_registries() {
    let yaml = "version: 1\npackage:\n  name: x\n  language: typescript-bun\nregistries: []\n";
    let err = load_publish_config(&write_tmp(yaml)).unwrap_err();
    assert!(matches!(err, PublishConfigError::Invalid(_)));
}

#[test]
fn rejects_invalid_version() {
    let yaml =
        "version: 2\npackage:\n  name: x\n  language: typescript-bun\nregistries:\n  - kind: npm\n";
    let err = load_publish_config(&write_tmp(yaml)).unwrap_err();
    assert!(format!("{err}").contains("version"));
}

#[test]
fn rejects_unknown_registry_kind() {
    let yaml = "version: 1\npackage:\n  name: x\n  language: typescript-bun\nregistries:\n  - kind: alien\n";
    let err = load_publish_config(&write_tmp(yaml)).unwrap_err();
    assert!(matches!(err, PublishConfigError::Invalid(_)));
}

#[test]
fn rejects_extra_top_level_key() {
    let yaml = format!("{VALID}extra: nope\n");
    let err = load_publish_config(&write_tmp(&yaml)).unwrap_err();
    assert!(matches!(err, PublishConfigError::Invalid(_)));
}

#[test]
fn rejects_extra_package_key() {
    let yaml = "version: 1\npackage:\n  name: x\n  language: typescript-bun\n  weird: y\nregistries:\n  - kind: npm\n";
    let err = load_publish_config(&write_tmp(yaml)).unwrap_err();
    assert!(matches!(err, PublishConfigError::Invalid(_)));
}

#[test]
fn rejects_unknown_language() {
    let yaml =
        "version: 1\npackage:\n  name: x\n  language: rust-cargo\nregistries:\n  - kind: npm\n";
    let err = load_publish_config(&write_tmp(yaml)).unwrap_err();
    assert!(format!("{err}").contains("language"));
}

#[test]
fn rejects_malformed_github_release_repo() {
    let yaml = "version: 1\npackage:\n  name: x\n  language: typescript-bun\nregistries:\n  - kind: github-release\n    repo: norepo\n";
    let err = load_publish_config(&write_tmp(yaml)).unwrap_err();
    assert!(format!("{err}").contains("repo"));
}
