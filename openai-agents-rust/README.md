# OpenAI Agents SDK - Rust Implementation

A Rust implementation of the OpenAI Agents SDK, providing a lightweight yet powerful framework for building multi-agent workflows.

## Features

- **Agents**: LLMs configured with instructions, tools, and handoffs
- **Handoffs**: Transfer control between specialized agents
- **Tools**: Async function tools that agents can call
- **Runner**: Execute agent loops until completion
- **OpenAI Integration**: Full support for OpenAI's Chat Completions API
- **Type Safety**: Leverages Rust's strong type system for reliability
- **Async/Await**: Built on Tokio for high-performance async operations

## Quick Start

### Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
openai-agents = { path = "./openai-agents-rust" }
tokio = { version = "1.42", features = ["full"] }
```

### Hello World Example

```rust
use openai_agents::{Agent, Runner};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let agent = Agent::builder()
        .name("Assistant")
        .instructions("You are a helpful assistant")
        .build()?;

    let result = Runner::new()
        .run(&agent, "Write a haiku about recursion in programming.")
        .await?;

    println!("{}", result.final_output());
    Ok(())
}
```

### Environment Setup

Set your OpenAI API key:

```bash
export OPENAI_API_KEY="your-api-key-here"
```

## Examples

Run the included examples:

```bash
# Hello world
cargo run --example hello_world

# Handoffs between agents
cargo run --example handoffs

# Using function tools
cargo run --example functions
```

## Architecture

### Core Components

- **`Agent`**: Represents an AI agent with instructions, tools, and handoffs
- **`Runner`**: Executes the agent loop, handling tool calls and handoffs
- **`Tool`**: Trait for implementing custom tools
- **`FunctionTool`**: Built-in tool implementation using async functions
- **`Handoff`**: Mechanism for transferring control between agents
- **`ModelProvider`**: Abstraction for LLM providers (OpenAI, etc.)

### Agent Loop

1. Call the LLM with current message history
2. Process the response:
   - If no tool calls → return final output
   - If tool calls → execute tools and add results to history
   - If handoff → switch to target agent
3. Repeat until final output or max turns reached

## Comparison with Python SDK

This Rust implementation provides equivalent core functionality to the Python SDK:

| Feature | Python SDK | Rust SDK | Status |
|---------|-----------|----------|--------|
| Basic Agents | ✅ | ✅ | Complete |
| Tool Calling | ✅ | ✅ | Complete |
| Handoffs | ✅ | ✅ | Complete |
| OpenAI Integration | ✅ | ✅ | Complete |
| Streaming | ✅ | 🚧 | Planned |
| Sessions/Memory | ✅ | 🚧 | Planned |
| Guardrails | ✅ | 🚧 | Planned |
| Tracing | ✅ | 🚧 | Planned |
| MCP Support | ✅ | 🚧 | Planned |
| Real-time/Voice | ✅ | 🚧 | Planned |

## Performance Benefits

Rust provides several advantages over Python:

- **Speed**: Compiled native code vs interpreted Python
- **Memory Efficiency**: Zero-cost abstractions and no GC pauses
- **Concurrency**: Safe concurrent execution with no GIL
- **Type Safety**: Compile-time guarantees prevent runtime errors
- **Small Footprint**: Minimal runtime dependencies

## Development

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

## License

MIT License - Same as the Python SDK

## Contributing

This is a Rust port of the OpenAI Agents Python SDK. For contributing guidelines, see the main repository.
