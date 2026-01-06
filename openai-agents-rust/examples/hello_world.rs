//! Hello World example - basic agent usage.
//!
//! Run with: cargo run --example hello_world

use openai_agents::{Agent, Runner};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create an agent
    let agent = Agent::builder()
        .name("Assistant")
        .instructions("You are a helpful assistant")
        .build()?;

    // Run the agent
    let result = Runner::new()
        .run(&agent, "Write a haiku about recursion in programming.")
        .await?;

    // Print the result
    println!("\n{}", result.final_output());
    println!("\nUsage: {} total tokens", result.usage().total_tokens);
    println!("Turns: {}", result.turns());

    Ok(())
}
