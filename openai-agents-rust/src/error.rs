//! Error types for the OpenAI Agents SDK.

use thiserror::Error;

/// Result type for the Agents SDK.
pub type Result<T> = std::result::Result<T, AgentsError>;

/// Main error type for the Agents SDK.
#[derive(Error, Debug)]
pub enum AgentsError {
    /// Error from the OpenAI API.
    #[error("OpenAI API error: {0}")]
    OpenAIError(String),

    /// HTTP request error.
    #[error("HTTP error: {0}")]
    HttpError(#[from] reqwest::Error),

    /// JSON serialization/deserialization error.
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// Maximum turns exceeded in agent loop.
    #[error("Maximum turns exceeded: {0}")]
    MaxTurnsExceeded(usize),

    /// Model behavior error.
    #[error("Model behavior error: {0}")]
    ModelBehaviorError(String),

    /// User error.
    #[error("User error: {0}")]
    UserError(String),

    /// Input guardrail triggered.
    #[error("Input guardrail triggered: {0}")]
    InputGuardrailTriggered(String),

    /// Output guardrail triggered.
    #[error("Output guardrail triggered: {0}")]
    OutputGuardrailTriggered(String),

    /// Tool input guardrail triggered.
    #[error("Tool input guardrail triggered: {0}")]
    ToolInputGuardrailTriggered(String),

    /// Tool output guardrail triggered.
    #[error("Tool output guardrail triggered: {0}")]
    ToolOutputGuardrailTriggered(String),

    /// Tool execution error.
    #[error("Tool execution error: {0}")]
    ToolError(String),

    /// Agent not found.
    #[error("Agent not found: {0}")]
    AgentNotFound(String),

    /// Invalid configuration.
    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),

    /// Other errors.
    #[error("{0}")]
    Other(String),
}

impl From<String> for AgentsError {
    fn from(s: String) -> Self {
        AgentsError::Other(s)
    }
}

impl From<&str> for AgentsError {
    fn from(s: &str) -> Self {
        AgentsError::Other(s.to_string())
    }
}

impl From<std::io::Error> for AgentsError {
    fn from(e: std::io::Error) -> Self {
        AgentsError::Other(e.to_string())
    }
}
