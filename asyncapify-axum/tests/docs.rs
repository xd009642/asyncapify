use asyncapify::{AsyncApi, ToSchema};
use axum::body::Body;
use http_body_util::BodyExt;
use tower::ServiceExt;

#[derive(serde::Serialize, ToSchema)]
struct OrderCreated {
    order_id: String,
}

#[asyncapify::channel(path = "orders.created", subscribe, message = OrderCreated)]
#[allow(dead_code)]
async fn order_created() {}

#[derive(AsyncApi)]
#[asyncapi(
    info(title = "Orders API", version = "1.0.0"),
    servers(("production", url = "broker.example.com", protocol = "kafka")),
    channels(order_created)
)]
struct ApiDoc;

#[tokio::test]
async fn serves_html_and_json() {
    let app = axum::Router::<()>::new().merge(
        asyncapify_axum::AsyncApiDocs::new("/docs")
            .json_url("/docs/asyncapi.json", ApiDoc::asyncapi())
            .html(),
    );

    let html_response = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .uri("/docs")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(html_response.status(), axum::http::StatusCode::OK);
    assert_eq!(
        html_response.headers()["content-type"],
        "text/html; charset=utf-8"
    );

    let json_response = app
        .oneshot(
            axum::http::Request::builder()
                .uri("/docs/asyncapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(json_response.status(), axum::http::StatusCode::OK);
    assert_eq!(
        json_response.headers()["content-type"],
        "application/json; charset=utf-8"
    );

    let body = json_response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        value["channels"]["orders_created"]["messages"]["OrderCreated"]["name"],
        "OrderCreated"
    );
    assert_eq!(value["operations"]["order_created"]["action"], "receive");
}
