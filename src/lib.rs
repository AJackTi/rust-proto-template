//! Example protobuf messages and tonic gRPC clients/servers generated from
//! `proto/`.
//!
//! This repository is a reusable template for a standalone Rust protobuf/gRPC
//! package: the `.proto` files in `proto/` are compiled at build time by
//! [`build.rs`](../build.rs) (using `protox`, so no `protoc` binary is needed)
//! and the generated code is included below. Do not edit generated output by
//! hand — change the `.proto` files and rebuild.
//!
//! Consume it from a sibling workspace as a path dependency (or a git
//! dependency for CI):
//!
//! ```toml
//! [dependencies]
//! example-proto = { path = "../rust-proto-template" }
//! ```
//!
//! # Layout
//!
//! Each protobuf package becomes a nested Rust module, mirroring its dotted
//! name (`catalog.v1` -> `example_proto::catalog::v1`):
//!
//! ```
//! use example_proto::greeter::v1::{greeter_service_client::GreeterServiceClient, SayHelloRequest};
//! use example_proto::catalog::v1::catalog_service_client::CatalogServiceClient;
//! ```
//!
//! Google packages such as `google.protobuf` are well-known types and are
//! provided by [`prost_types`] instead of being re-exported here. The example
//! schema in `proto/` (`common.v1`, `greeter.v1`, `catalog.v1`) demonstrates
//! versioned packages, cross-package imports, nested messages, enums, maps,
//! well-known types and all four RPC shapes (unary, server-streaming,
//! client-streaming, bidirectional-streaming). See `docs/proto-standard.md` for
//! the full conventions and testing standard.

#![forbid(unsafe_code)]

include!(concat!(env!("OUT_DIR"), "/_generated.rs"));

/// Encoded `FileDescriptorSet` for every `.proto` compiled into this crate.
///
/// Feed it to `tonic-reflection` (or any `prost-reflect` consumer) to serve
/// gRPC server reflection; it is the same descriptor set the conformance tests
/// are checked against.
pub const FILE_DESCRIPTOR_SET: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/descriptor_set.bin"));

/// Same well-known types re-exported for convenience (`Timestamp`, `Struct`, ...).
pub use prost_types;
