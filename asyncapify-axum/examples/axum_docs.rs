use asyncapify::{AsyncApi, ToSchema};

#[derive(serde::Serialize, ToSchema)]
struct OrderCreated {
    order_id: String,
    customer_id: String,
    total: i64,
}

#[asyncapify::channel(
    path = "orders.created",
    subscribe,
    message = OrderCreated,
    summary = "Order accepted"
)]
#[allow(dead_code)]
async fn order_created() {}

#[derive(AsyncApi)]
#[asyncapi(
    info(title = "Orders API", version = "1.0.0"),
    servers(("production", url = "broker.example.com", protocol = "kafka")),
    channels(order_created)
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    let app = axum::Router::<()>::new().merge(
        asyncapify_axum::AsyncApiDocs::new("/docs")
            .json_url("/docs/asyncapi.json", ApiDoc::asyncapi())
            .html(),
    );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
