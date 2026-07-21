use serde::{Deserialize, Serialize};
use std::fmt;

/// Common result returned by every tool execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub message: String,
    pub data: Option<String>,
}

/// Every tool must implement this trait.
/// Tools are registered in the `ToolRegistry` and called by the AI or by
/// preset command handlers. This uniform interface keeps the system extensible.
pub trait Tool: Send + Sync {
    /// Unique identifier for the tool (e.g. "browser", "terminal").
    fn name(&self) -> &'static str;

    /// Human-readable description of what the tool does.
    fn description(&self) -> &'static str;

    /// Execute the tool with the given input.
    /// The input format is tool-specific but should be documented per tool.
    fn execute(&self, input: &str) -> ToolResult;
}

impl fmt::Debug for dyn Tool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tool")
            .field("name", &self.name())
            .field("description", &self.description())
            .finish()
    }
}
