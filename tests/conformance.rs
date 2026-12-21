//! Conformance tests for the generated `example-proto` crate.
//!
//! The generated `_conformance.rs` fixture drives two exhaustive checks:
//!
//! * every message generated from `proto/` is decoded from, and re-encoded to,
//!   the wire format produced by `prost-reflect` from the same descriptor set;
//! * every RPC of every service — unary, server-streaming, client-streaming and
//!   bidirectional — is invoked end-to-end over a real loopback tonic server
//!   and client.
//!
//! The remaining tests pin specific wire-level behaviour (golden bytes, nested
//! messages, maps, well-known types) so regressions fail with a readable name.

use std::collections::HashMap;
use std::fmt::Debug;

use example_proto::PACKAGES;
use prost::Message as _;
use prost_reflect::bytes::Bytes;
use prost_reflect::{
    DescriptorPool, DynamicMessage, FieldDescriptor, Kind, MapKey, MessageDescriptor, Value,
};

mod generated {
    #![allow(
        clippy::too_many_lines,
        reason = "generated fixtures are straight-line so failures name the exact message or RPC"
    )]
    include!(concat!(env!("OUT_DIR"), "/_conformance.rs"));
}

/// Nesting depth beyond which [`sample_message`] stops populating message fields.
const MAX_SAMPLE_DEPTH: u32 = 2;

fn descriptor_pool() -> DescriptorPool {
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/descriptor_set.bin"));
    DescriptorPool::decode(bytes.as_slice()).expect("embedded descriptor set must be valid")
}

/// Counts messages recursively, skipping synthetic map-entry descriptors
/// (prost does not emit Rust structs for those).
fn count_messages(desc: &MessageDescriptor) -> usize {
    if desc.is_map_entry() {
        return 0;
    }
    1 + desc
        .child_messages()
        .map(|child| count_messages(&child))
        .sum::<usize>()
}

// ---------------------------------------------------------------------------
// Descriptor-driven sample generation
// ---------------------------------------------------------------------------

fn sample_message(desc: &MessageDescriptor, depth: u32) -> DynamicMessage {
    let mut message = DynamicMessage::new(desc.clone());
    for field in desc.fields() {
        if field.is_map() {
            if depth >= MAX_SAMPLE_DEPTH {
                continue;
            }
            let Kind::Message(entry) = field.kind() else {
                panic!(
                    "{}: map field {} has no entry message",
                    desc.full_name(),
                    field.name()
                );
            };
            let key_desc = entry.map_entry_key_field();
            let value_desc = entry.map_entry_value_field();
            let Some(value) = sample_value(&value_desc, depth) else {
                continue;
            };
            let mut map = HashMap::new();
            map.insert(sample_map_key(key_desc.number(), &key_desc.kind()), value);
            set_field(&mut message, &field, Value::Map(map));
        } else if field.is_list() {
            if let Some(value) = sample_value(&field, depth) {
                set_field(&mut message, &field, Value::List(vec![value]));
            }
        } else if let Some(value) = sample_value(&field, depth) {
            set_field(&mut message, &field, value);
        }
    }
    message
}

fn sample_value(field: &FieldDescriptor, depth: u32) -> Option<Value> {
    match field.kind() {
        Kind::Message(desc) => {
            if depth >= MAX_SAMPLE_DEPTH {
                None
            } else {
                Some(Value::Message(sample_message(&desc, depth + 1)))
            }
        }
        kind => Some(sample_scalar(field.number(), &kind)),
    }
}

fn sample_scalar(field_number: u32, kind: &Kind) -> Value {
    match kind {
        Kind::Double => Value::F64(f64::from(field_number) + 2.25),
        Kind::Float => Value::F32(1.5),
        Kind::Int32 | Kind::Sint32 | Kind::Sfixed32 => {
            Value::I32(i32::try_from(field_number + 10).expect("field number fits in i32"))
        }
        Kind::Int64 | Kind::Sint64 | Kind::Sfixed64 => {
            Value::I64(i64::from(field_number) + 1_000_000)
        }
        Kind::Uint32 | Kind::Fixed32 => Value::U32(field_number + 20),
        Kind::Uint64 | Kind::Fixed64 => Value::U64(u64::from(field_number) + 2_000_000),
        Kind::Bool => Value::Bool(true),
        Kind::String => Value::String(format!("sample_{field_number}")),
        Kind::Bytes => Value::Bytes(Bytes::from(vec![
            1,
            2,
            u8::try_from(field_number % 251).expect("value is below 251"),
        ])),
        Kind::Enum(desc) => {
            let mut values = desc.values();
            let value = values
                .find(|v| v.number() != 0)
                .unwrap_or_else(|| desc.values().next().expect("enum has at least one value"));
            Value::EnumNumber(value.number())
        }
        Kind::Message(_) => panic!("message values are built recursively"),
    }
}

