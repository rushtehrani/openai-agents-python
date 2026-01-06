//! Agent definitions and builder.

use crate::error::{AgentsError, Result};
use crate::handoff::Handoff;
use crate::model::{ModelProvider, ModelSettings};
use crate::openai::OpenAIProvider;
use crate::tool::Tool;
use std::sync::Arc;

/// An AI agent with instructions, tools, and handoffs.
#[derive(Clone)]
pub struct Agent {
    /// Name of the agent.
    pub name: String,
    /// Instructions for the agent.
    pub instructions: String,
    /// Model settings.
    pub model_settings: ModelSettings,
    /// Model provider.
    pub model_provider: Arc<dyn ModelProvider>,
    /// Tools available to the agent.
    pub tools: Vec<Arc<dyn Tool>>,
    /// Handoffs to other agents.
    pub handoffs: Vec<Handoff>,
    /// Whether to enable parallel tool calls.
    pub parallel_tool_calls: bool,
}

impl Agent {
    /// Create a new agent builder.
    pub fn builder() -> AgentBuilder {
        AgentBuilder::default()
    }

    /// Get all tool definitions (including handoffs as tools).
    pub fn get_tool_definitions(&self) -> Vec<serde_json::Value> {
        let mut definitions = Vec::new();

        // Add regular tools
        for tool in &self.tools {
            definitions.push(tool.to_openai_function());
        }

        // Add handoffs as tools
        for handoff in &self.handoffs {
            definitions.push(handoff.to_tool_definition());
        }

        definitions
    }

    /// Find a tool by name.
    pub fn find_tool(&self, name: &str) -> Option<&Arc<dyn Tool>> {
        self.tools.iter().find(|t| t.name() == name)
    }

    /// Find a handoff by tool call name.
    pub fn find_handoff(&self, tool_name: &str) -> Option<&Handoff> {
        self.handoffs
            .iter()
            .find(|h| h.matches_tool_call(tool_name))
    }
}

/// Builder for creating agents.
pub struct AgentBuilder {
    name: Option<String>,
    instructions: Option<String>,
    model_settings: ModelSettings,
    model_provider: Option<Arc<dyn ModelProvider>>,
    tools: Vec<Arc<dyn Tool>>,
    handoffs: Vec<Handoff>,
    parallel_tool_calls: bool,
}

impl Default for AgentBuilder {
    fn default() -> Self {
        Self {
            name: None,
            instructions: None,
            model_settings: ModelSettings::default(),
            model_provider: None,
            tools: Vec::new(),
            handoffs: Vec::new(),
            parallel_tool_calls: true,
        }
    }
}

impl AgentBuilder {
    /// Set the agent name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Set the agent instructions.
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Set the model.
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model_settings.model = model.into();
        self
    }

    /// Set the model settings.
    pub fn model_settings(mut self, settings: ModelSettings) -> Self {
        self.model_settings = settings;
        self
    }

    /// Set the model provider.
    pub fn model_provider(mut self, provider: Arc<dyn ModelProvider>) -> Self {
        self.model_provider = Some(provider);
        self
    }

    /// Add a tool.
    pub fn tool(mut self, tool: Arc<dyn Tool>) -> Self {
        self.tools.push(tool);
        self
    }

    /// Add multiple tools.
    pub fn tools(mut self, tools: Vec<Arc<dyn Tool>>) -> Self {
        self.tools.extend(tools);
        self
    }

    /// Add a handoff.
    pub fn handoff(mut self, handoff: Handoff) -> Self {
        self.handoffs.push(handoff);
        self
    }

    /// Add multiple handoffs.
    pub fn handoffs(mut self, handoffs: Vec<Handoff>) -> Self {
        self.handoffs.extend(handoffs);
        self
    }

    /// Set whether to enable parallel tool calls.
    pub fn parallel_tool_calls(mut self, enabled: bool) -> Self {
        self.parallel_tool_calls = enabled;
        self
    }

    /// Build the agent.
    pub fn build(self) -> Result<Agent> {
        let name = self
            .name
            .ok_or_else(|| AgentsError::InvalidConfiguration("Agent name is required".into()))?;

        let instructions = self.instructions.unwrap_or_default();

        let model_provider = self.model_provider.unwrap_or_else(|| {
            Arc::new(OpenAIProvider::new().expect("Failed to create OpenAI provider"))
        });

        Ok(Agent {
            name,
            instructions,
            model_settings: self.model_settings,
            model_provider,
            tools: self.tools,
            handoffs: self.handoffs,
            parallel_tool_calls: self.parallel_tool_calls,
        })
    }
}
