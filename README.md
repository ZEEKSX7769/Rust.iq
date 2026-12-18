# Rust.iq

**One Rust-native workbench for AI engineering.** Rust.iq is a modular foundation that brings model inference, data preparation, classical ML, agents, retrieval, MCP tools, speech, vision, and HTTP serving behind one capability-oriented project.

## Included integrations

| Capability | Rust crate | Cargo feature |
| --- | --- | --- |
| ONNX Runtime | `ort` | `onnx` |
| DataFrames | `polars` | `data` |
| Classical ML | `linfa` | `ml` |
| LLM agents and providers | `rig-core` (Rig) | `agents` |
| Local LLM inference | `mistralrs` (mistral.rs) | `local-llm` |
| Model Context Protocol | `rmcp` | `mcp` |
| Embeddings and reranking | `fastembed` (fastembed-rs) | `embeddings` |
| Speech recognition | `whisper-rs` | `speech` |
| HTTP service | `axum` (Axum) | `api` |
| Image processing | `image`, `imageproc` | `vision` |

Heavy inference and data crates are optional Cargo features so the base service stays easier to compile and deploy. Select only the integrations needed by your target machine; `all` enables everything and can require native libraries, model runtimes, and substantial build resources.

## Run the API

```sh
cargo run
```

The service listens on `127.0.0.1:8787`. Set `RUSTIQ_ADDR=0.0.0.0:8787` to expose it on the local network.

```sh
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/v1/capabilities
```

## Chat with a model

`POST /v1/chat` calls any OpenAI-compatible chat API. Configure `RUSTIQ_API_KEY`, optionally set `RUSTIQ_API_BASE` (defaults to OpenAI's `/v1` API) and `RUSTIQ_MODEL` (defaults to `gpt-4.1-mini`), then send:

```sh
curl -X POST http://127.0.0.1:8787/v1/chat \
  -H 'content-type: application/json' \
  -d '{"prompt":"Explain Rust ownership in one sentence","system":"Be concise"}'
```

Without a key the endpoint returns `503` with a setup hint. Provider credentials are read from the environment and are never stored in the repository.

## Enable integrations

```sh
cargo run --features 'agents,embeddings,data'
cargo run --features 'local-llm,vision,speech'
cargo run --features all
```

## Architecture

The API layer exposes a stable service boundary. `core` owns capability discovery and shared types. The chat endpoint makes a real request to an OpenAI-compatible provider; `RUSTIQ_API_BASE` can point to a local model server. The other library integrations are feature-gated adapters to add as deployments need them. Models remain user-selected and are not downloaded implicitly by the service.

## Current status

The Axum health, capability, and configurable chat endpoints are implemented. The Cargo feature map provides optional dependencies for all requested libraries; MCP tools, data workflows, audio transcription, local model loading, and image pipelines remain to be implemented.

## License

Apache-2.0

