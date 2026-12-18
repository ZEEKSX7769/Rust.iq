use axum::{routing::{get, post}, Json, Router};
use serde_json::{json, Value};
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;

use crate::core;
use crate::chat::chat;

async fn health() -> Json<Value> {
    Json(json!({"name": "Rust.iq", "status": "ready", "version": env!("CARGO_PKG_VERSION")}))
}

async fn capabilities() -> Json<Value> {
    Json(json!({"capabilities": core::capabilities()}))
}

async fn root() -> Json<Value> {
    Json(json!({"name":"Rust.iq", "description":"Modular AI engineering workbench", "endpoints":["/health", "/v1/capabilities"]}))
}

pub async fn serve(address: &str) -> anyhow::Result<()> {
    let address: SocketAddr = address.parse()?;
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/v1/capabilities", get(capabilities))
        .route("/v1/chat", post(chat))
        .layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Rust.iq listening on http://{address}");
    axum::serve(listener, app).await?;
    Ok(())
}

