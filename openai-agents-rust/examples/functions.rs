//! Functions example - using tools with agents.
//!
//! Run with: cargo run --example functions

use openai_agents::{Agent, FunctionTool, Runner};
use serde_json::json;
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create a weather tool
    let get_weather = Arc::new(
        FunctionTool::builder("get_weather")
            .description("Get the current weather for a city")
            .parameters(json!({
                "type": "object",
                "properties": {
                    "city": {
                        "type": "string",
                        "description": "The city name"
                    }
                },
                "required": ["city"]
            }))
            .build(|args| async move {
                let city = args
                    .get("city")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown");
                Ok(format!("The weather in {} is sunny.", city).into())
            }),
    ) as Arc<dyn openai_agents::Tool>;

    // Create an agent with the tool
    let agent = Agent::builder()
        .name("Weather Agent")
        .instructions("You are a helpful weather assistant.")
        .tool(get_weather)
        .build()?;

    // Run the agent
    let result = Runner::new()
        .run(&agent, "What's the weather in Tokyo?")
        .await?;

    // Print the result
    println!("\n{}", result.final_output());
    println!("\nUsage: {} total tokens", result.usage().total_tokens);
    println!("Turns: {}", result.turns());

    Ok(())
}
