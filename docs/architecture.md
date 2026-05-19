# Architecture — agent-publish (Rust)

## Goal

Port [`@p-vbordei/agent-publish`](https://github.com/p-vbordei/agent-publish) — a one-shot, multi-registry release publisher — to idiomatic Rust while preserving byte-for-byte compatibility with the TypeScript reference's JCS-canonical release manifest. The Rust port must pass the same C1–C5 conformance clauses.

## Module map

Each Rust module mirrors one TS source file. Public surface lives under `src/`.

| Rust module | TS counterpart | Responsibility |
|---|---|---|
| `config.rs` | `src/config.ts` | Strict `publish.yaml` parser; rejects unknown keys, missing required fields, invalid enums. |
| `version.rs` | `src/version.ts` | Reads `package.json#version` with semver shape validation. |
| `changelog.rs` | `src/changelog.ts` | Extracts the `## [vX.Y.Z]` section from `CHANGELOG.md`. |
| `precheck.rs` | `src/precheck.ts` | Clean working tree, tag exists, HEAD SHA matches tag. |
| `manifest.rs` | `src/manifest.ts` | Builds `ReleaseManifest`; canonicalizes to RFC 8785 bytes. |
| `registries/npm.rs` | `src/registries/npm.ts` | `npm publish` adapter with provenance + trusted-publisher / token fallback. |
| `registries/github_release.rs` | `src/registries/github-release.ts` | `gh release create` adapter. |
| `main.rs` | `src/index.ts` | `agent-publish manifest \| publish [--dry-run] [--from-tag X]` CLI dispatcher. |

## Dependency choices

| Concern | Crate | Why |
|---|---|---|
| YAML parser | `serde_yaml` | De-facto standard; `Value` API makes the strict-schema walk straightforward. |
| JSON | `serde_json` with `preserve_order` | Lets us emit pretty manifests in declared field order to match TS. |
| JCS canonicalization | `serde_jcs` | RFC 8785 reference crate; produces the same bytes as the TS port. |
| Error types | `thiserror` | Compact derive for the small handful of error enums. |
| Regex | `regex` | Single, vetted dependency for npm package / repo / version validators. |
| Datetime | `chrono` | `format("%Y-%m-%dT%H:%M:%S%.3fZ")` mirrors JavaScript `Date.toISOString()`. |
| CLI | `clap` (`derive`) | Familiar derive macro for `manifest` / `publish` + flags. |
| HTTP / GitHub API | none (shell out to `gh`) | Mirrors TS reference, which delegates to the `gh` CLI for auth and release creation. |
| Process spawn | stdlib `std::process` | Used only inside the real `SpawnFn` in `main.rs`; library code never spawns directly. |

No async runtime. No HTTP client. The binary stays small and the test suite stays offline.

## SpawnFn pattern

The TS reference threads a `SpawnFn` (typed as `(cmd, args, env) => Promise<{stdout, stderr, code}>`) into every registry adapter. The Rust port mirrors this with a boxed closure:

```rust
pub type Env = HashMap<String, String>;
pub type SpawnFn = Box<dyn Fn(&str, &[String], &Env) -> SpawnResult>;
```

The real implementation in `main.rs` wraps `std::process::Command`. Tests inject a closure that asserts on the command + args and returns a fabricated `SpawnResult`. Adapters (`npm_publish`, `github_release`) never call `Command` directly — they call `(opts.spawn)(...)`. This keeps the CLI surface offline-testable and lets us assert that `--dry-run` issues only the expected commands.

## Byte-determinism invariants

The release manifest is the only artifact that crosses ports, so it must be reproducible to the byte:

1. **JCS canonicalization** via `serde_jcs` — keys lexicographically sorted, no whitespace, no insignificant zeros.
2. **`tagged_at`** uses millisecond-precision ISO 8601 with a `Z` suffix (`iso_ms` in `manifest.rs`), matching JS `Date.toISOString()`.
3. **Optional fields are omitted, not nulled** — `RegistryResult` uses `#[serde(skip_serializing_if = "Option::is_none")]` to match TS `undefined` drop behavior.
4. **Schema constant** is `agent-publish/release-manifest/v1` (frozen for v0.1).

Conformance C1 hashes the manifest bytes from each port and compares against a recorded fixture.

## Testing strategy

- `tests/config_test.rs` — strict-schema acceptance + rejection (C5).
- `tests/version_test.rs` — semver shape + missing/malformed `package.json`.
- `tests/changelog_test.rs` — section extraction, missing version, malformed headings.
- `tests/precheck_test.rs` — dirty tree, missing tag, HEAD/tag mismatch, `--from-tag` override.
- `tests/manifest_test.rs` — JCS byte stability, optional-field omission (C1, C4).
- `tests/npm_test.rs` — npm adapter behavior via stubbed `SpawnFn`.
- `tests/github_release_test.rs` — gh adapter behavior via stubbed `SpawnFn`.
- `tests/conformance_test.rs` — C1–C5 wired up as a single integration suite.

Run everything with `cargo test` (48 tests across 8 binaries).
