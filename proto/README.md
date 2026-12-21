# Example `.proto` schema

These files are **template examples** — replace them with your own schema. They exist to
show the conventions the build expects and to exercise every codegen/test feature.

Layout follows `buf lint`'s `STANDARD` rules: versioned packages (`<name>.v<major>`) stored
in directories that mirror the package name (`proto/<name>/v<major>/*.proto`).

| Package | Directory | Shows |
|---|---|---|
| `common.v1` | `common/v1/` | shared messages imported across packages (`RequestHeader`, pagination) |
| `greeter.v1` | `greeter/v1/` | `service` with unary, server-streaming, client-streaming and bidirectional-streaming RPCs; nested message, enum, `map`, `Timestamp`, `Struct` |
| `catalog.v1` | `catalog/v1/` | second service, repeated messages, enums, nested `Variant` message, server-streaming RPC |

Conventions:

- Packages are versioned: `<name>.v<major>` (e.g. `catalog.v1`); add a new `v2` package for
  breaking changes instead of mutating `v1`.
- Each RPC has its own `<RpcName>Request` / `<RpcName>Response` messages, unique to that RPC.
- Enum values are prefixed with the enum name (`CATEGORY_BOOKS`, `PRIORITY_LOW`) and have a
  zero `_UNSPECIFIED` value.
- Imports are relative to this directory (`import "common/v1/header.proto";`).
- `google.protobuf.*` well-known types are mapped to `prost_types` automatically.
- Field numbers, package names, service names and RPC names define the wire contract;
  Rust naming is derived with prost/tonic conventions (`catalog.v1` →
  `example_proto::catalog::v1`).

After adding or changing a `.proto`, run `buf lint` and `cargo test` — the conformance
suite regenerates and discovers new messages, services and RPCs automatically.
