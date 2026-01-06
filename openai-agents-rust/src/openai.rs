//! OpenAI API integration.

use crate::error::{AgentsError, Result};
use crate::items::{Message, MessageContent, MessageRole, ToolCall};
use crate::model::{ModelProvider, ModelResponse, ModelSettings, Usage};
use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;
use std::env;

/// OpenAI API provider.
pub struct OpenAIProvider {
    client: Client,
    api_key: String,
    base_url: String,
}

impl OpenAIProvider {
    /// Create a new OpenAI provider with the API key from environment.
    pub fn new() -> Result<Self> {
        let api_key = env::var("OPENAI_API_KEY")
            .map_err(|_| AgentsError::InvalidConfiguration("OPENAI_API_KEY not set".into()))?;
        Ok(Self::with_api_key(api_key))
    }

    /// Create a new OpenAI provider with a specific API key.
    pub fn with_api_key(api_key: impl Into<String>) -> Self {
        Self {
            client: Client::new(),
            api_key: api_key.into(),
            base_url: "https://api.openai.com/v1".to_string(),
        }
    }

    /// Set a custom base URL (for testing or alternative endpoints).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }
}

impl Default for OpenAIProvider {
    fn default() -> Self {
        Self::new().expect("OPENAI_API_KEY must be set")
    }
}

#[async_trait]
impl ModelProvider for OpenAIProvider {
    async fn call(
        &self,
        messages: &[Message],
        settings: &ModelSettings,
        tools: Option<&[Value]>,
    ) -> Result<ModelResponse> {
        let url = format!("{}/chat/completions", self.base_url);

        let mut request_body = serde_json::json!({
            "model": settings.model,
            "messages": messages,
        });

        // Add optional settings
        if let Some(temp) = settings.temperature {
            request_body["temperature"] = Value::from(temp);
        }
        if let Some(max_tokens) = settings.max_tokens {
            request_body["max_tokens"] = Value::from(max_tokens);
        }
        if let Some(top_p) = settings.top_p {
            request_body["top_p"] = Value::from(top_p);
        }
        if let Some(freq_penalty) = settings.frequency_penalty {
            request_body["frequency_penalty"] = Value::from(freq_penalty);
        }
        if let Some(pres_penalty) = settings.presence_penalty {
            request_body["presence_penalty"] = Value::from(pres_penalty);
        }

        // Add tools if provided
        if let Some(tools) = tools {
            if !tools.is_empty() {
                request_body["tools"] = Value::Array(tools.to_vec());
            }
        }

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(AgentsError::OpenAIError(error_text));
        }

        let response_body: ChatCompletionResponse = response.json().await?;

        // Extract the first choice
        let choice = response_body
            .choices
            .first()
            .ok_or_else(|| AgentsError::ModelBehaviorError("No choices in response".into()))?;

        // Convert to our Message type
        let message = Message {
            role: MessageRole::Assistant,
            content: choice.message.content.clone().map(MessageContent::Text),
            name: None,
            tool_calls: choice.message.tool_calls.clone(),
            tool_call_id: None,
        };

        Ok(ModelResponse {
            message,
            usage: response_body.usage,
            finish_reason: choice.finish_reason.clone(),
        })
    }
}

// OpenAI API response types

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: AssistantMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AssistantMessage {
    content: Option<String>,
    tool_calls: Option<Vec<ToolCall>>,
}
