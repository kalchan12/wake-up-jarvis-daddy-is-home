use serde::{Deserialize, Serialize};

/// Application-wide events used to decouple modules.
/// Instead of direct method calls, components emit events and listeners react.
/// This keeps the system loosely coupled and easier to extend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AppEvent {
    // AI events
    AiStarted,
    AiFinished,
    // Tool events
    ToolStarted { tool: String },
    ToolFinished { tool: String, success: bool },
    // Voice events
    VoiceStarted,
    VoiceEnded,
    Listening,
    Speaking,
    // Error events
    Error { source: String, message: String },
}

/// A simple in-memory event bus using Tokio broadcast channels.
/// TODO: Replace with a more sophisticated system if needed (e.g. Tauri events).
pub struct EventBus {
    sender: tokio::sync::broadcast::Sender<AppEvent>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = tokio::sync::broadcast::channel(capacity);
        Self { sender }
    }

    /// Publish an event to all subscribers.
    pub fn emit(&self, event: AppEvent) {
        log::debug!("Event: {:?}", event);
        let _ = self.sender.send(event);
    }

    /// Subscribe to events.
    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<AppEvent> {
        self.sender.subscribe()
    }
}
