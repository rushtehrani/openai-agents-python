//! Result types for agent runs.

use crate::items::{Message, RunItem};
use crate::model::Usage;

/// Result of a complete agent run.
#[derive(Debug, Clone)]
pub struct RunResult {
    /// The final output message.
    final_output: String,
    /// All run items (messages, tool calls, etc.).
    items: Vec<RunItem>,
    /// Total token usage.
    usage: Usage,
    /// Number of turns taken.
    turns: usize,
    /// Final agent name.
    final_agent: String,
}

impl RunResult {
    /// Create a new run result.
    pub fn new(
        final_output: String,
        items: Vec<RunItem>,
        usage: Usage,
        turns: usize,
        final_agent: String,
    ) -> Self {
        Self {
            final_output,
            items,
            usage,
            turns,
            final_agent,
        }
    }

    /// Get the final output text.
    pub fn final_output(&self) -> &str {
        &self.final_output
    }

    /// Get all run items.
    pub fn items(&self) -> &[RunItem] {
        &self.items
    }

    /// Get the total usage statistics.
    pub fn usage(&self) -> &Usage {
        &self.usage
    }

    /// Get the number of turns taken.
    pub fn turns(&self) -> usize {
        self.turns
    }

    /// Get the final agent name.
    pub fn final_agent(&self) -> &str {
        &self.final_agent
    }

    /// Get all messages from the run.
    pub fn messages(&self) -> Vec<Message> {
        self.items
            .iter()
            .filter_map(|item| match item {
                RunItem::MessageOutput(msg) => Some(msg.clone()),
                _ => None,
            })
            .collect()
    }
}
