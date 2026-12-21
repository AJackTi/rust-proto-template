# Rust Protobuf / gRPC Standard

A reusable standard for how a Rust codebase organises Protocol Buffers and gRPC: one
standalone proto repository owning the `.proto` sources and the generated bindings crate,
consumed by service workspaces as a path or git dependency.

## 1. Architecture

```
<proto-repo>/                  <- this repository (Cargo package `example-proto`)
  proto/<pkg>/<version>/*.proto<- single source of truth (versioned packages, no code)
  build.rs                     <- protox -> prost + tonic codegen (build time)
  src/lib.rs                   <- includes the generated module tree, exports PACKAGES
  tests/conformance.rs         <- exhaustive conformance tests
  tests/protojson.rs           <- canonical proto3 JSON recipe (prost-reflect + serde_json)
  examples/{server,client}.rs  <- runnable server (health + reflection) and client
  scripts/smoke-test.sh        <- end-to-end smoke test of the examples
  buf.yaml                     <- buf STANDARD lint + FILE breaking rules
<service-workspace>/           <- sibling workspace (separate repo)
  crates/<sdk>/                <- depends on example-proto = { path = "../rust-proto-template" }
  services|workers/<name>/     <- depend on the proto crate, never compile .proto themselves
```

Rules:

1. **One `.proto` tree, one proto repo.** Every `.proto` lives in `proto/` at the root of
   the proto repository. No service or worker keeps its own copy or runs its own codegen.
2. **Versioned packages, directory mirrors package.** Packages are `<name>.v<major>`
   (`catalog.v1`) and live under `proto/<name>/v<major>/`, matching `buf lint`'s
   `PACKAGE_DIRECTORY_MATCH` and `PACKAGE_VERSION_SUFFIX` rules.
3. **Code is generated at build time, never committed.** `build.rs` writes Rust into
   `OUT_DIR`; `src/lib.rs` only includes it. Generated files are never edited by hand.
4. **No `protoc` dependency.** `protox` compiles the `.proto` files in pure Rust, so builds
   are reproducible on any machine with a Rust toolchain (CI, laptops, containers).
5. **Clients and servers always come from the same crate.** `tonic-prost-build` generates
   both `*_client` and `*_server` modules for every service.
6. **Wire compatibility is defined by the `.proto` files**, not by mirroring types from
   another language: package names, message names, field numbers, enum numbers, service
   names and RPC names define the wire contract. Rust-side layout follows Rust conventions
   (see below).
7. **One canonical `.proto` set.** Do not keep parallel "flattened" or generated copies of
   the schema in other directories or repositories.

## 2. Generated API conventions

The generator follows standard `prost` / `tonic` naming, so no surprises for Rust users.
Each package becomes a nested Rust module mirroring its dotted name:

| Protobuf | Rust |
|---|---|
| `package catalog.v1;` | `example_proto::catalog::v1` |
| `message Product` | `example_proto::catalog::v1::Product` |
| nested `message Product { message Variant }` | `example_proto::catalog::v1::product::Variant` |
| `service CatalogService` | `example_proto::catalog::v1::catalog_service_client::CatalogServiceClient<T>` and `example_proto::catalog::v1::catalog_service_server::{CatalogService, CatalogServiceServer<T>}` |
| `rpc GetProduct` | `client.get_product(Request::new(..))` |
| `rpc WatchProducts (...) returns (stream WatchProductsResponse)` | server-streaming method returning `tonic::Response<tonic::Streaming<WatchProductsResponse>>` on the client |
| `rpc CollectGreetings (stream CollectGreetingsRequest) returns (CollectGreetingsResponse)` | client-streaming method taking `impl tonic::IntoStreamingRequest<Message = CollectGreetingsRequest>` on the client |
| `rpc ChatGreetings (stream ChatGreetingsRequest) returns (stream ChatGreetingsResponse)` | bidirectional-streaming method returning `tonic::Response<tonic::Streaming<ChatGreetingsResponse>>` on the client |
| `map<string, string>` | `std::collections::HashMap<String, String>` |
| `enum Category` | generated Rust enum (`Category::Electronics`) stored as `i32` on message fields; `From<Category> for i32` and `TryFrom<i32>` are generated |
| `google.protobuf.Timestamp` / `Struct` | `prost_types::Timestamp` / `prost_types::Struct` |
| `repeated T` | `Vec<T>` |
| `bytes` | `Vec<u8>` |

- `prost-types` is re-exported from the crate (`example_proto::prost_types`), so consumers
  always use the matching version.
- `example_proto::FILE_DESCRIPTOR_SET` exposes the encoded `FileDescriptorSet` for gRPC
  server reflection (e.g. `tonic-reflection`).
