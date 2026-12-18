use rig_agent::Agent;

use crate::engine::{AsyncComponent, ComponentKind, EngineError, Request, Value};

/// Wraps a configured Rig agent so it can be called through the shared engine.
pub struct RigAgentComponent {
    agent: Agent,
}

impl RigAgentComponent {
    pub fn new(agent: Agent) -> Self {
        Self { agent }
    }
}

impl AsyncComponent for RigAgentComponent {
    fn name(&self) -> &'static str {
        "rig-agent"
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
            let answer = self.agent.prompt(prompt.as_str()).await.map_err(|error| {
                EngineError::Component {
                    component: self.name().into(),
                    message: error.to_string(),
                }
            })?;
            Ok(Value::Text(answer.output().to_owned()))
        })
    }
}
