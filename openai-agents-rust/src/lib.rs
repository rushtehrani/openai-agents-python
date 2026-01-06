//! OpenAI Agents SDK - Rust implementation
//!
//! A lightweight yet powerful framework for building multi-agent workflows.
//!
//! # Core Concepts
//!
//! - **Agents**: LLMs configured with instructions, tools, guardrails, and handoffs
//! - **Handoffs**: Transfer control between agents
//! - **Tools**: Functions that agents can call
//! - **Runner**: Execute agent loops until completion
//! - **Sessions**: Conversation history management
//! - **Tracing**: Built-in tracking of agent runs
//!
//! # Example
//!
//! ```no_run
//! use openai_agents::{Agent, Runner};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let agent = Agent::builder()
//!         .name("Assistant")
//!         .instructions("You are a helpful assistant")
//!         .build()?;
//!
//!     let result = Runner::new()
//!         .run(&agent, "Write a haiku about recursion in programming.")
//!         .await?;
//!
//!     println!("{}", result.final_output());
//!     Ok(())
//! }
//! ```

pub mod agent;
pub mod error;
pub mod handoff;
pub mod items;
pub mod model;
pub mod openai;
pub mod result;
pub mod runner;
pub mod tool;
pub mod tracing_impl;

// Mock provider for testing
#[cfg(any(test, feature = "testing"))]
pub mod mock_provider;

// Re-exports for convenience
pub use agent::{Agent, AgentBuilder};
pub use error::{AgentsError, Result};
pub use handoff::Handoff;
pub use items::{Message, MessageRole, RunItem};
pub use model::{Model, ModelProvider, ModelSettings};
pub use openai::OpenAIProvider;
pub use result::RunResult;
pub use runner::Runner;
pub use tool::{FunctionTool, Tool, ToolOutput};

// Re-export mock provider for testing
#[cfg(any(test, feature = "testing"))]
pub use mock_provider::MockProvider;

/// SDK version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
