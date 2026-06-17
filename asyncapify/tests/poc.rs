use asyncapify::{AsyncApi, ToSchema};

#[derive(serde::Serialize, ToSchema)]
struct OrderCreated {
    order_id: String,
    customer_id: String,
    total: i64,
    discount_code: Option<String>,
    tags: Vec<String>,
}

#[asyncapify::channel(
    path = "orders.created",
    subscribe,
    message = OrderCreated,
    summary = "Order accepted",
    description = "Published after an order passes validation"
)]
#[allow(dead_code)]
async fn order_created() {}

#[derive(AsyncApi)]
#[asyncapi(
    info(
        title = "Orders API",
        version = "1.0.0",
        description = "Order lifecycle events"
    ),
    servers(("production", url = "broker.example.com", protocol = "kafka")),
    channels(order_created)
)]
struct ApiDoc;

#[test]
fn generated_asyncapi_contains_channel_and_schema() {
    let value = serde_json::to_value(ApiDoc::asyncapi()).unwrap();

    assert_eq!(value["asyncapi"], "3.0.0");
    assert_eq!(value["info"]["title"], "Orders API");
    assert_eq!(value["servers"]["production"]["host"], "broker.example.com");
    assert_eq!(value["servers"]["production"]["protocol"], "kafka");
    assert_eq!(
        value["operations"]["order_created"]["summary"],
        "Order accepted"
    );
    assert_eq!(value["operations"]["order_created"]["action"], "receive");
    assert_eq!(
        value["channels"]["orders_created"]["messages"]["OrderCreated"]["payload"]["properties"]["order_id"]
            ["type"],
        "string"
    );
    assert_eq!(
        value["channels"]["orders_created"]["messages"]["OrderCreated"]["payload"]["required"],
        serde_json::json!(["order_id", "customer_id", "total", "tags"])
    );
}

#[test]
fn html_renderer_outputs_doc_page() {
    let html = asyncapify::html::render(&ApiDoc::asyncapi(), "/docs/asyncapi.json");

    assert!(html.contains("Orders API"));
    assert!(html.contains("orders.created"));
    assert!(html.contains("/docs/asyncapi.json"));
    assert!(html.contains("receive"));
    assert!(html.contains("order_id"));
    assert!(html.contains("customer_id"));
    assert!(html.contains("required"));
    assert!(html.contains("Raw payload schema"));
}

#[derive(serde::Serialize, ToSchema)]
struct ClientMessage {
    body: String,
}

#[derive(serde::Serialize, ToSchema)]
struct ServerMessage {
    body: String,
}

#[asyncapify::channel(path = "/ws/chat", publish, message = ClientMessage)]
#[allow(dead_code)]
async fn chat_in() {}

#[asyncapify::channel(path = "/ws/chat", subscribe, message = ServerMessage)]
#[allow(dead_code)]
async fn chat_out() {}

#[derive(AsyncApi)]
#[asyncapi(
    info(title = "Chat API", version = "1.0.0"),
    channels(chat_in, chat_out)
)]
struct ChatApiDoc;

#[test]
fn duplicate_channel_paths_merge_publish_and_subscribe() {
    let value = serde_json::to_value(ChatApiDoc::asyncapi()).unwrap();
    let channel = &value["channels"]["ws_chat"];

    assert_eq!(channel["address"], "/ws/chat");
    assert_eq!(
        channel["messages"]["ClientMessage"]["name"],
        "ClientMessage"
    );
    assert_eq!(
        channel["messages"]["ServerMessage"]["name"],
        "ServerMessage"
    );
    assert_eq!(value["operations"]["chat_in"]["action"], "send");
    assert_eq!(value["operations"]["chat_out"]["action"], "receive");
}
