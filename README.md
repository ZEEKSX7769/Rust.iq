# Rust.iq

Rust.iq is a single Rust library facade for a collection of AI engineering crates. Add one dependency, enable the integrations you need with Cargo features, and compose your own adapters through the shared `Engine` interface.

## Use it as one library

```toml
[dependencies]
rust-iq = { git = "https://github.com/ZEEKSX7769/Rust.iq", features = ["agents", "embeddings", "data"] }
```

```rust
use rust_iq::{Component, ComponentKind, Engine, Request, Response, Value};
// Implement Component for your integration, register it with Engine,
// then dispatch normalized requests through Engine::execute.
```

The crate re-exports the selected integrations under `rust_iq::integrations`: `ort`, `polars`, `linfa`, `rig`, `mistral`, `rmcp`, `fastembed`, `whisper`, `axum`, `image`, and `imageproc`.

## Cargo features

| Feature | Included crates |
| --- | --- |
| `onnx` | `ort` |
| `data` | `polars` |
| `ml` | `linfa` |
| `agents` | `rig-core` |
| `local-llm` | `mistralrs` |
| `mcp` | `rmcp` |
| `embeddings` | `fastembed` |
| `speech` | `whisper-rs` |
| `api` | `axum` HTTP service |
| `vision` | `image`, `imageproc` |
| `all` | every integration above |

Heavy native runtimes remain optional so a consumer can use the same library without compiling every model runtime. Enable only features supported by the target device.

## Run the built-in API

```sh
cargo run
```

The API listens on `127.0.0.1:8787`. Set `RUSTIQ_ADDR=0.0.0.0:8787` to expose it on your local network. `POST /v1/chat` uses an OpenAI-compatible provider configured with `RUSTIQ_API_KEY`, `RUSTIQ_API_BASE`, and `RUSTIQ_MODEL`.

## Integration status

The library facade, common request/response types, component registry, capability discovery, and Axum chat API are implemented. Integrations are exposed as optional crate re-exports; each crate still needs a `Component` adapter to provide an end-to-end workflow through the shared dispatcher. Enabling all features can require native libraries, model runtimes, and substantial build resources.

## License

Apache-2.0

## Built-in components

`Engine` can dispatch to components registered by the application. The crate currently provides ready-to-register components for:

- `FastEmbedComponent`: text to embedding vector (`embeddings` feature).
- `CsvProfileComponent`: CSV bytes to Polars row/column metadata (`data` feature).
- `ContrastImageComponent`: encoded image bytes to contrast-stretched grayscale PNG (`vision` feature).

The other bundled crates are available from the single crate namespace and capability map. Their full task-specific components are not yet implemented; model loading, provider credentials, and native runtimes also remain explicit configuration responsibilities.
