use asyncapify::{AsyncApi, ToSchema};
use axum::{
    Router,
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
};

#[derive(serde::Serialize, ToSchema)]
struct ChatMessageIn {
    room_id: String,
    user_id: String,
    body: String,
}

#[derive(serde::Serialize, ToSchema)]
struct ChatMessageOut {
    room_id: String,
    user_id: String,
    body: String,
    server_time_ms: i64,
}

#[asyncapify::channel(
    path = "/ws/chat",
    publish,
    message = ChatMessageIn,
    summary = "Client sends a chat message"
)]
#[allow(dead_code)]
async fn chat_message_in() {}

#[asyncapify::channel(
    path = "/ws/chat",
    subscribe,
    message = ChatMessageOut,
    summary = "Service broadcasts a chat message"
)]
#[allow(dead_code)]
async fn chat_message_out() {}

#[derive(AsyncApi)]
#[asyncapi(
    info(
        title = "Chat WebSocket API",
        version = "1.0.0",
        description = "A small Axum WebSocket service documented with asyncapify"
    ),
    servers(("local", url = "127.0.0.1:3000", protocol = "ws")),
    channels(chat_message_in, chat_message_out)
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    let app = Router::<()>::new()
        .route("/", get(index))
        .route("/ws/chat", get(websocket))
        .merge(
            asyncapify_axum::AsyncApiDocs::new("/docs")
                .json_url("/docs/asyncapi.json", ApiDoc::asyncapi())
                .html(),
        );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on http://127.0.0.1:3000");
    println!("docs available at http://127.0.0.1:3000/docs");
    axum::serve(listener, app).await.unwrap();
}

async fn index() -> &'static str {
    "WebSocket endpoint: ws://127.0.0.1:3000/ws/chat\nDocs: http://127.0.0.1:3000/docs\n"
}

async fn websocket(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    if socket
        .send(Message::Text(
            "connected: send text to receive a documented chat echo".into(),
        ))
        .await
        .is_err()
    {
        return;
    }

    while let Some(result) = socket.recv().await {
        let message = match result {
            Ok(message) => message,
            Err(_) => break,
        };

        match message {
            Message::Text(text) => {
                let response = format!("chat echo: {text}");
                if socket.send(Message::Text(response.into())).await.is_err() {
                    break;
                }
            }
            Message::Close(_) => break,
            Message::Ping(payload) => {
                if socket.send(Message::Pong(payload)).await.is_err() {
                    break;
                }
            }
            Message::Pong(_) | Message::Binary(_) => {}
        }
    }
}
