//! Handoff functionality for transferring control between agents.

use serde::{Deserialize, Serialize};

/// A handoff to another agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Handoff {
    /// Name of the target agent.
    pub name: String,
    /// Description of when to use this handoff.
    pub description: Option<String>,
}

impl Handoff {
    /// Create a new handoff to the specified agent.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
        }
    }

    /// Set the description for this handoff.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Convert to OpenAI tool format.
    pub fn to_tool_definition(&self) -> serde_json::Value {
        let description = self
            .description
            .clone()
            .unwrap_or_else(|| format!("Transfer to {}", self.name));

        serde_json::json!({
            "type": "function",
            "function": {
                "name": format!("transfer_to_{}", self.name.to_lowercase().replace(' ', "_")),
                "description": description,
                "parameters": {
                    "type": "object",
                    "properties": {},
                    "required": []
                }
            }
        })
    }

    /// Check if a tool call name matches this handoff.
    pub fn matches_tool_call(&self, tool_name: &str) -> bool {
        let expected_name = format!("transfer_to_{}", self.name.to_lowercase().replace(' ', "_"));
        tool_name == expected_name
    }
}
