use base64::Engine as _;
use rmcp::{handler::server::wrapper::Parameters, tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::engine::{ComponentKind, Engine, Request, Value};

/// MCP server exposing the shared Rust.iq engine as one composable tool.
#[derive(Clone)]
pub struct RustIqMcpServer {
    engine: Engine,
}

#[derive(Deserialize, JsonSchema)]
pub struct InvokeInput {
    /// Component family: chat, inference, data, machine_learning, embeddings, speech, vision, or tools.
    pub kind: ComponentKind,
    /// Strings become text, numeric arrays become f32 vectors, {"base64":"..."} becomes bytes, and other JSON stays structured.
    pub input: serde_json::Value,
    #[serde(default)]
    pub options: serde_json::Value,
}

#[tool_router(server_handler)]
impl RustIqMcpServer {
    pub fn new(engine: Engine) -> Self {
        Self { engine }
    }

    #[tool(
        name = "rust_iq_invoke",
        description = "Invoke a registered Rust.iq AI, data, ML, speech, vision, or tools component"
    )]
    async fn invoke(&self, Parameters(input): Parameters<InvokeInput>) -> String {
        let value = match input.input {
            serde_json::Value::String(text) => Value::Text(text),
            serde_json::Value::Object(mut object)
                if object.len() == 1 && object.contains_key("base64") =>
            {
                let Some(encoded) = object
                    .remove("base64")
                    .and_then(|v| v.as_str().map(str::to_owned))
                else {
                    return "base64 input must be a string".to_owned();
                };
                match base64::engine::general_purpose::STANDARD.decode(encoded) {
                    Ok(bytes) => Value::Bytes(bytes),
                    Err(error) => return format!("invalid base64 input: {error}"),
                }
            }
            serde_json::Value::Array(items) if items.iter().all(serde_json::Value::is_number) => {
                Value::Vector(
                    items
                        .into_iter()
                        .filter_map(|v| v.as_f64())
                        .map(|n| n as f32)
                        .collect(),
                )
            }
            value => Value::Json(value),
        };
        let request = Request {
            kind: input.kind,
            input: value,
            options: input.options,
        };
        match self.engine.execute_async(request).await {
            Ok(response) => serde_json::to_string(&response)
                .unwrap_or_else(|e| format!("serialization error: {e}")),
            Err(error) => format!("Rust.iq component error: {error}"),
        }
    }
}
