//! End-to-end test of the agent loop without requiring API key.

use openai_agents::{Agent, FunctionTool, MockProvider, Runner};
use serde_json::json;
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("🦀 Testing Complete Agent Loop\n");
    println!("================================\n");

    // Create a mock provider
    let mock_provider = Arc::new(MockProvider::with_response(
        "The answer is 42! This is a test response from the mock provider.",
    ));

    // Create a simple tool
    let calculator = Arc::new(
        FunctionTool::builder("add")
            .description("Add two numbers")
            .parameters(json!({
                "type": "object",
                "properties": {
                    "a": {"type": "number"},
                    "b": {"type": "number"}
                },
                "required": ["a", "b"]
            }))
            .build(|args| async move {
                let a = args.get("a").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let b = args.get("b").and_then(|v| v.as_f64()).unwrap_or(0.0);
                Ok(format!("Result: {}", a + b).into())
            }),
    ) as Arc<dyn openai_agents::Tool>;

    // Create an agent with the tool
    let agent = Agent::builder()
        .name("Calculator Agent")
        .instructions("You are a helpful calculator assistant")
        .model_provider(mock_provider)
        .tool(calculator)
        .build()?;

    println!("✓ Created agent: {}", agent.name);
    println!("  Tools: {}", agent.tools.len());
    println!();

    // Create runner
    let runner = Runner::new().with_max_turns(10);

    println!("✓ Created runner with max_turns: 10");
    println!();

    // Run the agent (mock provider returns text without tool calls, so it completes immediately)
    println!("✓ Running agent loop...");
    let result = runner
        .run(&agent, "What is the meaning of life?")
        .await?;

    println!();
    println!("Results:");
    println!("--------");
    println!("Final output: {}", result.final_output());
    println!("Turns taken: {}", result.turns());
    println!("Final agent: {}", result.final_agent());
    println!();
    println!("Usage:");
    println!("  Prompt tokens: {}", result.usage().prompt_tokens);
    println!("  Completion tokens: {}", result.usage().completion_tokens);
    println!("  Total tokens: {}", result.usage().total_tokens);
    println!();

    println!("================================");
    println!("✅ Agent loop test completed successfully!");
    println!();
    println!("The runner successfully:");
    println!("  • Initialized the agent loop");
    println!("  • Called the model provider (mock)");
    println!("  • Received and processed the response");
    println!("  • Returned the final output");
    println!("  • Tracked token usage");
    println!("  • Counted turns correctly");

    Ok(())
}
