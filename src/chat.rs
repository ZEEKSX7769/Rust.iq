use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub prompt: String,
    #[serde(default)]
    pub system: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub model: String,
    pub answer: String,
}

pub async fn chat(
    Json(input): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, Json<Value>)> {
    let key = std::env::var("RUSTIQ_API_KEY")
        .map_err(|_| unavailable("RUSTIQ_API_KEY is not configured"))?;
    let endpoint =
        std::env::var("RUSTIQ_API_BASE").unwrap_or_else(|_| "https://api.openai.com/v1".to_owned());
    let model = std::env::var("RUSTIQ_MODEL").unwrap_or_else(|_| "gpt-4.1-mini".to_owned());

    let mut messages = Vec::with_capacity(2);
    if let Some(system) = input.system.filter(|s| !s.trim().is_empty()) {
        messages.push(json!({"role":"system", "content":system}));
    }
    messages.push(json!({"role":"user", "content":input.prompt}));

    let response = reqwest::Client::new()
        .post(format!(
            "{}/chat/completions",
            endpoint.trim_end_matches('/')
        ))
        .bearer_auth(key)
        .json(&json!({"model":model,"messages":messages}))
        .send()
        .await
        .map_err(|e| upstream_error(e.to_string()))?;
    let status = response.status();
    let payload: Value = response
        .json()
        .await
        .map_err(|e| upstream_error(e.to_string()))?;
    if !status.is_success() {
        return Err((
            StatusCode::BAD_GATEWAY,
            Json(
                json!({"error":"model provider rejected the request", "status":status.as_u16(), "details":payload.get("error")}),
            ),
        ));
    }
    let answer = payload["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| upstream_error("provider response has no assistant message".to_owned()))?
        .to_owned();
    Ok(Json(ChatResponse { model, answer }))
}

fn unavailable(reason: &str) -> (StatusCode, Json<Value>) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({"error":reason})),
    )
}

fn upstream_error(reason: String) -> (StatusCode, Json<Value>) {
    (
        StatusCode::BAD_GATEWAY,
        Json(json!({"error":"model provider request failed", "details":reason})),
    )
}
