//! Feature-gated access to the crates bundled by Rust.iq.
#[cfg(feature = "onnx")] pub use ort;
#[cfg(feature = "data")] pub use polars;
#[cfg(feature = "ml")] pub use linfa;
#[cfg(feature = "agents")] pub use rig_core as rig;
#[cfg(feature = "local-llm")] pub use mistralrs as mistral;
#[cfg(feature = "mcp")] pub use rmcp;
#[cfg(feature = "embeddings")] pub use fastembed;
#[cfg(feature = "speech")] pub use whisper_rs as whisper;
#[cfg(feature = "api")] pub use axum;
#[cfg(feature = "vision")] pub use image;
#[cfg(feature = "vision")] pub use imageproc;
