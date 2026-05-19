# Changelog

All notable changes to this project are documented here. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); the project follows
[Semantic Versioning](https://semver.org/).

## [0.1.0] — 2026-05-19

### Added
- Initial Rust port of [`@p-vbordei/agent-publish`](https://github.com/p-vbordei/agent-publish) (npm v0.1.2).
- Strict `publish.yaml` schema parser (`load_publish_config`) with rejection of unknown keys, missing fields, and invalid enums.
- `precheck()` — clean working tree, tag exists, HEAD SHA matches tag, optional `--from-tag` override.
- JCS-canonical `ReleaseManifest` builder (`build_manifest`, `canonical_manifest_bytes`); byte-identical to TS reference.
- `npm` registry adapter with provenance flag, trusted-publisher / `NPM_TOKEN` fallback, and integrity sha256 via `npm view`.
- `github-release` adapter using the `gh` CLI for release creation.
- `SpawnFn` boxed-closure injection across every adapter — tests run fully offline.
- CLI: `agent-publish manifest | publish [--dry-run] [--from-tag vX.Y.Z]` (`clap` derive).
- Conformance suite C1 (manifest byte-purity), C2 (dry-run no writes), C3 (partial-failure manifest), C4 (manifest schema), C5 (publish.yaml strict) — all green.
- Runnable `examples/quickstart.rs` that emits canonical manifest bytes offline.

[0.1.0]: https://github.com/p-vbordei/agent-publish-rs/releases/tag/v0.1.0
