//! Shared interfaces for composing AI and data components.
use std::sync::Arc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentKind { Chat, Inference, Data, MachineLearning, Embeddings, Speech, Vision, Tools }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value { Text(String), Bytes(Vec<u8>), Vector(Vec<f32>), Json(serde_json::Value) }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub kind: ComponentKind,
    pub input: Value,
    #[serde(default)]
    pub options: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response { pub component: String, pub output: Value }

/// Implement this interface to connect a crate or service to Rust.iq.
pub trait Component: Send + Sync {
    fn name(&self) -> &'static str;
    fn kind(&self) -> ComponentKind;
    fn execute(&self, request: &Request) -> Result<Value, EngineError>;
}

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("no component is registered for {0:?}")]
    NoComponent(ComponentKind),
    #[error("component {component} failed: {message}")]
    Component { component: String, message: String },
}

#[derive(Default, Clone)]
pub struct Engine { components: Vec<Arc<dyn Component>> }

impl Engine {
    pub fn new() -> Self { Self::default() }
    pub fn register<C: Component + 'static>(&mut self, component: C) { self.components.push(Arc::new(component)); }
    pub fn component_names(&self) -> Vec<&'static str> { self.components.iter().map(|c| c.name()).collect() }
    pub fn execute(&self, request: Request) -> Result<Response, EngineError> {
        let component = self.components.iter().find(|c| c.kind() == request.kind)
            .ok_or(EngineError::NoComponent(request.kind))?;
        let name = component.name();
        let output = component.execute(&request).map_err(|error| EngineError::Component {
            component: name.to_owned(), message: error.to_string(),
        })?;
        Ok(Response { component: name.to_owned(), output })
    }
}
