//! Handoffs example - transferring between agents.
//!
//! Run with: cargo run --example handoffs

use openai_agents::{Agent, Handoff, Runner};
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create specialized agents
    let spanish_agent = Arc::new(
        Agent::builder()
            .name("Spanish agent")
            .instructions("You only speak Spanish.")
            .build()?,
    );

    let english_agent = Arc::new(
        Agent::builder()
            .name("English agent")
            .instructions("You only speak English.")
            .build()?,
    );

    // Create triage agent with handoffs
    let triage_agent = Agent::builder()
        .name("Triage agent")
        .instructions("Handoff to the appropriate agent based on the language of the request.")
        .handoff(Handoff::new("Spanish agent").with_description("Transfer to Spanish speaker"))
        .handoff(Handoff::new("English agent").with_description("Transfer to English speaker"))
        .build()?;

    // Create runner and register all agents
    let runner = Runner::new()
        .with_agent(spanish_agent)
        .with_agent(english_agent);

    // Run the triage agent
    let result = runner.run(&triage_agent, "Hola, ¿cómo estás?").await?;

    // Print the result
    println!("\n{}", result.final_output());
    println!("\nFinal agent: {}", result.final_agent());
    println!("Usage: {} total tokens", result.usage().total_tokens);
    println!("Turns: {}", result.turns());

    Ok(())
}
