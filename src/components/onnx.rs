use std::sync::Mutex;

use ort::{session::Session, value::Tensor};

use crate::engine::{Component, ComponentKind, EngineError, Request, Value};

/// Runs a single-input, single-output ONNX model with f32 tensors.
pub struct OnnxComponent {
    session: Mutex<Session>,
}

impl OnnxComponent {
    pub fn from_model_file(path: impl AsRef<std::path::Path>) -> Result<Self, EngineError> {
        let environment = ort::init().build().map_err(|e| failure(e.to_string()))?;
        let session = Session::builder(&environment)
            .and_then(|mut builder| builder.commit_from_file(path))
            .map_err(|e| failure(e.to_string()))?;
        Ok(Self {
            session: Mutex::new(session),
        })
    }
}

impl Component for OnnxComponent {
    fn name(&self) -> &'static str {
        "ort"
    }
    fn kind(&self) -> ComponentKind {
        ComponentKind::Inference
    }
    fn execute(&self, request: &Request) -> Result<Value, EngineError> {
        let Value::Vector(data) = &request.input else {
            return Err(failure("expected an f32 vector"));
        };
        let shape = request
            .options
            .get("shape")
            .and_then(serde_json::Value::as_array)
            .map(|dims| {
                dims.iter()
                    .map(|dim| dim.as_u64().unwrap_or(0) as usize)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| vec![data.len()]);
        let count = shape
            .iter()
            .try_fold(1usize, |acc, dim| acc.checked_mul(*dim));
        if shape.is_empty() || shape.iter().any(|d| *d == 0) || count != Some(data.len()) {
            return Err(failure(
                "shape dimensions must be non-zero and match input length",
            ));
        }
        let tensor = Tensor::from_array((shape.clone(), data.clone().into_boxed_slice()))
            .map_err(|e| failure(e.to_string()))?;
        let mut session = self
            .session
            .lock()
            .map_err(|_| failure("ONNX session lock poisoned"))?;
        let outputs = session
            .run(ort::inputs![tensor])
            .map_err(|e| failure(e.to_string()))?;
        let (out_shape, out_data) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| failure(e.to_string()))?;
        Ok(Value::Json(
            serde_json::json!({ "shape": out_shape.iter().collect::<Vec<_>>(), "data": out_data }),
        ))
    }
}

fn failure(message: impl Into<String>) -> EngineError {
    EngineError::Component {
        component: "ort".into(),
        message: message.into(),
    }
}