fn sample_map_key(field_number: u32, kind: &Kind) -> MapKey {
    match kind {
        Kind::Bool => MapKey::Bool(true),
        Kind::Int32 | Kind::Sint32 | Kind::Sfixed32 => {
            MapKey::I32(i32::try_from(field_number + 10).expect("field number fits in i32"))
        }
        Kind::Int64 | Kind::Sint64 | Kind::Sfixed64 => MapKey::I64(i64::from(field_number) + 100),
        Kind::Uint32 | Kind::Fixed32 => MapKey::U32(field_number + 20),
        Kind::Uint64 | Kind::Fixed64 => MapKey::U64(u64::from(field_number) + 200),
        Kind::String => MapKey::String(format!("key_{field_number}")),
        other => panic!("invalid map key kind: {other:?}"),
    }
}

fn set_field(message: &mut DynamicMessage, field: &FieldDescriptor, value: Value) {
    message.try_set_field(field, value).unwrap_or_else(|err| {
        panic!("cannot populate field {}: {err:?}", field.full_name());
    });
}

// ---------------------------------------------------------------------------
// Exhaustive generated checks
// ---------------------------------------------------------------------------

/// Decodes descriptor-generated wire bytes into `T` and re-encodes them, then
/// compares the result with the original dynamic message. Any mismatch means
/// the generated Rust type disagrees with the `.proto` definition.
fn check_message<T>(fq_name: &str, pool: &DescriptorPool)
where
    T: prost::Message + Default + PartialEq + Debug,
{
    let desc = pool
        .get_message_by_name(fq_name)
        .unwrap_or_else(|| panic!("{fq_name}: missing from descriptor pool"));

    let default_bytes = T::default().encode_to_vec();
    assert!(
        default_bytes.is_empty(),
        "{fq_name}: a proto3 message with default fields must encode to zero bytes"
    );
    let decoded_default = T::decode(default_bytes.as_slice())
        .unwrap_or_else(|err| panic!("{fq_name}: empty message failed to decode: {err}"));
    assert_eq!(
        decoded_default,
        T::default(),
        "{fq_name}: decoding empty bytes must yield the default value"
    );

    let sample = sample_message(&desc, 0);
    let wire = sample.encode_to_vec();
    let decoded = T::decode(wire.as_slice())
        .unwrap_or_else(|err| panic!("{fq_name}: prost failed to decode sample bytes: {err}"));
    let reencoded = decoded.encode_to_vec();
    let roundtripped = DynamicMessage::decode(desc, reencoded.as_slice()).unwrap_or_else(|err| {
        panic!("{fq_name}: dynamic decode of re-encoded bytes failed: {err}")
    });
    assert_eq!(
        roundtripped, sample,
        "{fq_name}: generated Rust type is not wire-compatible with its descriptor"
    );
}

/// Placeholder type used only to name the generated server structs in tests.
#[derive(Debug)]
struct StubServer;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn generated_packages_match_descriptor_set() {
    let pool = descriptor_pool();
    let mut expected: Vec<String> = pool
        .files()
        .map(|file| file.package_name().to_owned())
        .filter(|pkg| !pkg.is_empty() && !pkg.starts_with("google."))
        .collect();
    expected.sort_unstable();
    expected.dedup();

    let mut actual: Vec<String> = PACKAGES.iter().map(|pkg| (*pkg).to_owned()).collect();
    actual.sort_unstable();

    assert_eq!(
        actual, expected,
        "PACKAGES must list every non-google protobuf package exactly once"
    );
    assert!(
        PACKAGES.contains(&"common.v1")
            && PACKAGES.contains(&"greeter.v1")
            && PACKAGES.contains(&"catalog.v1"),
        "example packages must be generated: {PACKAGES:?}"
    );
}

#[test]
fn exported_descriptor_set_matches_generated_bindings() {
    let pool = DescriptorPool::decode(example_proto::FILE_DESCRIPTOR_SET)
        .expect("exported FILE_DESCRIPTOR_SET must be a valid descriptor set");

    assert!(
        !example_proto::FILE_DESCRIPTOR_SET.is_empty(),
        "FILE_DESCRIPTOR_SET must not be empty"
    );
    assert_eq!(
        pool.services().count(),
        generated::SERVICE_COUNT,
        "FILE_DESCRIPTOR_SET must contain every generated service"
    );
    assert!(
        pool.get_message_by_name("catalog.v1.Product").is_some(),
        "FILE_DESCRIPTOR_SET must expose messages for gRPC reflection"
    );
}

