# agent-publish (Rust)

[![CI](https://github.com/p-vbordei/agent-publish-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/p-vbordei/agent-publish-rs/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache%202.0-green)](./LICENSE)

> **Rust port of [`@p-vbordei/agent-publish`](https://github.com/p-vbordei/agent-publish).** One-shot multi-registry release publisher for OSS packages. Emits a canonical (RFC 8785 JCS) JSON release manifest. Passes the same C1–C5 conformance suite.

## Install

```bash
cargo add agent-publish              # as a library
cargo install agent-publish          # for the CLI
```

## Usage

```bash
# In your repo, alongside package.json + CHANGELOG.md + publish.yaml:
agent-publish manifest                 # preview the JSON manifest
agent-publish publish --dry-run        # full flow, no network writes
agent-publish publish                  # for real: npm + GH release + manifest
```

## Conformance

```bash
cargo test
```

C1 (manifest byte-purity), C2 (dry-run no writes), C3 (partial-failure manifest),
C4 (manifest schema), C5 (publish.yaml strict) — all green.

## Deviations from TS reference

- Actual `npm`/`gh` invocations are delegated to a `SpawnFn` boxed closure,
  mirroring the TS reference. Tests stub these — no real network in tests.

## License

Apache-2.0
