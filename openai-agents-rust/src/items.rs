//! Message and item types for agent conversations.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Role of a message in a conversation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    /// System message (instructions).
    System,
    /// User message.
    User,
    /// Assistant message.
    Assistant,
    /// Tool message (result of a tool call).
    Tool,
}

/// Content type for a message.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageContent {
    /// Text content.
    Text(String),
    /// Multipart content (text, images, etc.).
    MultiPart(Vec<ContentPart>),
}

/// Part of multipart content.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentPart {
    /// Text content part.
    Text { text: String },
    /// Image URL content part.
    ImageUrl { image_url: ImageUrl },
}

/// Image URL structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageUrl {
    /// URL of the image.
    pub url: String,
    /// Detail level (low, high, auto).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// A message in a conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Role of the message sender.
    pub role: MessageRole,
    /// Content of the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<MessageContent>,
    /// Name of the sender (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Tool calls made by the assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    /// Tool call ID (for tool messages).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl Message {
    /// Create a new system message.
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::System,
            content: Some(MessageContent::Text(content.into())),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        }
    }

    /// Create a new user message.
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::User,
            content: Some(MessageContent::Text(content.into())),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        }
    }

    /// Create a new assistant message.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Assistant,
            content: Some(MessageContent::Text(content.into())),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        }
    }

    /// Create a new tool message.
    pub fn tool(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Tool,
            content: Some(MessageContent::Text(content.into())),
            name: None,
            tool_calls: None,
            tool_call_id: Some(tool_call_id.into()),
        }
    }

    /// Get text content if available.
    pub fn text(&self) -> Option<&str> {
        match &self.content {
            Some(MessageContent::Text(s)) => Some(s),
            _ => None,
        }
    }
}

/// A tool call made by the model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    /// ID of the tool call.
    pub id: String,
    /// Type of the tool call (always "function" for now).
    #[serde(rename = "type")]
    pub call_type: String,
    /// Function details.
    pub function: FunctionCall,
}

/// Function call details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    /// Name of the function.
    pub name: String,
    /// Arguments as a JSON string.
    pub arguments: String,
}

/// A run item representing a step in the agent execution.
#[derive(Debug, Clone)]
pub enum RunItem {
    /// Message output item.
    MessageOutput(Message),
    /// Tool call item.
    ToolCall(ToolCallItem),
    /// Tool call output item.
    ToolCallOutput(ToolCallOutputItem),
    /// Handoff call item.
    HandoffCall(HandoffCallItem),
    /// Handoff output item.
    HandoffOutput(HandoffOutputItem),
}

/// Tool call item.
#[derive(Debug, Clone)]
pub struct ToolCallItem {
    /// ID of the tool call.
    pub id: String,
    /// Name of the tool.
    pub name: String,
    /// Arguments (parsed JSON).
    pub arguments: HashMap<String, serde_json::Value>,
}

/// Tool call output item.
#[derive(Debug, Clone)]
pub struct ToolCallOutputItem {
    /// ID of the tool call.
    pub id: String,
    /// Output of the tool.
    pub output: String,
    /// Whether the tool call was successful.
    pub success: bool,
}

/// Handoff call item.
#[derive(Debug, Clone)]
pub struct HandoffCallItem {
    /// ID of the handoff call.
    pub id: String,
    /// Name of the target agent.
    pub agent_name: String,
}

/// Handoff output item.
#[derive(Debug, Clone)]
pub struct HandoffOutputItem {
    /// ID of the handoff call.
    pub id: String,
    /// Name of the target agent.
    pub agent_name: String,
}
