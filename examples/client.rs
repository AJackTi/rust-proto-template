//! Runnable client that exercises every RPC of the example schema, plus gRPC
//! health checking and server reflection.
//!
//! Start the server example first, then run this client:
//!
//! ```bash
//! cargo run --example server
//! cargo run --example client
//! ```
//!
//! Set `SERVER_URL` to target another address (default `http://127.0.0.1:50051`).

use std::error::Error;
use std::time::Duration;

use example_proto::catalog::v1::catalog_service_client::CatalogServiceClient;
use example_proto::catalog::v1::{
    Category, GetProductRequest, ListProductsRequest, WatchProductsRequest,
};
use example_proto::common::v1::{PageRequest, RequestHeader};
use example_proto::greeter::v1::greeter_service_client::GreeterServiceClient;
use example_proto::greeter::v1::{
    ChatGreetingsRequest, CollectGreetingsRequest, SayHelloRequest, StreamGreetingsRequest,
};
use tokio_stream::iter;
use tonic::transport::{Channel, Endpoint};
use tonic_health::pb::HealthCheckRequest;
use tonic_health::pb::health_check_response::ServingStatus;
use tonic_health::pb::health_client::HealthClient;
use tonic_reflection::pb::v1::ServerReflectionRequest;
use tonic_reflection::pb::v1::server_reflection_client::ServerReflectionClient;
use tonic_reflection::pb::v1::server_reflection_request::MessageRequest as ReflectionRequest;
use tonic_reflection::pb::v1::server_reflection_response::MessageResponse as ReflectionResponse;

/// Default server address; override with the `SERVER_URL` environment variable.
const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:50051";
/// Number of connection attempts before giving up.
const CONNECT_ATTEMPTS: usize = 50;
/// Delay between connection attempts.
const CONNECT_RETRY_DELAY: Duration = Duration::from_millis(100);

async fn connect_channel(url: &str) -> Result<Channel, Box<dyn Error + Send + Sync>> {
    let endpoint = Endpoint::from_shared(url.to_owned())?;
    let mut last_error = None;
    for _ in 0..CONNECT_ATTEMPTS {
        match endpoint.clone().connect().await {
            Ok(channel) => return Ok(channel),
            Err(error) => {
                last_error = Some(error);
                tokio::time::sleep(CONNECT_RETRY_DELAY).await;
            }
        }
    }
    Err(format!("could not connect to {url}: {last_error:?}").into())
}

async fn check_greeter(channel: &Channel) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut client = GreeterServiceClient::new(channel.clone());

    // Unary RPC.
    let response = client
        .say_hello(SayHelloRequest {
            header: Some(RequestHeader {
                request_id: "example-1".to_owned(),
                trace_id: String::new(),
            }),
            name: "Rust".to_owned(),
            language: "en".to_owned(),
        })
        .await?
        .into_inner();
    let greeting = response
        .greeting
        .ok_or("SayHello response has no greeting")?;
    assert_eq!(
        greeting.message, "Hello, Rust!",
        "SayHello returned an unexpected greeting"
    );

    // Server-streaming RPC.
    let mut stream = client
        .stream_greetings(StreamGreetingsRequest {
            header: None,
            name: "Rust".to_owned(),
            count: 3,
        })
        .await?
        .into_inner();
    let mut streamed = 0_usize;
    while let Some(item) = stream.message().await? {
        assert!(
            item.greeting.is_some(),
            "StreamGreetings item has no greeting"
        );
        streamed += 1;
    }
    assert_eq!(streamed, 3, "StreamGreetings should yield count messages");

    // Client-streaming RPC.
    let requests = vec![
        CollectGreetingsRequest {
            header: None,
            name: "Ada".to_owned(),
            language: "en".to_owned(),
        },
        CollectGreetingsRequest {
            header: None,
            name: "Linus".to_owned(),
            language: "en".to_owned(),
        },
    ];
    let response = client.collect_greetings(iter(requests)).await?.into_inner();
    let greeting = response
        .greeting
        .ok_or("CollectGreetings response has no greeting")?;
    assert_eq!(
        greeting.message, "Collected 2 greeting(s) from Ada, Linus",
        "CollectGreetings returned an unexpected summary"
    );

    // Bidirectional-streaming RPC.
    let requests = vec![
        ChatGreetingsRequest {
            header: None,
            name: "Grace".to_owned(),
            language: "en".to_owned(),
        },
        ChatGreetingsRequest {
            header: None,
            name: "Alan".to_owned(),
            language: "en".to_owned(),
        },
    ];
    let mut stream = client.chat_greetings(iter(requests)).await?.into_inner();
    let mut replies = Vec::new();
    while let Some(item) = stream.message().await? {
        let greeting = item.greeting.ok_or("ChatGreetings item has no greeting")?;
        replies.push(greeting.message);
    }
    assert_eq!(
        replies,
        vec!["Hello, Grace!".to_owned(), "Hello, Alan!".to_owned()],
        "ChatGreetings returned unexpected replies"
    );

    tracing::info!("GreeterService: unary, server, client and bidirectional RPCs passed");
    Ok(())
}

