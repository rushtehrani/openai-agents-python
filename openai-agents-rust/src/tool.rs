//! Tool definitions and implementations.

use crate::error::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

/// Output from a tool execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolOutput {
    /// Text output.
    Text(String),
    /// JSON output.
    Json(Value),
}

impl From<String> for ToolOutput {
    fn from(s: String) -> Self {
        ToolOutput::Text(s)
    }
}

impl From<&str> for ToolOutput {
    fn from(s: &str) -> Self {
        ToolOutput::Text(s.to_string())
    }
}

impl From<Value> for ToolOutput {
    fn from(v: Value) -> Self {
        ToolOutput::Json(v)
    }
}

impl ToolOutput {
    /// Convert to a string representation.
    pub fn to_string(&self) -> String {
        match self {
            ToolOutput::Text(s) => s.clone(),
            ToolOutput::Json(v) => serde_json::to_string(v).unwrap_or_default(),
        }
    }
}

/// Trait for tools that agents can call.
#[async_trait]
pub trait Tool: Send + Sync {
    /// Name of the tool.
    fn name(&self) -> &str;

    /// Description of the tool.
    fn description(&self) -> &str;

    /// JSON schema for the tool parameters.
    fn parameters_schema(&self) -> Value;

    /// Execute the tool with the given arguments.
    async fn execute(&self, arguments: HashMap<String, Value>) -> Result<ToolOutput>;

    /// Convert to OpenAI function definition format.
    fn to_openai_function(&self) -> Value {
        serde_json::json!({
            "type": "function",
            "function": {
                "name": self.name(),
                "description": self.description(),
                "parameters": self.parameters_schema(),
            }
        })
    }
}

/// Type for async function tools.
type AsyncFn = Box<
    dyn Fn(HashMap<String, Value>) -> Pin<Box<dyn Future<Output = Result<ToolOutput>> + Send>>
        + Send
        + Sync,
>;

/// A function-based tool implementation.
pub struct FunctionTool {
    name: String,
    description: String,
    parameters_schema: Value,
    function: AsyncFn,
}

impl FunctionTool {
    /// Create a new function tool builder.
    pub fn builder(name: impl Into<String>) -> FunctionToolBuilder {
        FunctionToolBuilder {
            name: name.into(),
            description: None,
            parameters_schema: None,
        }
    }
}

#[async_trait]
impl Tool for FunctionTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn parameters_schema(&self) -> Value {
        self.parameters_schema.clone()
    }

    async fn execute(&self, arguments: HashMap<String, Value>) -> Result<ToolOutput> {
        (self.function)(arguments).await
    }
}

/// Builder for function tools.
pub struct FunctionToolBuilder {
    name: String,
    description: Option<String>,
    parameters_schema: Option<Value>,
}

impl FunctionToolBuilder {
    /// Set the description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the parameters schema.
    pub fn parameters(mut self, schema: Value) -> Self {
        self.parameters_schema = Some(schema);
        self
    }

    /// Build the function tool with an async function.
    pub fn build<F, Fut>(self, f: F) -> FunctionTool
    where
        F: Fn(HashMap<String, Value>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<ToolOutput>> + Send + 'static,
    {
        FunctionTool {
            name: self.name,
            description: self.description.unwrap_or_default(),
            parameters_schema: self.parameters_schema.unwrap_or_else(|| {
                serde_json::json!({
                    "type": "object",
                    "properties": {},
                })
            }),
            function: Box::new(move |args| Box::pin(f(args))),
        }
    }
}

/// Helper macro to create a simple function tool.
#[macro_export]
macro_rules! function_tool {
    ($name:expr, $description:expr, $params:expr, $f:expr) => {
        $crate::tool::FunctionTool::builder($name)
            .description($description)
            .parameters($params)
            .build($f)
    };
}
