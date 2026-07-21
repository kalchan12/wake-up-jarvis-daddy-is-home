use super::provider::{AIError, AIProvider, ChatParams, ChatResult, ProviderKind};
use std::collections::HashMap;

/// Central registry for AI providers.
/// Providers are registered at startup and selected by kind at runtime.
/// This decouples the rest of the application from any specific AI backend.
pub struct AIManager {
    providers: HashMap<ProviderKind, Box<dyn AIProvider>>,
    active_provider: Option<ProviderKind>,
}

impl AIManager {
    pub fn new() -> Self {
        Self {
            providers: HashMap::new(),
            active_provider: None,
        }
    }

    /// Register a new provider implementation.
    pub fn register(&mut self, provider: Box<dyn AIProvider>) {
        let kind = provider.kind();
        log::info!("Registering AI provider: {:?}", kind);
        self.providers.insert(kind, provider);
    }

    /// Set which provider is currently active.
    pub fn set_active(&mut self, kind: ProviderKind) -> Result<(), AIError> {
        if self.providers.contains_key(&kind) {
            self.active_provider = Some(kind);
            Ok(())
        } else {
            Err(AIError::ProviderNotAvailable(format!(
                "{:?} is not registered",
                kind
            )))
        }
    }

    /// Forward a chat request to the active provider.
    /// TODO: Wire this to the actual provider implementation.
    pub fn chat(&self, params: ChatParams) -> Result<ChatResult, AIError> {
        match &self.active_provider {
            Some(kind) => match self.providers.get(kind) {
                Some(provider) => provider.chat(params),
                None => Err(AIError::ProviderNotAvailable(format!(
                    "{:?} not found",
                    kind
                ))),
            },
            None => Err(AIError::ProviderNotAvailable(
                "No active provider set".into(),
            )),
        }
    }

    pub fn active_provider(&self) -> Option<&ProviderKind> {
        self.active_provider.as_ref()
    }
}

/// Placeholder provider for development / testing.
/// Returns a canned response so the rest of the system can be exercised.
pub struct OpenCodeProvider;

impl AIProvider for OpenCodeProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::OpenCode
    }

    fn chat(&self, _params: ChatParams) -> Result<ChatResult, AIError> {
        // TODO: Implement actual HTTP call to OpenCode API
        Ok(ChatResult {
            content: "Placeholder response from OpenCode provider".into(),
            model: "opencode-dev".into(),
            tokens_used: None,
        })
    }
}

/// Placeholder for the OpenRouter provider.
pub struct OpenRouterProvider;

impl AIProvider for OpenRouterProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::OpenRouter
    }

    fn chat(&self, _params: ChatParams) -> Result<ChatResult, AIError> {
        // TODO: Implement actual HTTP call to OpenRouter API
        Ok(ChatResult {
            content: "Placeholder response from OpenRouter provider".into(),
            model: "openrouter-dev".into(),
            tokens_used: None,
        })
    }
}
