use mistralrs::{Model, TextMessageRole, TextMessages, TextModelBuilder};

use crate::engine::{AsyncComponent, ComponentKind, EngineError, Request, Value};

/// In-process mistral.rs model. The first construction downloads/loads its model.
pub struct MistralComponent {
    model: Model,
}

impl MistralComponent {
    pub async fn from_model_id(model_id: impl Into<String>) -> Result<Self, EngineError> {
        let model = TextModelBuilder::new(model_id.into())
            .build()
            .await
            .map_err(|error| EngineError::Component {
                component: "mistral.rs".into(),
                message: error.to_string(),
            })?;
        Ok(Self { model })
    }
}

impl AsyncComponent for MistralComponent {
    fn name(&self) -> &'static str {
        "mistral.rs"
    }
    fn kind(&self) -> ComponentKind {
        ComponentKind::Chat
    }
    fn execute<'a>(
        &'a self,
        request: &'a Request,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Value, EngineError>> + Send + 'a>>
    {
        Box::pin(async move {
            let Value::Text(prompt) = &request.input else {
                return Err(EngineError::Component {
                    component: self.name().into(),
                    message: "expected a text prompt".into(),
                });
            };
            let messages = TextMessages::new().add_message(TextMessageRole::User, prompt.as_str());
            let response = self
                .model
                .send_chat_request(messages)
                .await
                .map_err(|error| EngineError::Component {
                    component: self.name().into(),
                    message: error.to_string(),
                })?;
            let content = response
                .choices
                .first()
                .and_then(|choice| choice.message.content.as_ref())
                .ok_or_else(|| EngineError::Component {
                    component: self.name().into(),
                    message: "model returned no text".into(),
                })?;
            Ok(Value::Text(content.clone()))
        })
    }
}