- `google.*` packages are **not** re-exported as modules; well-known types come from
  `prost-types`.
- Identifiers are sanitised exactly like prost does (Rust keywords become `r#type`, etc.).
- `PACKAGES` lists every generated protobuf package (`["catalog.v1", "common.v1", "greeter.v1"]`).

## 3. Build pipeline (`build.rs`)

1. Recursively collect `proto/**/*.proto` (sorted, `cargo:rerun-if-changed` emitted).
2. Compile with `protox::compile` into a `FileDescriptorSet`.
3. Write `$OUT_DIR/descriptor_set.bin` — re-exported as `FILE_DESCRIPTOR_SET` for gRPC
   reflection and used by the conformance tests (`prost-reflect`).
4. Run `tonic_prost_build::configure().build_server(true).build_client(true).compile_fds(fds)`.
5. Generate `$OUT_DIR/_generated.rs`: one nested `pub mod` tree per protobuf package
   (`catalog.v1` → `pub mod catalog { pub mod v1 { .. } }`) plus `pub const PACKAGES`.
   Each leaf module carries `#![allow(..., reason = "generated protobuf bindings")]` so the
   lint policy stays strict for hand-written code.
6. Generate `$OUT_DIR/_conformance.rs`: the exhaustive test driver consumed by
   `tests/conformance.rs`.

The crate identifier used in generated paths is read from `CARGO_PKG_NAME`, so renaming the
package in `Cargo.toml` (`example-proto` → `<your>-proto`) needs no change in `build.rs`.
Any failure in `.proto` compilation or codegen fails the build with the offending name.

## 4. Changing protos

Run from the proto repository root (`make check` runs the Cargo steps):

```
# 1. edit/add files under proto/<pkg>/v<N>/
# 2. lint the schema (buf.yaml: STANDARD lint + FILE breaking rules)
buf lint
buf breaking --against '.git#branch=main'   # make breaking
# 3. regenerate + verify everything
cargo test
# 4. lint/format/doc the Rust code
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
# 5. run the server/client smoke test and supply-chain checks
bash scripts/smoke-test.sh
cargo deny check
```

The conformance suite picks up new packages, messages, services and RPCs automatically —
there are no hand-maintained lists to update. A new package appears in `PACKAGES` and the
`packages_match_descriptor_set` test enforces the correspondence.

Compatibility rules (enforced by review and, once `main` has history, by
`buf breaking --against '.git#branch=main'`):

- Never renumber or reuse field numbers; reserve removed fields/numbers.
- Breaking schema changes ship in a new package version (`catalog.v2`) instead of mutating
  `catalog.v1`; both versions can live side by side in `proto/`.
- Keep RPC request/response message names `<RpcName>Request` / `<RpcName>Response` and
  unique per RPC (buf `STANDARD` rules).

Consumers in a sibling workspace pick up the change automatically through the path
dependency; run `cargo test --workspace` there to verify services still compile.

## 5. Testing standard

`tests/conformance.rs` plus the generated `_conformance.rs` must always pass:

1. **Every message** (all 21 in the example schema, nested messages included, synthetic map
   entries excluded): `prost-reflect` builds a descriptor-driven sample with every field
   populated (recursively, depth-limited for self-referential types). The sample is encoded
   to wire bytes, decoded into the generated Rust type, re-encoded, and decoded again as a
   dynamic message; the two dynamic messages must be equal. This proves field numbers,
   wire types, enum values, maps, repeated fields, oneofs and nested messages agree with
   the `.proto`. Default values must encode to zero bytes and decode back to `Default`.
2. **Every RPC** (all 7 in the example schema across 2 services — unary,
   server-streaming, client-streaming and bidirectional-streaming): a generated stub
   server is started on an ephemeral `127.0.0.1:0` port and called through the generated
   tonic client. This proves module paths, trait/method signatures, route names and
   streaming types line up end to end. All four RPC shapes are supported by the generated
   stub server and client calls, so new RPCs of any shape are covered automatically.
3. **Targeted wire tests** for behaviour worth naming explicitly: golden proto3 bytes
   (`common.v1.PageRequest`), nested message modules (`greeter.v1.Greeting.Translation`),
   map, enum and well-known types (`catalog.v1.Product`), exported client/server paths,
   and the exported `FILE_DESCRIPTOR_SET`.
4. **Fixture counts** (`MESSAGE_COUNT`, `SERVICE_COUNT`, `RPC_COUNT` in generated output)
   are recomputed from the descriptor set in a test, so generator drift is caught, plus a
   minimum-size check so the example schema cannot silently shrink.
