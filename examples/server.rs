//! Runnable gRPC server for the example schema.
//!
//! Serves `GreeterService` and `CatalogService` together with gRPC health
//! checking and server reflection backed by `example_proto::FILE_DESCRIPTOR_SET`.
//!
//! ```bash
//! cargo run --example server
//! ```
//!
//! Set `BIND_ADDR` to listen on another address (default `127.0.0.1:50051`).

use std::collections::HashMap;
use std::error::Error;
use std::net::SocketAddr;

use example_proto::catalog::v1::catalog_service_server::{CatalogService, CatalogServiceServer};
use example_proto::catalog::v1::product::Variant;
use example_proto::catalog::v1::{
    Category, GetProductRequest, GetProductResponse, ListProductsRequest, ListProductsResponse,
    Product, WatchProductsRequest, WatchProductsResponse,
};
use example_proto::common::v1::{PageRequest, PageResponse};
use example_proto::greeter::v1::greeter_service_server::{GreeterService, GreeterServiceServer};
use example_proto::greeter::v1::greeting::Translation;
use example_proto::greeter::v1::{
    ChatGreetingsRequest, ChatGreetingsResponse, CollectGreetingsRequest, CollectGreetingsResponse,
    Greeting, Priority, SayHelloRequest, SayHelloResponse, StreamGreetingsRequest,
    StreamGreetingsResponse,
};
use example_proto::prost_types::Timestamp;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status, Streaming};

/// Default listen address; override with the `BIND_ADDR` environment variable.
const DEFAULT_BIND_ADDR: &str = "127.0.0.1:50051";
/// Fixed sample timestamp (2023-11-14T22:13:20Z) used by the demo responses.
const SAMPLE_TIMESTAMP_SECONDS: i64 = 1_700_000_000;
/// Upper bound on the number of messages produced by `StreamGreetings`.
const MAX_STREAM_GREETINGS: usize = 100;
/// Buffer size of the response channels used by streaming RPCs.
const STREAM_BUFFER: usize = 16;

/// Demo implementation of `greeter.v1.GreeterService`.
#[derive(Debug, Default)]
struct Greeter;

/// Demo implementation of `catalog.v1.CatalogService`.
#[derive(Debug, Default)]
struct Catalog;

fn sample_greeting(name: &str, message: String, language: &str) -> Greeting {
    Greeting {
        id: format!("greeting-{}", name.to_lowercase()),
        message,
        author: "example-proto".to_owned(),
        tags: vec!["template".to_owned(), "sample".to_owned()],
        metadata: HashMap::from([("language".to_owned(), language.to_owned())]),
        created_at: Some(Timestamp {
            seconds: SAMPLE_TIMESTAMP_SECONDS,
            nanos: 0,
        }),
        extra: None,
        priority: Priority::Normal.into(),
        translation: Some(Translation {
            language: language.to_owned(),
            text: format!("Translated for {name}"),
        }),
    }
}

#[tonic::async_trait]
impl GreeterService for Greeter {
    async fn say_hello(
        &self,
        request: Request<SayHelloRequest>,
    ) -> Result<Response<SayHelloResponse>, Status> {
        let request = request.into_inner();
        let language = if request.language.is_empty() {
            "en"
        } else {
            request.language.as_str()
        };
        let greeting =
            sample_greeting(&request.name, format!("Hello, {}!", request.name), language);
        Ok(Response::new(SayHelloResponse {
            greeting: Some(greeting),
        }))
    }

    type StreamGreetingsStream = ReceiverStream<Result<StreamGreetingsResponse, Status>>;

