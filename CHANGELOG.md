# Changelog

All notable changes to this template are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project adheres to
[Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-21

### Added

- Standalone Rust protobuf/gRPC package (`example-proto`) generated at build time from
  `proto/` with `protox` + `tonic-prost-build` (no `protoc` required, no generated code
  committed).
- Versioned example schema (`common.v1`, `greeter.v1`, `catalog.v1`): 21 messages,
  2 services, 7 RPCs covering unary, server-streaming, client-streaming and
  bidirectional-streaming shapes.
- Exhaustive conformance suite: descriptor-driven wire round-trip for every message and
  loopback tonic calls for every RPC, plus golden wire bytes and file-descriptor export
  (`FILE_DESCRIPTOR_SET`, reflection-ready).
- Canonical proto3 JSON recipe (`tests/protojson.rs`) using `prost-reflect` + `serde_json`.
- `buf breaking --against '.git#branch=main'` target (`make breaking`) checked in CI.
- Runnable `examples/server.rs` (health checking + server reflection) and
  `examples/client.rs`, exercised by `scripts/smoke-test.sh`.
- `buf.yaml` (STANDARD lint + FILE breaking), `deny.toml` (cargo-deny), strict workspace
  lint policy, `Makefile`, MSRV 1.85, CI (fmt, clippy, tests, docs, smoke, MSRV, buf lint,
  cargo-deny) and Dependabot.
- Community and launch files: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`,
  issue templates, pull request template, `.vscode/settings.json`, `docs/publishing.md`,
  README banner (`assets/banner.svg`) with badges, Mermaid architecture diagram and demo.
- `scripts/fill-template.sh`: one-command crate/repo rename that rewrites every reference
  and runs `cargo fmt` + `cargo test`.
- Workflows: cross-platform tests (macOS, Windows), `cargo package` check, rustdoc GitHub
  Pages (`docs.yml`), tag-driven GitHub Release (`release.yml`), `typos` spellcheck and a
  `template-rename` job that runs `scripts/fill-template.sh` on a clean archive.
- Dev container (`.devcontainer/devcontainer.json`) for Codespaces / VS Code.
- Docker/CI-friendly example smoke test verified end to end; `make spellcheck`.
- Benchmarks: `benches/roundtrip.rs` (criterion) and `make bench`.
- `cargo-generate` support: `cargo-generate.toml` + `scripts/cargo-generate-post.rhai`
  post hook running `fill-template.sh --no-test`; CI job `template-cargo-generate`
  generates a project with `cargo generate` and tests it.
- Documentation: `README.md`, `docs/proto-standard.md`, `proto/README.md`.

### Fixed

- README banner: shortened the subtitle, moved the terminal artwork so the text no
  longer overlaps, clipped the decorative artwork to the rounded frame, and restored the
  "exhaustive conformance" wording.
