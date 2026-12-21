![Rust Protobuf / gRPC Template banner](assets/banner.svg)

# Rust Protobuf / gRPC Template

![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange?logo=rust&logoColor=white)
![License MIT](https://img.shields.io/badge/license-MIT-blue.svg)
![buf STANDARD](https://img.shields.io/badge/buf-STANDARD-4f46e5)
![cargo-deny](https://img.shields.io/badge/cargo--deny-checked-success)
![PRs welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)

[![CI](https://github.com/AJackTi/rust-proto-template/actions/workflows/ci.yml/badge.svg)](https://github.com/AJackTi/rust-proto-template/actions/workflows/ci.yml)
[![Docs](https://img.shields.io/badge/docs-rustdoc-blue)](https://ajackti.github.io/rust-proto-template/)

A production-ready, **verifiable** template for a standalone Rust protobuf/gRPC
repository — the Rust counterpart of a dedicated `proto` repo. It owns the `.proto`
sources and the generated bindings crate (`example-proto`: prost messages + tonic
clients/servers), and proves them with an exhaustive conformance suite.

**Use this template** — click *Use this template* on GitHub and rename it in one command:

```bash
./scripts/fill-template.sh my-service-proto
```

Or generate a fresh project with [`cargo-generate`](https://github.com/cargo-generate/cargo-generate)
(the bundled post hook renames everything for you):

```bash
cargo generate --git https://github.com/AJackTi/rust-proto-template --name my-service-proto --allow-commands
```

## Table of Contents

- [Why this template?](#why-this-template)
- [Architecture](#architecture)
- [What is in the template](#what-is-in-the-template)
- [Demo](#demo)
- [Requirements](#requirements)
- [Quick start](#quick-start)
- [Make it your own](#make-it-your-own)
- [Using it from another repo](#using-it-from-another-repo)
- [Verification status](#verification-status)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)
- [Credits](#credits)

## Why this template?

Most Rust proto/gRPC templates on GitHub are minimal `cargo-generate` skeletons: they
require `protoc`, generate a server-only stub, have no schema linting and no tests for the
generated bindings. This template covers the whole lifecycle of a proto package:

| Capability | Typical skeleton | This template |
|---|---|---|
| Versioned packages + directory layout (`proto/<pkg>/v1/`) | ❌ | ✅ `common.v1`, `greeter.v1`, `catalog.v1` |
| Schema linting (`buf lint` STANDARD + `buf breaking` vs `main`) | ❌ | ✅ `buf.yaml` + `make breaking` |
| No `protoc` binary required | ❌ often | ✅ pure-Rust [`protox`] in `build.rs` |
| Generated code kept out of git | varies | ✅ generated at build time into `OUT_DIR` |
| prost messages + tonic clients **and** servers | partial | ✅ from one crate |
| Descriptor set exported for gRPC reflection | ❌ | ✅ `FILE_DESCRIPTOR_SET` |
| Exhaustive message wire conformance | ❌ | ✅ every message round-tripped via `prost-reflect` |
| Every RPC tested end to end | ❌ | ✅ all 4 streaming shapes over loopback tonic |
| Runnable server/client with health + reflection | ❌ | ✅ `examples/` + smoke test |
| Canonical proto3 JSON recipe | ❌ | ✅ `tests/protojson.rs` |
| Strict CI (fmt, clippy, docs, MSRV, cross-platform, buf, deny, typos) | bare `cargo test` | ✅ CI + Docs + Release workflows |
| One-command rename for a new project | manual | ✅ `scripts/fill-template.sh` + `cargo generate` hook |

## Architecture

```mermaid
flowchart LR
    P["proto/&lt;pkg&gt;/v&lt;N&gt;/*.proto<br/>versioned schema"] -->|"protox (no protoc)"| FDS["FileDescriptorSet"]
    FDS --> G["prost + tonic codegen<br/>(build.rs → OUT_DIR)"]
    G --> C["example-proto crate<br/>messages · clients · servers"]
    G --> D["FILE_DESCRIPTOR_SET<br/>(reflection)"]
    G --> T["conformance + proto3 JSON tests"]
    C --> S["examples/server.rs<br/>+ health + reflection"]
    C --> L["examples/client.rs"]
    S --> SM["scripts/smoke-test.sh (CI)"]
    L --> SM
    P -.->|"buf lint / breaking"| B["buf.yaml"]
```

- `proto/` is the single source of truth; no generated code is committed.
- `build.rs` compiles the schema at build time, writes the descriptor set and generates the
  conformance test driver.
- Downstream services depend on the crate via path or git; they never compile `.proto`
  themselves.

## What is in the template

```
proto/                         versioned example schema (replace with your own)
  common/v1/header.proto       shared messages imported across packages
  greeter/v1/greeting.proto    nested message, enum, map, Timestamp, Struct
  greeter/v1/service.proto     unary, server-, client- and bidirectional-streaming RPCs
  catalog/v1/product.proto     repeated messages, enum, nested Variant message
  catalog/v1/service.proto     second service, streaming RPC
build.rs                       protox -> prost + tonic codegen, descriptor set, test fixtures
src/lib.rs                     generated module tree, PACKAGES, FILE_DESCRIPTOR_SET
tests/conformance.rs           exhaustive wire + loopback gRPC conformance tests
tests/protojson.rs             canonical proto3 JSON recipe (prost-reflect + serde_json)
examples/server.rs             runnable server: all RPCs, health checking, reflection
examples/client.rs             runnable client: verifies every RPC, health, reflection
benches/roundtrip.rs           criterion micro-benchmarks for encode/decode hot paths
scripts/smoke-test.sh          end-to-end smoke test: starts server, runs client
scripts/fill-template.sh       one-command rename for a new project
scripts/cargo-generate-post.rhai  cargo-generate hook that calls fill-template.sh
cargo-generate.toml            `cargo generate --git <repo>` support
buf.yaml                       buf STANDARD lint + FILE breaking rules
deny.toml                      cargo-deny (advisories, licenses, bans, sources)
docs/proto-standard.md         architecture, conventions, workflow, testing standard
docs/publishing.md             launch checklist for making the repo public
assets/banner.svg              README banner / social preview
.agents/skills/                vendored agent skill: rust-best-practices (BeautifulRust, MIT)
Makefile                       fmt / clippy / test / doc / smoke / audit / check
CHANGELOG.md                   keep-a-changelog history
.devcontainer/                 Codespaces / VS Code Dev Container definition
.vscode/settings.json          editor + rust-analyzer settings
.github/                       CI, Docs (Pages), Release workflows, templates, Dependabot
```

The example schema deliberately exercises every codegen feature: versioned packages,
cross-package imports, well-known types (`Timestamp`, `Struct`), nested messages, enums,
`map`, `repeated`, and all four RPC shapes.

## Demo

```console
$ cargo run --example server
2026-12-21T14:39:33.114Z  INFO server: gRPC server listening addr=127.0.0.1:50051

$ cargo run --example client
2026-12-21T14:39:33.155Z  INFO client: connected to gRPC server url=http://127.0.0.1:50051
2026-12-21T14:39:33.159Z  INFO client: GreeterService: unary, server, client and bidirectional RPCs passed
2026-12-21T14:39:33.161Z  INFO client: CatalogService: unary and server-streaming RPCs passed
2026-12-21T14:39:33.162Z  INFO client: gRPC health checking passed
2026-12-21T14:39:33.163Z  INFO client: reflection list_services passed services=["catalog.v1.CatalogService", "greeter.v1.GreeterService", "grpc.reflection.v1.ServerReflection"]
2026-12-21T14:39:33.163Z  INFO client: reflection file_containing_symbol passed files=1
2026-12-21T14:39:33.163Z  INFO client: all example client checks passed
```

## Requirements

- Rust 1.85+ (edition 2024; verified on MSRV 1.85 and stable).
- `bash` + `python3` — only for `make smoke` / `scripts/fill-template.sh`.
- [`buf`](https://buf.build/docs/installation) CLI — only for `buf lint` / `make lint-proto`.
- [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) — only for `make deny` / `make audit`.
- [`typos`](https://github.com/crate-ci/typos) — only for `make spellcheck` / `make audit`.

## Quick start

```bash
make check            # fmt-check + clippy + test + doc + smoke
make bench            # criterion micro-benchmarks (encode/decode)
make audit            # cargo deny check + buf lint + buf breaking + typos (optional tools)

# or run the steps directly
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps
bash scripts/smoke-test.sh
```

Try the runnable server and client in two terminals:

```bash
cargo run --example server     # greeter.v1 + catalog.v1 + health + reflection
cargo run --example client     # calls every RPC and verifies results
```

## Make it your own

### One-command rename

```bash
./scripts/fill-template.sh my-service-proto
# optional second argument: repo name (defaults to the crate name)
./scripts/fill-template.sh my-service-proto my-proto-repo
```

The script rewrites `example-proto` → your crate, `example_proto` → your crate identifier
and `rust-proto-template` → your repo name across the repository, then runs `cargo fmt` and
`cargo test` to prove the renamed crate builds. `build.rs` reads `CARGO_PKG_NAME`, so the
generated paths follow automatically.

With cargo-generate, the `post` hook in `cargo-generate.toml` runs the same rename script
for you, so `cargo generate --git <repo> --name my-service-proto --allow-commands` produces
a ready-to-build crate (the hook files themselves are not copied into the new project).

### Manual checklist

1. Replace the example files under `proto/` with your schema, keeping the versioned layout
   `proto/<pkg>/v<N>/` and packages `<pkg>.v<N>` (keeps `buf lint` happy).
2. Rename the package in `Cargo.toml` (`example-proto` → `<your>-proto`).
3. Replace `example_proto` in `tests/`, `examples/`, the doc examples in `src/lib.rs` and
   these docs with your crate identifier.
4. Run `cargo test`: the conformance suite discovers new packages, messages, services and
   RPCs automatically — there are no hand-maintained lists to update. Update the counts
   mentioned in `README.md` / `docs/proto-standard.md`.
5. Update `README.md`, `CHANGELOG.md`, the license holder in `LICENSE`, the CI badge URL and
   the discussions link in `.github/ISSUE_TEMPLATE/config.yml`.
6. Run `make check` and `make audit`.

The conformance tests fail loudly if a message is not wire-compatible with its descriptor or
an RPC cannot be called end to end, so the template stays safe to edit.

## Using it from another repo

```toml
# consumer workspace root Cargo.toml
[workspace.dependencies]
example-proto = { path = "../rust-proto-template" }
# or: example-proto = { git = "https://github.com/<your-org>/<your-proto-repo>.git", tag = "v0.1.0" }

# member crate Cargo.toml
[dependencies]
example-proto.workspace = true
```

```rust
use example_proto::greeter::v1::{greeter_service_client::GreeterServiceClient, SayHelloRequest};
use example_proto::catalog::v1::catalog_service_client::CatalogServiceClient;
```

## Verification status (example schema)

| Check | Result |
|---|---|
| `.proto` files / packages | 5 files, 3 versioned packages (`common.v1`, `greeter.v1`, `catalog.v1`) |
| Messages | 21 structs, every one wire-round-tripped via `prost-reflect` |
| Services / RPCs | 2 services / 7 RPCs (unary, server-streaming, client-streaming, bidirectional), every one called over loopback tonic gRPC |
| `cargo test --workspace --all-features` | pass (9 conformance + 2 proto3 JSON tests + 1 doctest), including on MSRV 1.85.0 |
| `cargo clippy ... -- -D warnings` | clean |
| `cargo doc` with `-D warnings` | clean |
| `scripts/smoke-test.sh` | pass — server + client: all 7 RPCs, health, reflection |
| `buf lint` (STANDARD) | clean |
| `cargo deny check` | clean (advisories, bans, licenses, sources) |
| `typos` | clean |
| `cargo package` | packaged and built from the tarball |
| `cargo bench --bench roundtrip` | runs (criterion encode/decode benchmarks) |
| `cargo generate` flow | generated project renamed and tested |

## Benchmarks

```bash
make bench    # or: cargo bench --bench roundtrip
```

`benches/roundtrip.rs` (criterion) measures the generated `prost` encode/decode paths for
`catalog.v1.Product` and `common.v1.PageRequest`. Indicative numbers on an Apple Silicon
laptop: ~150 ns encode / ~500 ns decode for the populated `Product`, ~22 ns encode for
`PageRequest`; treat them as a baseline for your machine, not a guarantee.

## Documentation

- Hosted API docs (rustdoc): <https://ajackti.github.io/rust-proto-template/>
- [docs/proto-standard.md](docs/proto-standard.md) — architecture, generated API
  conventions, build pipeline, how to change protos, testing standard, decisions.
- [docs/publishing.md](docs/publishing.md) — checklist to publish and promote the repo
  (GitHub template settings, topics, badges, Pages, release, sharing).

## Contributing

Contributions are welcome! Read [CONTRIBUTING.md](CONTRIBUTING.md) and
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). For security reports, use
[SECURITY.md](SECURITY.md). Release history lives in [CHANGELOG.md](CHANGELOG.md).

## License

MIT — see [LICENSE](LICENSE).

## Credits

- The vendored agent skill in `.agents/skills/` is
  [BeautifulRust](https://github.com/morganlinton/BeautifulRust) (`rust-best-practices`),
  MIT licensed — its lint policy is adapted in `Cargo.toml` and `clippy.toml`.
- Built on the excellent Rust ecosystem: [`prost`](https://github.com/tokio-rs/prost),
  [`tonic`](https://github.com/hyperium/tonic), [`protox`](https://github.com/andrewhickman/protox),
  [`prost-reflect`](https://github.com/andrewhickman/prost-reflect),
  [`tonic-health`](https://github.com/hyperium/tonic), [`tonic-reflection`](https://github.com/hyperium/tonic),
  [`buf`](https://github.com/bufbuild/buf) and
  [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny).

[`protox`]: https://crates.io/crates/protox
