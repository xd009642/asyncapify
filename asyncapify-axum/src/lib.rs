use axum::Router;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use std::sync::Arc;

#[derive(Clone)]
pub struct AsyncApiDocs {
    mount_path: String,
    json_path: String,
    api: Arc<asyncapiv3::spec::AsyncApiSpec>,
}

impl AsyncApiDocs {
    pub fn new(mount_path: impl Into<String>) -> Self {
        Self {
            mount_path: normalize_path(mount_path.into()),
            json_path: "/asyncapi.json".to_owned(),
            api: Arc::new(empty_api()),
        }
    }

    pub fn json_url(
        mut self,
        json_path: impl Into<String>,
        api: asyncapiv3::spec::AsyncApiSpec,
    ) -> Self {
        self.json_path = normalize_path(json_path.into());
        self.api = Arc::new(api);
        self
    }

    pub fn html<S>(self) -> Router<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        let html_path = self.mount_path;
        let json_path = self.json_path;
        let api = self.api;

        let html_api = Arc::clone(&api);
        let html_json_path = json_path.clone();
        Router::new()
            .route(
                &html_path,
                get(move || {
                    let api = Arc::clone(&html_api);
                    let json_path = html_json_path.clone();
                    async move { Html(asyncapify::html::render(&api, &json_path)) }
                }),
            )
            .route(
                &json_path,
                get(move || {
                    let api = Arc::clone(&api);
                    async move { JsonDoc(api) }
                }),
            )
    }
}

struct JsonDoc(Arc<asyncapiv3::spec::AsyncApiSpec>);

impl IntoResponse for JsonDoc {
    fn into_response(self) -> Response {
        match serde_json::to_string_pretty(&*self.0) {
            Ok(json) => {
                ([("content-type", "application/json; charset=utf-8")], json).into_response()
            }
            Err(error) => (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                error.to_string(),
            )
                .into_response(),
        }
    }
}

fn normalize_path(path: String) -> String {
    if path.starts_with('/') {
        path
    } else {
        format!("/{path}")
    }
}

fn empty_api() -> asyncapiv3::spec::AsyncApiSpec {
    asyncapify::document(
        "AsyncAPI",
        "0.0.0",
        None,
        std::iter::empty(),
        std::iter::empty(),
    )
}