#[test]
fn fixture_counts_match_descriptor_set() {
    let pool = descriptor_pool();

    let mut message_count = 0usize;
    let mut service_count = 0usize;
    let mut rpc_count = 0usize;
    let files: Vec<_> = pool
        .files()
        .filter(|file| !file.package_name().starts_with("google."))
        .collect();
    for file in &files {
        for message in file.messages() {
            message_count += count_messages(&message);
        }
        for service in file.services() {
            service_count += 1;
            rpc_count += service.methods().len();
        }
    }

    assert_eq!(
        generated::MESSAGE_COUNT,
        message_count,
        "generated message fixture count drifted"
    );
    assert_eq!(
        generated::SERVICE_COUNT,
        service_count,
        "generated service fixture count drifted"
    );
    assert_eq!(
        generated::RPC_COUNT,
        rpc_count,
        "generated RPC fixture count drifted"
    );

    // Guard against the example schema accidentally shrinking to nothing.
    let minimums = (message_count >= 21, service_count >= 2, rpc_count >= 7);
    assert!(
        minimums == (true, true, true),
        "example schema must exercise messages, services and RPCs: got {message_count} messages, {service_count} services, {rpc_count} RPCs"
    );
}

#[test]
fn every_message_roundtrips_through_wire_format() {
    let pool = descriptor_pool();
    generated::check_all_messages(&pool);
}

#[tokio::test]
async fn every_rpc_roundtrips_over_loopback_grpc() {
    generated::check_all_services()
        .await
        .expect("every generated RPC must work against its loopback stub server");
}

#[test]
fn golden_wire_bytes_match_proto3_encoding() {
    use example_proto::common::v1::PageRequest;

    let message = PageRequest {
        page: 2,
        page_size: 25,
    };
    let bytes = message.encode_to_vec();

    // field 1 (int32): tag 0x08, value 2
    // field 2 (int32): tag 0x10, value 25 (0x19)
    assert_eq!(
        bytes, b"\x08\x02\x10\x19",
        "wire bytes must follow proto3 encoding"
    );

    let decoded = PageRequest::decode(bytes.as_slice()).expect("golden bytes must decode");
    assert_eq!(decoded, message, "decoded message must equal the original");
}

#[test]
fn nested_message_types_roundtrip_in_parent_module() {
    use example_proto::greeter::v1::{Greeting, Priority, greeting::Translation};

    let greeting = Greeting {
        id: "g-1".to_owned(),
        message: "Hello".to_owned(),
        author: "Ada".to_owned(),
        tags: vec!["welcome".to_owned()],
        metadata: HashMap::from([("locale".to_owned(), "en".to_owned())]),
        created_at: None,
        extra: None,
        priority: Priority::Normal.into(),
        translation: Some(Translation {
            language: "en".to_owned(),
            text: "Hello".to_owned(),
        }),
    };
    let decoded = Greeting::decode(greeting.encode_to_vec().as_slice())
        .expect("nested message bytes must decode");
    assert_eq!(
        decoded, greeting,
        "nested message must survive a wire round-trip"
    );
}

#[test]
fn map_enum_and_well_known_types_roundtrip() {
    use std::collections::BTreeMap;

    use example_proto::catalog::v1::{Category, Product, product::Variant};
    use prost_types::value::Kind as StructValueKind;
    use prost_types::{Struct, Timestamp, Value as StructValue};

    let mut extra_fields = BTreeMap::new();
    extra_fields.insert(
        "featured".to_owned(),
        StructValue {
            kind: Some(StructValueKind::BoolValue(true)),
        },
    );

    let product = Product {
        id: "p-1".to_owned(),
        name: "Widget".to_owned(),
        description: "A template product".to_owned(),
        price: 19.99,
        stock: 42,
        active: true,
        tags: vec!["new".to_owned()],
        attributes: HashMap::from([("color".to_owned(), "black".to_owned())]),
        category: Category::Electronics.into(),
        created_at: Some(Timestamp {
            seconds: 1_700_000_000,
            nanos: 500,
        }),
        extra: Some(Struct {
            fields: extra_fields,
        }),
        variants: vec![Variant {
            sku: "SKU-1".to_owned(),
            label: "Large".to_owned(),
            price_delta: 2.5,
        }],
    };
    let decoded =
        Product::decode(product.encode_to_vec().as_slice()).expect("product bytes must decode");
    assert_eq!(
        decoded, product,
        "map, enum, nested message and well-known types must survive a wire round-trip"
    );

    let category = Category::try_from(decoded.category).expect("category is a known enum value");
    assert_eq!(
        category,
        Category::Electronics,
        "enum field must decode to the same variant"
    );
}

#[test]
fn service_client_and_server_types_are_exported_under_expected_modules() {
    use example_proto::catalog::v1::{catalog_service_client, catalog_service_server};
    use example_proto::greeter::v1::{greeter_service_client, greeter_service_server};

    // Compile-time proof that clients, servers and traits exist at the
    // documented paths. The loopback test exercises them at runtime.
    let _ = std::any::type_name::<
        greeter_service_client::GreeterServiceClient<tonic::transport::Channel>,
    >();
    let _ = std::any::type_name::<greeter_service_server::GreeterServiceServer<StubServer>>();
    let _ = std::any::type_name::<
        catalog_service_client::CatalogServiceClient<tonic::transport::Channel>,
    >();
    let _ = std::any::type_name::<catalog_service_server::CatalogServiceServer<StubServer>>();
}