    async fn stream_greetings(
        &self,
        request: Request<StreamGreetingsRequest>,
    ) -> Result<Response<Self::StreamGreetingsStream>, Status> {
        let request = request.into_inner();
        let count = usize::try_from(request.count.max(0))
            .unwrap_or(0)
            .min(MAX_STREAM_GREETINGS);
        let (tx, rx) = mpsc::channel(STREAM_BUFFER);
        tokio::spawn(async move {
            for index in 0..count {
                let greeting = sample_greeting(
                    &request.name,
                    format!("Hello #{index}, {}!", request.name),
                    "en",
                );
                let item = StreamGreetingsResponse {
                    greeting: Some(greeting),
                };
                if tx.send(Ok(item)).await.is_err() {
                    break; // The client closed the stream early.
                }
            }
        });
        Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn collect_greetings(
        &self,
        request: Request<Streaming<CollectGreetingsRequest>>,
    ) -> Result<Response<CollectGreetingsResponse>, Status> {
        let mut stream = request.into_inner();
        let mut names = Vec::new();
        while let Some(item) = stream.message().await? {
            names.push(item.name);
        }
        let greeting = sample_greeting(
            "collected",
            format!(
                "Collected {} greeting(s) from {}",
                names.len(),
                names.join(", ")
            ),
            "en",
        );
        Ok(Response::new(CollectGreetingsResponse {
            greeting: Some(greeting),
        }))
    }

    type ChatGreetingsStream = ReceiverStream<Result<ChatGreetingsResponse, Status>>;

    async fn chat_greetings(
        &self,
        request: Request<Streaming<ChatGreetingsRequest>>,
    ) -> Result<Response<Self::ChatGreetingsStream>, Status> {
        let mut inbound = request.into_inner();
        let (tx, rx) = mpsc::channel(STREAM_BUFFER);
        tokio::spawn(async move {
            loop {
                match inbound.message().await {
                    Ok(Some(item)) => {
                        let language = if item.language.is_empty() {
                            "en"
                        } else {
                            item.language.as_str()
                        };
                        let greeting =
                            sample_greeting(&item.name, format!("Hello, {}!", item.name), language);
                        let response = ChatGreetingsResponse {
                            greeting: Some(greeting),
                        };
                        if tx.send(Ok(response)).await.is_err() {
                            break;
                        }
                    }
                    Ok(None) => break,
                    Err(status) => {
                        let _ = tx.send(Err(status)).await;
                        break;
                    }
                }
            }
        });
        Ok(Response::new(ReceiverStream::new(rx)))
    }
}

fn sample_product(id: &str, name: &str, category: Category, price: f64) -> Product {
    Product {
        id: id.to_owned(),
        name: name.to_owned(),
        description: format!("Sample product from the example schema: {name}"),
        price,
        stock: 42,
        active: true,
        tags: vec!["sample".to_owned()],
        attributes: HashMap::from([("currency".to_owned(), "USD".to_owned())]),
        category: category.into(),
        created_at: Some(Timestamp {
            seconds: SAMPLE_TIMESTAMP_SECONDS,
            nanos: 0,
        }),
        extra: None,
        variants: vec![Variant {
            sku: format!("{id}-large"),
            label: "Large".to_owned(),
            price_delta: 2.5,
        }],
    }
}

#[tonic::async_trait]
impl CatalogService for Catalog {
    async fn get_product(
        &self,
        request: Request<GetProductRequest>,
    ) -> Result<Response<GetProductResponse>, Status> {
        let request = request.into_inner();
        if request.id.is_empty() {
            return Err(Status::invalid_argument("id must not be empty"));
        }
        let product = sample_product(&request.id, "Template Widget", Category::Electronics, 19.99);
        Ok(Response::new(GetProductResponse {
            product: Some(product),
        }))
    }

    async fn list_products(
        &self,
        request: Request<ListProductsRequest>,
    ) -> Result<Response<ListProductsResponse>, Status> {
        let request = request.into_inner();
        let page = request.page.unwrap_or(PageRequest {
            page: 1,
            page_size: 20,
        });
        let products = vec![
            sample_product("p-1", "Template Widget", Category::Electronics, 19.99),
            sample_product("p-2", "Template Handbook", Category::Books, 29.5),
        ];
        Ok(Response::new(ListProductsResponse {
            products,
            page: Some(PageResponse {
                total: 2,
                page: page.page,
                page_size: page.page_size,
            }),
        }))
    }

    type WatchProductsStream = ReceiverStream<Result<WatchProductsResponse, Status>>;

    async fn watch_products(
        &self,
        request: Request<WatchProductsRequest>,
    ) -> Result<Response<Self::WatchProductsStream>, Status> {
        let category =
            Category::try_from(request.into_inner().category).unwrap_or(Category::Unspecified);
        let (tx, rx) = mpsc::channel(STREAM_BUFFER);
        tokio::spawn(async move {
            let items = [
                ("p-1", "Template Widget", 19.99),
                ("p-2", "Template Handbook", 29.5),
            ];
            for (id, name, price) in items {
                let response = WatchProductsResponse {
                    product: Some(sample_product(id, name, category, price)),
                };
                if tx.send(Ok(response)).await.is_err() {
                    break;
                }
            }
        });
        Ok(Response::new(ReceiverStream::new(rx)))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| DEFAULT_BIND_ADDR.to_owned());
    let addr: SocketAddr = bind_addr.parse()?;

    let (health_reporter, health_service) = tonic_health::server::health_reporter();
    health_reporter
        .set_serving::<GreeterServiceServer<Greeter>>()
        .await;
    health_reporter
        .set_serving::<CatalogServiceServer<Catalog>>()
        .await;

    let reflection_service = tonic_reflection::server::Builder::configure()
        .register_encoded_file_descriptor_set(example_proto::FILE_DESCRIPTOR_SET)
        .build_v1()?;

    tracing::info!(%addr, "gRPC server listening");
    tonic::transport::Server::builder()
        .add_service(health_service)
        .add_service(reflection_service)
        .add_service(GreeterServiceServer::new(Greeter))
        .add_service(CatalogServiceServer::new(Catalog))
        .serve(addr)
        .await?;
    Ok(())
}