5. **Canonical proto3 JSON** (`tests/protojson.rs`): a generated message round-trips
   through `DynamicMessage` (built from `FILE_DESCRIPTOR_SET`) and `serde_json`,
   pinning lowerCamelCase names, int64-as-string, enum names, RFC 3339 timestamps and
   string map keys.
6. **End-to-end smoke test** (`scripts/smoke-test.sh`): `examples/server.rs` serves both
   services plus gRPC health checking and server reflection (v1); `examples/client.rs`
   calls all 7 RPCs, checks health for both services and queries reflection
   (`ListServices` + `FileContainingSymbol`). CI runs the script on every push.
7. **Benchmarks** (`benches/roundtrip.rs`, criterion): encode/decode hot paths of
   `catalog.v1.Product` and `common.v1.PageRequest`; run with `make bench`.

## 6. Deliberate decisions

- **Versioned packages and buf `STANDARD`.** `catalog.v1` / `greeter.v1` / `common.v1`
  make breaking evolutions additive (`v2` packages side by side) and keep the schema
  compatible with `buf lint`, `buf breaking` and protobuf style guides. That is why each
  RPC has its own `<RpcName>Request` / `<RpcName>Response` message.
- **No generated client wrapper per service.** Service discovery, timeouts and connection
  pooling are application concerns: keep an explicit client handle injected into services
  and put connection helpers in the service SDK, not in generated code.
- **No JSON/serde derives on generated messages by default.** Proto3 JSON mapping differs
  from language-native JSON encoders (field names vs. camelCase, int64 as string,
  well-known types), and deriving `serde` directly on prost messages runs into
  well-known-type support in `prost-types`. Instead, `tests/protojson.rs` documents and
  pins the canonical proto3 JSON recipe: encode the generated message, decode it into a
  `prost-reflect` `DynamicMessage` using `FILE_DESCRIPTOR_SET`, then use `serde_json`.
  An HTTP API layer gets the standard JSON mapping without changing the wire contract or
  the generated code.
- **Health checking and reflection live in the examples, not the library.** The crate
  only exports bindings and `FILE_DESCRIPTOR_SET`; `examples/server.rs` shows the
  standard wiring (`tonic-health` + `tonic-reflection` over the exported descriptor set).
- **No generated-code compile check binary.** The conformance suite is the compile check.

## 7. Using the crate / starting a new project

Add the repo as a dependency (path for a local sibling checkout, git for CI/other
machines):

```toml
# workspace root Cargo.toml
[workspace.dependencies]
example-proto = { path = "../rust-proto-template" }
# or: example-proto = { git = "https://github.com/<your-org>/<your-proto-repo>.git", tag = "v0.1.0" }
```

```toml
# any member crate
[dependencies]
example-proto.workspace = true
```

The dependency's `build.rs` runs automatically and regenerates the bindings from `proto/`.

To start a new project from this template:

1. Run `./scripts/fill-template.sh <crate-name> [repo-name]` — or generate with
   `cargo generate --git <repo> --name <crate-name> --allow-commands`, whose post hook
   (`cargo-generate.toml` → `scripts/cargo-generate-post.rhai`) runs the same script.
   Manual alternative: rename `example-proto` in `Cargo.toml` and replace `example_proto`
   and `rust-proto-template` across the repository. `build.rs` picks up the new crate
   identifier from `CARGO_PKG_NAME` automatically.
2. Replace `proto/` with your schema (keep `proto/<pkg>/v<N>/` directory layout and
   versioned packages; adjust `buf.yaml` module path if needed).
3. Update the counts in `README.md` / this file after `cargo test` reports the new
   `MESSAGE_COUNT` / `SERVICE_COUNT` / `RPC_COUNT` (the generated fixture lives in
   `target/debug/build/<crate>-*/out/_conformance.rs`).
4. Update `README.md`, `CHANGELOG.md`, the license holder in `LICENSE`, the CI badge URL
   and the discussions link in `.github/ISSUE_TEMPLATE/config.yml`.
5. Run `make check` and `make audit`.

`.github/workflows/ci.yml` is the reference CI gate: fmt, clippy, tests, docs, smoke test,
package, MSRV 1.85, cross-platform (macOS/Windows), `buf lint`, `buf breaking`,
`cargo deny check`, `typos`, a `template-rename` job that runs `fill-template.sh` on a
clean archive and tests the renamed crate, and a `template-cargo-generate` job that
generates a project with `cargo generate` and runs its tests. `docs.yml` publishes rustdoc to GitHub Pages;
`release.yml` builds the package and creates a GitHub release on `v*` tags. `cargo package` verifies the crate can be
packaged and built from its tarball. See `docs/publishing.md` for the repository/launch
checklist.
