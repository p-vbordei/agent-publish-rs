//! Rust port of `@p-vbordei/agent-publish`. Library entry point exposing every
//! module so the binary at `src/main.rs` and downstream users can call them.

pub mod changelog;
pub mod config;
pub mod manifest;
pub mod precheck;
pub mod registries;
pub mod version;

pub use changelog::{extract_section, ChangelogError};
pub use config::{
    load_publish_config, GithubReleaseRegistry, NpmRegistry, PackageSpec, PublishConfig,
    PublishConfigError, RegistrySpec,
};
pub use manifest::{
    build_manifest, canonical_manifest_bytes, empty_results_for, RegistryResult, ReleaseManifest,
};
pub use precheck::{precheck, PrecheckError};
pub use registries::github_release::{github_release, GithubReleaseOpts};
pub use registries::npm::{npm_publish, NpmPublishOpts, RegistryError, SpawnFn, SpawnResult};
pub use version::{detect_version, VersionError};
