mod routes;
mod sb;

use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Request},
    http::{header, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::any,
    Router,
};
use sb::Sb;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

#[derive(Clone)]
pub struct AppState {
    pub sb: Sb,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env().add_directive("mid_server=info".parse().unwrap()))
        .init();

    let state = AppState { sb: Sb::new() };
    let dist = std::env::var("MID_DIST").unwrap_or_else(|_| "dist".into());
    let index = format!("{dist}/index.html");

    let spa = ServeDir::new(&dist).append_index_html_on_directories(true).fallback(ServeFile::new(&index));
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE, Method::OPTIONS])
        .allow_headers(Any);

    let app = Router::new()
        .route("/api/{*path}", any(routes::dispatch))
        .route("/api", any(routes::dispatch))
        .fallback_service(spa)
        .layer(DefaultBodyLimit::max(30 * 1024 * 1024))
        .layer(cors)
        .layer(middleware::from_fn(security_headers))
        .with_state(state);

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("M-ID listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}

async fn security_headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
    headers.insert("referrer-policy", HeaderValue::from_static("strict-origin-when-cross-origin"));
    res
}

pub fn json_status(status: StatusCode, body: serde_json::Value) -> Response {
    (status, axum::Json(body)).into_response()
}

pub fn err(status: StatusCode, msg: &str) -> Response {
    json_status(status, serde_json::json!({ "error": msg }))
}

#[allow(dead_code)]
fn _body() -> Body {
    Body::empty()
}
