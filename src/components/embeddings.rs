use std::sync::Mutex;

use fastembed::{TextEmbedding, TextInitOptions};

use crate::engine::{Component, ComponentKind, EngineError, Request, Value};

/// Local text embedder. Model initialization and download happen only when constructed.
pub struct FastEmbedComponent(Mutex<TextEmbedding>);

impl FastEmbedComponent {
    pub fn new() -> Result<Self, EngineError> {
        let model = TextEmbedding::try_new(TextInitOptions::default()).map_err(|error| {
            EngineError::Component {
                component: "fastembed".into(),
                message: error.to_string(),
            }
        })?;
        Ok(Self(Mutex::new(model)))
    }
}

impl Component for FastEmbedComponent {
    fn name(&self) -> &'static str {
        "fastembed-rs"
    }
    fn kind(&self) -> ComponentKind {
        ComponentKind::Embeddings
    }
    fn execute(&self, request: &Request) -> Result<Value, EngineError> {
        let Value::Text(text) = &request.input else {
            return Err(EngineError::Component {
                component: self.name().into(),
                message: "expected text input".into(),
            });
        };
        let mut model = self.0.lock().map_err(|_| EngineError::Component {
            component: self.name().into(),
            message: "model lock poisoned".into(),
        })?;
        let vectors =
            model
                .embed([text.as_str()], None)
                .map_err(|error| EngineError::Component {
                    component: self.name().into(),
                    message: error.to_string(),
                })?;
        let vector = vectors
            .into_iter()
            .next()
            .ok_or_else(|| EngineError::Component {
                component: self.name().into(),
                message: "model returned no embedding".into(),
            })?;
        Ok(Value::Vector(vector))
    }
}
