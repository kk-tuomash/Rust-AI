### Project Goal
- Build the Most Advanced AI Agent Backend Ever
- I want the backend to be ABSOLUTELY PERFECT, the best AI agent ever made with a rich feature set (but not bloat)!
- I don't care about frontend (or sdk) at the moment - focus on the backend only

### Quality
- Always keep the code and the codebase clean and well structured. Follow best practices, avoid useless bloat, do not make partial implementations or other boilerplate code but always proper and full implementations, always clean all unused/deprecated code and files...
- Always fix all issues and make sure the code works!
- Don't rush, take your time to do it right

### How to work
- Use "plan"-"implement"-"make tests"-"test"-"fix issues"-"update documentation"-"do quality check/validation"-"git commit" loop when working to get high quality code and to keep focused on important things.
- Make sure you know what we are doing, how we are doing it, what has already been done, how it has been done, what design decisions have been made, and what we should do next before starting to work. Ask clarifying questions if needed.
- When you make changes, always update the documentation to reflect the changes and commit everything to git.

### Core Principles
1. **Performance First**: Zero-cost abstractions, async I/O, minimal allocations
2. **Correctness**: Comprehensive testing, type safety, error handling
3. **Feature Rich**: Every capability OpenCode has + more
4. **Production Ready**: Observability, metrics, graceful degradation
5. **Extensible**: Easy to add providers, tools, agents

### Features Needed
- Agents, sub-agents, multi-agent systems
- Context management and memory (important for long-running conversations, make efficient)
- State management (important for long-running conversations, make efficient)
- Conversation history and tracking (sessions)
- Tool integration and execution
- Model provider support (OpenAI, Anthropic, Z.ai, Grok, Google, etc.)
- Allow the use of existing subscriptions for model providers (OpenAI, Anthropic, etc.)
- Local models (Ollama, llama-cpp, etc.)
- Streaming and async operations
- Error handling and retries
- Graceful degradation
- Easy to add providers, tools, agents
- Workflows, commands, agents, skills, tools
- Remote execution capabilities (ssh to remote machines, execute tools there and get results back)
- Progress tracking and status updates
- Handle multi-agent systems (multiple agents working together) efficiently, share only necessary context to each agent to save context size
- Parallel agent execution

## Provider Implementations

### Z.ai Provider
- **Base URL (General)**: `https://api.z.ai/api/paas/v4`
- **Base URL (Coding)**: `https://api.z.ai/api/coding/paas/v4`
- **Models Supported**: GLM-4.7, GLM-4.6V, GLM-4.6B
- **OpenAI Compatibility**: Fully compatible with OpenAI SDK and API format
- **Features**:
  - Tool calling
  - Streaming responses
  - Function calling
  - JSON mode
  - System messages
  - Tool results
  - Support for both general and coding endpoints
- **Context Windows**: 128K tokens for all GLM models
- **Implementation Status**: ✅ Complete (Week 8)
