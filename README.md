# Rust.iq

Rust.iq is a single Rust AI engineering library: one request/response model and a component engine that can route work to local models, hosted model providers, data tools, classical ML, embeddings, speech, vision, or MCP tools. It combines the Rust crates you choose through Cargo features; it does not pretend those crates are one model or download large models unless you initialize a model component.

## Use the shared engine

```toml
[dependencies]
rust-iq = { git = "https://github.com/ZEEKSX7769/Rust.iq", default-features = false, features = ["data", "ml", "vision"] }
serde_json = "1"
```

```rust
use rust_iq::{Engine, Request, ComponentKind, Value};
use rust_iq::components::{data::CsvProfileComponent, clustering::KMeansComponent, vision::ContrastImageComponent};

fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut engine = Engine::new();
engine.register(CsvProfileComponent);
engine.register(KMeansComponent);
engine.register(ContrastImageComponent);
let result = engine.execute(Request {
    kind: ComponentKind::MachineLearning,
    input: Value::Json(serde_json::json!({"rows":[[0.0,0.0],[0.2,0.1],[9.0,9.0]],"clusters":2})),
    options: serde_json::json!({}),
})?;
Ok(())
}
```

Select a backend when more than one component handles the same capability with `options: {"component":"mistral.rs"}` or `{"component":"rig-agent"}`. Without that option an asynchronous handler takes priority; otherwise the first registered synchronous handler is used. The engine supports both synchronous and asynchronous components.

## Included integrations

| Crate | Cargo feature | Ready component or role |
| --- | --- | --- |
| `ort` | `onnx` | `OnnxComponent`: execute a single-input/single-output ONNX model on f32 tensors |
| `polars` | `data` | `CsvProfileComponent`: read CSV bytes and return row count and column names |
| `linfa` | `ml` | `KMeansComponent`: fit K-means to a JSON numeric matrix |
| `rig-core`, `rig-agent` | `agents` | `RigAgentComponent`: route prompts to a configured Rig agent |
| `mistral.rs` | `local-llm` | `MistralComponent`: load and chat with a selected local model |
| `rmcp` | `mcp` | `RustIqMcpServer`: expose the engine as the `rust_iq_invoke` MCP tool (`{"base64":"..."}` represents byte input) |
| `fastembed-rs` | `embeddings` | `FastEmbedComponent`: encode text locally |
| `whisper-rs` | `speech` | `WhisperComponent`: transcribe mono 16 kHz f32 PCM bytes with a local Whisper model |
| `axum` | `api` | HTTP health, capabilities, and OpenAI-compatible chat service |
| `image`, `imageproc` | `vision` | `ContrastImageComponent`: contrast-stretch an encoded image and return PNG bytes |

Import the adapter modules from `rust_iq::components`. Model components require an explicit model id or file path; local model weights are downloaded or loaded only when you construct that component. Provider credentials must be supplied by the application environment. See module docs for each adapter's input format.

## Features and building

```sh
cargo check --no-default-features --features 'data,ml,vision'
cargo check --no-default-features --features 'onnx,embeddings'
cargo check --no-default-features --features 'agents,local-llm,mcp,speech'
cargo run
```

`default` enables the Axum API. `all` enables every integration and can require native compilers, CMake, ONNX Runtime, model libraries, and substantial disk/RAM. Build only the features your target device supports. Android builds depend on the target's NDK and the native dependencies of each enabled crate.

The API listens on `127.0.0.1:8787`; set `RUSTIQ_ADDR=0.0.0.0:8787` to bind to the local network. `POST /v1/chat` uses an OpenAI-compatible provider configured with `RUSTIQ_API_KEY`, `RUSTIQ_API_BASE`, and `RUSTIQ_MODEL`.

## License

Apache-2.0
