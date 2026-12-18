use std::sync::Mutex;

use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

use crate::engine::{Component, ComponentKind, EngineError, Request, Value};

/// Local Whisper transcription for mono 16 kHz little-endian f32 PCM audio.
pub struct WhisperComponent {
    state: Mutex<whisper_rs::WhisperState>,
}

impl WhisperComponent {
    pub fn from_model_file(path: impl AsRef<std::path::Path>) -> Result<Self, EngineError> {
        let model_path = path
            .as_ref()
            .to_str()
            .ok_or_else(|| fail("model path is not valid UTF-8".into()))?;
        let context =
            WhisperContext::new_with_params(model_path, WhisperContextParameters::default())
                .map_err(|error| fail(error.to_string()))?;
        let state = context
            .create_state()
            .map_err(|error| fail(error.to_string()))?;
        Ok(Self {
            state: Mutex::new(state),
        })
    }
}

impl Component for WhisperComponent {
    fn name(&self) -> &'static str {
        "whisper-rs"
    }
    fn kind(&self) -> ComponentKind {
        ComponentKind::Speech
    }
    fn execute(&self, request: &Request) -> Result<Value, EngineError> {
        let Value::Bytes(bytes) = &request.input else {
            return Err(fail("expected raw f32 PCM bytes".into()));
        };
        if bytes.len() % 4 != 0 {
            return Err(fail("PCM byte length must be divisible by four".into()));
        }
        let samples: Vec<f32> = bytes
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect();
        if samples.iter().any(|sample| !sample.is_finite()) {
            return Err(fail("PCM contains a non-finite sample".into()));
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| fail("model lock poisoned".into()))?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(4);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_print_special(false);
        state
            .full(params, &samples)
            .map_err(|error| fail(error.to_string()))?;
        let text = state
            .as_iter()
            .map(|segment| segment.to_string())
            .collect::<String>();
        Ok(Value::Text(text))
    }
}

fn fail(message: String) -> EngineError {
    EngineError::Component {
        component: "whisper-rs".into(),
        message,
    }
}
