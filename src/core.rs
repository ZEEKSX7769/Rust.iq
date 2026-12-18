use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Capability {
    pub name: &'static str,
    pub purpose: &'static str,
    pub feature: &'static str,
    pub enabled: bool,
}

pub fn capabilities() -> Vec<Capability> {
    vec![
        cap(
            "ort",
            "ONNX inference and model execution",
            "onnx",
            cfg!(feature = "onnx"),
        ),
        cap(
            "Polars",
            "DataFrames and data preparation",
            "data",
            cfg!(feature = "data"),
        ),
        cap(
            "Linfa",
            "Classical machine learning",
            "ml",
            cfg!(feature = "ml"),
        ),
        cap(
            "Rig",
            "LLM agents and provider integrations",
            "agents",
            cfg!(feature = "agents"),
        ),
        cap(
            "mistral.rs",
            "Local language model inference",
            "local-llm",
            cfg!(feature = "local-llm"),
        ),
        cap(
            "rmcp",
            "Model Context Protocol tools and servers",
            "mcp",
            cfg!(feature = "mcp"),
        ),
        cap(
            "fastembed-rs",
            "Local text and image embeddings",
            "embeddings",
            cfg!(feature = "embeddings"),
        ),
        cap(
            "whisper-rs",
            "Speech recognition",
            "speech",
            cfg!(feature = "speech"),
        ),
        cap(
            "Axum",
            "HTTP API and service layer",
            "api",
            cfg!(feature = "api"),
        ),
        cap(
            "image + imageproc",
            "Image loading and processing",
            "vision",
            cfg!(feature = "vision"),
        ),
    ]
}

fn cap(
    name: &'static str,
    purpose: &'static str,
    feature: &'static str,
    enabled: bool,
) -> Capability {
    Capability {
        name,
        purpose,
        feature,
        enabled,
    }
}
