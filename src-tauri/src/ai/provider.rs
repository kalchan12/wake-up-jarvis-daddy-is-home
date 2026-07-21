use serde::{Deserialize, Serialize};

/// Identifier for each supported AI provider.
/// Add new variants as new backends are integrated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProviderKind {
    OpenCode,
    OpenRouter,
    OpenAI,
    Anthropic,
    Ollama,
}

/// Represents a single message in a conversation turn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

/// Parameters passed to the chat completion call.
#[derive(Debug, Clone)]
pub struct ChatParams {
    pub messages: Vec<Message>,
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
}

/// Standardised result returned by any provider.
#[derive(Debug, Clone)]
pub struct ChatResult {
    pub content: String,
    pub model: String,
    pub tokens_used: Option<u32>,
}

/// Every AI provider must implement this trait.
/// New providers (OpenAI, Anthropic, Ollama, …) implement this trait and
/// are registered in the AI manager via `register_provider`.
pub trait AIProvider: Send + Sync {
    fn kind(&self) -> ProviderKind;
    /// TODO: Implement actual HTTP call to the provider's API.
    fn chat(&self, params: ChatParams) -> Result<ChatResult, AIError>;
}

/// Reusable error type for AI operations — avoids panics.
#[derive(Debug, thiserror::Error)]
pub enum AIError {
    #[error("Provider not available: {0}")]
    ProviderNotAvailable(String),
    #[error("API request failed: {0}")]
    RequestFailed(String),
    #[error("Rate limit exceeded")]
    RateLimited,
}