async fn check_catalog(channel: &Channel) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut client = CatalogServiceClient::new(channel.clone());

    let response = client
        .get_product(GetProductRequest {
            header: None,
            id: "p-7".to_owned(),
        })
        .await?
        .into_inner();
    let product = response
        .product
        .ok_or("GetProduct response has no product")?;
    assert_eq!(product.id, "p-7", "GetProduct returned the wrong product");

    let response = client
        .list_products(ListProductsRequest {
            header: None,
            page: Some(PageRequest {
                page: 2,
                page_size: 5,
            }),
            category: Category::Books.into(),
            query: String::new(),
        })
        .await?
        .into_inner();
    let page = response.page.ok_or("ListProducts response has no page")?;
    assert_eq!(
        response.products.len(),
        2,
        "ListProducts should return the sample products"
    );
    assert_eq!(
        (page.total, page.page, page.page_size),
        (2, 2, 5),
        "ListProducts echoed the wrong page"
    );

    let mut stream = client
        .watch_products(WatchProductsRequest {
            header: None,
            category: Category::Electronics.into(),
        })
        .await?
        .into_inner();
    let mut updates = 0_usize;
    while let Some(item) = stream.message().await? {
        let product = item.product.ok_or("WatchProducts item has no product")?;
        assert_eq!(
            product.category,
            i32::from(Category::Electronics),
            "WatchProducts returned a product from another category"
        );
        updates += 1;
    }
    assert_eq!(
        updates, 2,
        "WatchProducts should stream two sample products"
    );

    tracing::info!("CatalogService: unary and server-streaming RPCs passed");
    Ok(())
}

async fn check_health(channel: &Channel) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut client = HealthClient::new(channel.clone());
    let serving = i32::from(ServingStatus::Serving);
    for service in ["greeter.v1.GreeterService", "catalog.v1.CatalogService"] {
        let status = client
            .check(HealthCheckRequest {
                service: service.to_owned(),
            })
            .await?
            .into_inner()
            .status;
        assert_eq!(
            status, serving,
            "health status for {service} should be SERVING"
        );
    }
    tracing::info!("gRPC health checking passed");
    Ok(())
}

async fn check_reflection(channel: &Channel) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut client = ServerReflectionClient::new(channel.clone());
    let requests = vec![
        ServerReflectionRequest {
            host: String::new(),
            message_request: Some(ReflectionRequest::ListServices(String::new())),
        },
        ServerReflectionRequest {
            host: String::new(),
            message_request: Some(ReflectionRequest::FileContainingSymbol(
                "greeter.v1.GreeterService".to_owned(),
            )),
        },
    ];
    let mut responses = client
        .server_reflection_info(iter(requests))
        .await?
        .into_inner();

    let first = responses
        .message()
        .await?
        .ok_or("reflection stream ended before the list_services response")?;
    match first.message_response {
        Some(ReflectionResponse::ListServicesResponse(list)) => {
            let names: Vec<String> = list
                .service
                .into_iter()
                .map(|service| service.name)
                .collect();
            assert!(
                names.iter().any(|name| name == "greeter.v1.GreeterService"),
                "reflection should list greeter.v1.GreeterService: {names:?}"
            );
            assert!(
                names.iter().any(|name| name == "catalog.v1.CatalogService"),
                "reflection should list catalog.v1.CatalogService: {names:?}"
            );
            tracing::info!(services = ?names, "reflection list_services passed");
        }
        other => return Err(format!("unexpected list_services response: {other:?}").into()),
    }

    let second = responses
        .message()
        .await?
        .ok_or("reflection stream ended before the file_containing_symbol response")?;
    match second.message_response {
        Some(ReflectionResponse::FileDescriptorResponse(files)) => {
            assert!(
                !files.file_descriptor_proto.is_empty(),
                "reflection should return descriptor bytes"
            );
            tracing::info!(
                files = files.file_descriptor_proto.len(),
                "reflection file_containing_symbol passed"
            );
        }
        other => {
            return Err(format!("unexpected file_containing_symbol response: {other:?}").into());
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let url = std::env::var("SERVER_URL").unwrap_or_else(|_| DEFAULT_SERVER_URL.to_owned());
    let channel = connect_channel(&url).await?;
    tracing::info!(%url, "connected to gRPC server");

    check_greeter(&channel).await?;
    check_catalog(&channel).await?;
    check_health(&channel).await?;
    check_reflection(&channel).await?;

    tracing::info!("all example client checks passed");
    Ok(())
}
