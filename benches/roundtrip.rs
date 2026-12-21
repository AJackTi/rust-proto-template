//! Micro-benchmarks for the generated protobuf encode/decode paths.
//!
//! Run with `cargo bench` (or `make bench`). The numbers describe the generated
//! `prost` code on your machine; they are not a performance target of the
//! template itself.

use std::collections::{BTreeMap, HashMap};
use std::hint::black_box;

use criterion::Criterion;
use example_proto::catalog::v1::{Category, Product, product::Variant};
use example_proto::common::v1::PageRequest;
use example_proto::prost_types::value::Kind as StructValueKind;
use example_proto::prost_types::{Struct, Timestamp, Value as StructValue};
use prost::Message as _;

fn sample_product() -> Product {
    let mut extra_fields = BTreeMap::new();
    extra_fields.insert(
        "featured".to_owned(),
        StructValue {
            kind: Some(StructValueKind::BoolValue(true)),
        },
    );

    Product {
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
            nanos: 0,
        }),
        extra: Some(Struct {
            fields: extra_fields,
        }),
        variants: vec![Variant {
            sku: "SKU-1".to_owned(),
            label: "Large".to_owned(),
            price_delta: 2.5,
        }],
    }
}

fn bench_protobuf(c: &mut Criterion) {
    let product = sample_product();
    let product_bytes = product.encode_to_vec();
    let page = PageRequest {
        page: 2,
        page_size: 25,
    };
    let page_bytes = page.encode_to_vec();

    let mut group = c.benchmark_group("protobuf");
    group.bench_function("encode catalog.v1.Product", |b| {
        b.iter(|| black_box(black_box(&product).encode_to_vec()));
    });
    group.bench_function("decode catalog.v1.Product", |b| {
        b.iter(|| {
            Product::decode(black_box(product_bytes.as_slice())).expect("benchmark bytes are valid")
        });
    });
    group.bench_function("encode common.v1.PageRequest", |b| {
        b.iter(|| black_box(black_box(&page).encode_to_vec()));
    });
    group.bench_function("decode common.v1.PageRequest", |b| {
        b.iter(|| {
            PageRequest::decode(black_box(page_bytes.as_slice()))
                .expect("benchmark bytes are valid")
        });
    });
    group.finish();
}

fn main() {
    let mut criterion = Criterion::default().configure_from_args();
    bench_protobuf(&mut criterion);
    criterion.final_summary();
}
