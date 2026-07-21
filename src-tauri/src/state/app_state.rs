use crate::ai::manager::AIManager;
use crate::config::Settings;
use crate::events::bus::EventBus;
use crate::tools::registry::ToolRegistry;

/// Central application state injected into Tauri commands.
/// Rather than relying on global statics, an instance of this struct is
/// created at startup and passed to every command handler. This makes
/// dependencies explicit and simplifies testing.
pub struct AppState {
    pub settings: Settings,
    pub ai_manager: AIManager,
    pub tool_registry: ToolRegistry,
    pub event_bus: EventBus,
    /// TODO: Add voice system state, conversation history, etc.
    pub conversation_history: Vec<ConversationEntry>,
}

/// A single entry in the conversation log.
#[derive(Debug, Clone)]
pub struct ConversationEntry {
    pub role: String,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl AppState {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            ai_manager: AIManager::new(),
            tool_registry: ToolRegistry::new(),
            event_bus: EventBus::new(64),
            conversation_history: Vec::new(),
        }
    }
}
