//! Mock provider for testing without API access.

use crate::error::Result;
use crate::items::{Message, MessageContent, MessageRole};
use crate::model::{ModelProvider, ModelResponse, ModelSettings, Usage};
use async_trait::async_trait;
use serde_json::Value;

/// Mock provider for testing without actual API calls.
pub struct MockProvider {
    response: String,
}

impl MockProvider {
    /// Create a new mock provider with a default response.
    pub fn new() -> Self {
        Self {
            response: "Mock response from test provider".to_string(),
        }
    }

    /// Create a mock provider with a custom response.
    pub fn with_response(response: impl Into<String>) -> Self {
        Self {
            response: response.into(),
        }
    }
}

impl Default for MockProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ModelProvider for MockProvider {
    async fn call(
        &self,
        _messages: &[Message],
        _settings: &ModelSettings,
        _tools: Option<&[Value]>,
    ) -> Result<ModelResponse> {
        Ok(ModelResponse {
            message: Message {
                role: MessageRole::Assistant,
                content: Some(MessageContent::Text(self.response.clone())),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            },
            usage: Some(Usage {
                prompt_tokens: 10,
                completion_tokens: 20,
                total_tokens: 30,
            }),
            finish_reason: Some("stop".to_string()),
        })
    }
}
