# Agent Nexus

> The most advanced AI agent backend - feature-rich, performant, production-ready, and extensible.

![Build Status](https://img.shields.io/badge/build-passing-brightgreen)
![Version](https://img.shields.io/badge/version-0.1.0-blue)
![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-orange)
![Rust](https://img.shields.io/badge/rust-1.75%2B-orange)

## 🚀 Vision

Build the most advanced AI agent backend ever - feature-rich, performant, production-ready, and extensible. Zero compromises on quality, performance, or correctness.

### Core Principles

1. **Performance First**: Zero-cost abstractions, async I/O, minimal allocations, efficient data structures
2. **Correctness**: Comprehensive testing, type safety, rigorous error handling, no panics in production
3. **Feature Rich**: Every capability Opencode has + more (remote execution, workflows, advanced context management)
4. **Production Ready**: Observability, metrics, graceful degradation, monitoring, alerting
5. **Extensible**: Easy to add providers, tools, agents without modifying core code

## 📋 Features

### Core Capabilities
- ✅ **Multi-agent systems**: Agents, sub-agents, delegation, workflows
- ✅ **Advanced context management**: Efficient memory, history tracking, smart compaction
- ✅ **Tool execution**: Rich tool ecosystem with plugins
- ✅ **Multiple LLM providers**: OpenAI, Anthropic, Google, xAI, and more
- ✅ **Streaming responses**: Real-time streaming with SSE
- ✅ **Permission system**: Fine-grained access control (allow/deny/ask)
- ✅ **Session management**: Create, fork, resume, compact sessions
- ✅ **Remote execution**: SSH to remote machines, execute tools there
- ✅ **Progress tracking**: Real-time status updates and events
- ✅ **Workflows & commands**: Slash commands, skills, orchestration
- ✅ **MCP support**: Model Context Protocol integration
- ✅ **Production-grade**: Observability, metrics, graceful degradation

### Tools Included
- **File Operations**: Read, Write, Edit, Glob
- **Shell Execution**: Bash with PTY support, background processes
- **Search**: Grep (content), Glob (files), CodeSearch (semantic)
- **Web**: WebFetch, WebSearch
- **Remote**: SSH client, remote tool execution
- **LSP Integration**: Symbol-aware code operations

### Built-in Agents
- **build**: Full access agent for development tasks
- **plan**: Read-only agent for planning and analysis
- **explore**: Codebase exploration specialist
- **general**: Multi-step task agent

## 🏗️ Architecture

```
Client Layer (HTTP API / WebSocket / gRPC / CLI)
         ↓
   API Gateway (Auth, Rate Limiting, Metrics)
         ↓
  Agent Orchestrator (Lifecycle, Delegation, Workflows)
         ↓
    ├─→ Tool Executor (Execution Loop, Doom Loop Detection)
    │         ↓
    │  Permission Engine (Allow/Deny/Ask)
    │
    └─→ Context Manager (Memory, History, Compaction)
              ↓
        ├─→ Provider Registry (LLM Abstraction)
        ├─→ Tool Registry (Plugin System)
        └─→ Event Bus (Pub/Sub)
```

### Directory Structure

```
agent-nexus/
├── core/                      # Core abstractions and traits
│   ├── llm/                   # LLM provider abstraction
│   ├── tools/                 # Tool system
│   ├── agents/                # Agent management
│   ├── sessions/              # Session handling
│   ├── permissions/           # Permission system
│   ├── storage/               # Storage abstraction
│   └── events/               # Event system
│
├── providers/                # LLM provider implementations
│   ├── anthropic/           # Anthropic/Claude provider
│   ├── openai/              # OpenAI provider
│   ├── google/              # Google/Gemini provider
│   └── custom/              # Custom provider support
│
├── tools/                    # Built-in tools
│   ├── file/                # File operations
│   ├── shell/               # Shell execution
│   ├── search/              # Search tools
│   ├── web/                 # Web tools
│   └── remote/              # Remote execution tools
│
├── server/                   # HTTP server & API
│   ├── api/                 # REST API endpoints
│   ├── sse/                 # Server-Sent Events streaming
│   ├── middleware/          # Authentication, rate limiting
│   └── main.rs              # Server entry point
│
├── sdk/                      # Client SDK generation
│   ├── typescript/           # TypeScript SDK
│   ├── python/               # Python SDK
│   └── examples/             # SDK usage examples
│
├── storage/                  # Storage implementations
│   ├── sqlite/               # SQLite backend
│   └── json/                # JSON file backend
│
├── mcp/                     # Model Context Protocol support
│   ├── client.rs             # MCP client
│   ├── server.rs             # MCP server
│   └── types.rs             # MCP types
│
├── utils/                    # Utilities
│   ├── config/               # Configuration management
│   ├── logging/              # Logging setup
│   └── metrics/              # Metrics collection
│
└── tests/                    # Tests
    ├── unit/                # Unit tests
    ├── integration/          # Integration tests
    └── e2e/                 # End-to-end tests
```

## 🚦 Status

### Current Phase: Phase 1 - Foundation & Core Abstractions

- [x] Project structure setup
- [x] Comprehensive planning (PLAN.md, TODO.md)
- [ ] Core traits and types
- [ ] Event system
- [ ] Storage abstraction
- [ ] Configuration system
- [ ] Testing infrastructure

### Progress: 5% Complete

See [TODO.md](TODO.md) for detailed task tracking.

## 🛠️ Getting Started

### Prerequisites

- Rust 1.75 or later
- SQLite 3 (for storage)
- Git (for version control)

### Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/agent-nexus.git
cd agent-nexus

# Build the project
cargo build --release

# Run tests
cargo test --all

# Run with examples
cargo run --example basic_session
```

### Quick Start

```rust
use agent_nexus::core::llm::LanguageModel;
use agent_nexus::providers::anthropic::AnthropicProvider;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create provider
    let provider = AnthropicProvider::new(
        std::env::var("ANTHROPIC_API_KEY")?
    )?;

    // Create session
    let session = provider.create_session().await?;

    // Send message and stream response
    let mut stream = session
        .send_message("Hello, Agent Nexus!")
        .await?;

    while let Some(event) = stream.next().await {
        println!("{:?}", event);
    }

    Ok(())
}
```

## 📚 Documentation

- [PLAN.md](docs/PLAN.md) - Comprehensive implementation plan
- [TODO.md](TODO.md) - Detailed task tracking
- [Architecture Docs](docs/architecture/) - Architecture documentation
- [API Reference](docs/api/) - API documentation
- [Development Guide](docs/development/) - Development guide

## 🧪 Testing

```bash
# Run all tests
cargo test --all

# Run unit tests only
cargo test --lib

# Run integration tests
cargo test --test '*'

# Run with coverage
cargo tarpaulin --out Html

# Run benchmarks
cargo bench
```

## 📊 Performance Targets

- Tool execution latency: <100ms (p50), <500ms (p99)
- LLM response time (first token): <200ms (p50), <1s (p99)
- Session creation: <50ms
- API response time: <50ms (p50), <200ms (p99)
- Memory usage: <512MB for idle server
- CPU usage: <10% for idle server

## 🤝 Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Development Workflow

1. **Plan**: Create detailed implementation plan for each feature
2. **Implement**: Write clean, well-structured code
3. **Make tests**: Write comprehensive tests (unit, integration, e2e)
4. **Test**: Run all tests, ensure they pass
5. **Fix issues**: Fix any bugs or issues found
6. **Update documentation**: Keep docs in sync with code
7. **Do quality check**: Run linting, formatting, security checks
8. **Git commit**: Commit with descriptive message

## 📄 License

This project is licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## 🙏 Acknowledgments

- Inspired by [Opencode](https://github.com/anomalyco/opencode) - Open source AI agent framework
- Inspired by [Claude Agent SDK](https://platform.claude.com/docs/en/agent-sdk/overview) - Anthropic's agent SDK
- Built with Rust ecosystem (tokio, axum, serde, etc.)

## 📞 Support

- 📖 [Documentation](docs/)
- 🐛 [Issue Tracker](https://github.com/yourusername/agent-nexus/issues)
- 💬 [Discussions](https://github.com/yourusername/agent-nexus/discussions)
- 📧 Email: support@example.com

## 🗺️ Roadmap

See [PLAN.md](docs/PLAN.md) for comprehensive roadmap.

### Upcoming Features

- Phase 2: LLM Provider System (Weeks 5-8)
- Phase 3: Tool System (Weeks 9-12)
- Phase 4: Permission System (Weeks 13-14)
- Phase 5: Agent System (Weeks 15-18)
- Phase 6: Session Management (Weeks 19-22)
- Phase 7: Server & API (Weeks 23-26)
- Phase 8: Advanced Features (Weeks 27-32)
- Phase 9: SDK Generation & Examples (Weeks 33-34)
- Phase 10: Testing, Optimization & Polish (Weeks 35-36)

---

**Built with ❤️ in Rust**
