//! Runner for executing agent loops.

use crate::agent::Agent;
use crate::error::{AgentsError, Result};
use crate::items::{
    HandoffCallItem, HandoffOutputItem, Message, MessageRole, RunItem,
    ToolCallItem, ToolCallOutputItem,
};
use crate::model::Usage;
use crate::result::RunResult;
use crate::tracing_impl::Trace;
use std::collections::HashMap;
use std::sync::Arc;

/// Default maximum number of turns in the agent loop.
const DEFAULT_MAX_TURNS: usize = 100;

/// Runner for executing agents.
pub struct Runner {
    max_turns: usize,
    agents: HashMap<String, Arc<Agent>>,
}

impl Runner {
    /// Create a new runner with default settings.
    pub fn new() -> Self {
        Self {
            max_turns: DEFAULT_MAX_TURNS,
            agents: HashMap::new(),
        }
    }

    /// Set the maximum number of turns.
    pub fn with_max_turns(mut self, max_turns: usize) -> Self {
        self.max_turns = max_turns;
        self
    }

    /// Register an agent for use in handoffs.
    pub fn with_agent(mut self, agent: Arc<Agent>) -> Self {
        self.agents.insert(agent.name.clone(), agent);
        self
    }

    /// Register multiple agents.
    pub fn with_agents(mut self, agents: Vec<Arc<Agent>>) -> Self {
        for agent in agents {
            self.agents.insert(agent.name.clone(), agent);
        }
        self
    }

    /// Run an agent synchronously (blocks current thread).
    pub fn run_sync(&self, agent: &Agent, input: impl Into<String>) -> Result<RunResult> {
        tokio::runtime::Runtime::new()?.block_on(self.run(agent, input))
    }

    /// Run an agent asynchronously.
    pub async fn run(&self, agent: &Agent, input: impl Into<String>) -> Result<RunResult> {
        let input_text = input.into();

        // Initialize message history
        let mut messages: Vec<Message> = vec![
            Message::system(&agent.instructions),
            Message::user(input_text),
        ];

        // Track usage and items
        let mut total_usage = Usage {
            prompt_tokens: 0,
            completion_tokens: 0,
            total_tokens: 0,
        };
        let mut items: Vec<RunItem> = Vec::new();
        let mut current_agent = agent.clone();
        let mut turns = 0;

        // Initialize tracing
        let _trace = Trace::new();

        // Agent loop
        loop {
            if turns >= self.max_turns {
                return Err(AgentsError::MaxTurnsExceeded(self.max_turns));
            }
            turns += 1;

            // Get tool definitions
            let tool_defs = current_agent.get_tool_definitions();
            let tools = if tool_defs.is_empty() {
                None
            } else {
                Some(tool_defs.as_slice())
            };

            // Call the model
            let response = current_agent
                .model_provider
                .call(&messages, &current_agent.model_settings, tools)
                .await?;

            // Update usage
            if let Some(usage) = &response.usage {
                total_usage.prompt_tokens += usage.prompt_tokens;
                total_usage.completion_tokens += usage.completion_tokens;
                total_usage.total_tokens += usage.total_tokens;
            }

            // Add assistant message to history
            messages.push(response.message.clone());

            // Check if we have tool calls
            if let Some(tool_calls) = &response.message.tool_calls {
                if tool_calls.is_empty() {
                    // No tool calls, this is the final output
                    let final_output = response
                        .message
                        .text()
                        .unwrap_or("")
                        .to_string();

                    items.push(RunItem::MessageOutput(response.message.clone()));

                    return Ok(RunResult::new(
                        final_output,
                        items,
                        total_usage,
                        turns,
                        current_agent.name.clone(),
                    ));
                }

                // Process tool calls
                for tool_call in tool_calls {
                    let tool_name = &tool_call.function.name;

                    // Check if it's a handoff
                    if let Some(handoff) = current_agent.find_handoff(tool_name) {
                        let handoff_name = handoff.name.clone();

                        // Record handoff call
                        items.push(RunItem::HandoffCall(HandoffCallItem {
                            id: tool_call.id.clone(),
                            agent_name: handoff_name.clone(),
                        }));

                        // Find the target agent
                        let target_agent = self
                            .agents
                            .get(&handoff_name)
                            .ok_or_else(|| {
                                AgentsError::AgentNotFound(format!(
                                    "Agent '{}' not found for handoff",
                                    handoff_name
                                ))
                            })?
                            .clone();

                        // Record handoff output
                        items.push(RunItem::HandoffOutput(HandoffOutputItem {
                            id: tool_call.id.clone(),
                            agent_name: handoff_name.clone(),
                        }));

                        // Switch to the new agent
                        current_agent = (*target_agent).clone();

                        // Add handoff confirmation to messages
                        messages.push(Message::tool(
                            &tool_call.id,
                            format!("Transferred to {}", handoff_name),
                        ));

                        // Update system message with new agent's instructions
                        if !messages.is_empty() && messages[0].role == MessageRole::System {
                            messages[0] = Message::system(&current_agent.instructions);
                        }
                    } else {
                        // Regular tool call
                        let args: HashMap<String, serde_json::Value> =
                            serde_json::from_str(&tool_call.function.arguments).unwrap_or_default();

                        items.push(RunItem::ToolCall(ToolCallItem {
                            id: tool_call.id.clone(),
                            name: tool_name.clone(),
                            arguments: args.clone(),
                        }));

                        // Execute the tool
                        let tool = current_agent
                            .find_tool(tool_name)
                            .ok_or_else(|| AgentsError::ToolError(format!("Tool '{}' not found", tool_name)))?;

                        let output = match tool.execute(args).await {
                            Ok(output) => {
                                let output_str = output.to_string();
                                items.push(RunItem::ToolCallOutput(ToolCallOutputItem {
                                    id: tool_call.id.clone(),
                                    output: output_str.clone(),
                                    success: true,
                                }));
                                output_str
                            }
                            Err(e) => {
                                let error_msg = format!("Tool error: {}", e);
                                items.push(RunItem::ToolCallOutput(ToolCallOutputItem {
                                    id: tool_call.id.clone(),
                                    output: error_msg.clone(),
                                    success: false,
                                }));
                                error_msg
                            }
                        };

                        // Add tool result to messages
                        messages.push(Message::tool(&tool_call.id, output));
                    }
                }
            } else {
                // No tool calls, this is the final output
                let final_output = response
                    .message
                    .text()
                    .unwrap_or("")
                    .to_string();

                items.push(RunItem::MessageOutput(response.message));

                return Ok(RunResult::new(
                    final_output,
                    items,
                    total_usage,
                    turns,
                    current_agent.name.clone(),
                ));
            }
        }
    }
}

impl Default for Runner {
    fn default() -> Self {
        Self::new()
    }
}
