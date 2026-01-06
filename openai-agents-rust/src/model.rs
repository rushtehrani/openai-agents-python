//! Model provider abstraction.

use crate::error::Result;
use crate::items::Message;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Model settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelSettings {
    /// Model name/ID.
    pub model: String,
    /// Temperature (0.0 to 2.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Maximum tokens to generate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    /// Top-p sampling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    /// Frequency penalty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f32>,
    /// Presence penalty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f32>,
}

impl Default for ModelSettings {
    fn default() -> Self {
        Self {
            model: "gpt-4o".to_string(),
            temperature: None,
            max_tokens: None,
            top_p: None,
            frequency_penalty: None,
            presence_penalty: None,
        }
    }
}

impl ModelSettings {
    /// Create new model settings with a specific model.
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            ..Default::default()
        }
    }

    /// Set temperature.
    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.temperature = Some(temperature);
        self
    }

    /// Set max tokens.
    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = Some(max_tokens);
        self
    }
}

/// Response from a model call.
#[derive(Debug, Clone)]
pub struct ModelResponse {
    /// The response message.
    pub message: Message,
    /// Usage statistics.
    pub usage: Option<Usage>,
    /// Finish reason.
    pub finish_reason: Option<String>,
}

/// Token usage statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    /// Prompt tokens used.
    pub prompt_tokens: u32,
    /// Completion tokens generated.
    pub completion_tokens: u32,
    /// Total tokens.
    pub total_tokens: u32,
}

/// Trait for model providers.
#[async_trait]
pub trait ModelProvider: Send + Sync {
    /// Call the model with messages and optional tools.
    async fn call(
        &self,
        messages: &[Message],
        settings: &ModelSettings,
        tools: Option<&[Value]>,
    ) -> Result<ModelResponse>;
}

/// Trait for individual models.
#[async_trait]
pub trait Model: Send + Sync {
    /// Get the model settings.
    fn settings(&self) -> &ModelSettings;

    /// Get the model provider.
    fn provider(&self) -> &dyn ModelProvider;

    /// Call the model.
    async fn call(
        &self,
        messages: &[Message],
        tools: Option<&[Value]>,
    ) -> Result<ModelResponse> {
        self.provider().call(messages, self.settings(), tools).await
    }
}
