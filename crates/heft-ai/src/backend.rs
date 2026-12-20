//! What runs the assistant's turns: the in-process engine with an API key (DeepSeek directly, or OpenAI,
//! Anthropic, OpenRouter and any OpenAI-compatible address through the engine's pi-ai route), or a coding
//! agent already installed and signed in on the computer (Claude Code, Codex), driven headless. The choice
//! and the agents are the shared crate dsh-agents, the providers dsh-app.

pub use dsh_agents::{AgentModel, Backend, Harness, Via, resolve};
pub use dsh_app::providers::{ApiConf, ApiProvider, PROVIDERS, ProviderInfo};
