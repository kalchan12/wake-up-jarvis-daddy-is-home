use super::traits::{Tool, ToolResult};
use std::collections::HashMap;

/// Central registry of all available tools.
/// Tools are registered at startup and can be discovered by the AI layer,
/// preset commands, or the frontend. This follows the Registry pattern to
/// decouple tool discovery from tool execution.
pub struct ToolRegistry {
    tools: HashMap<&'static str, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    /// Register a tool, keyed by its name.
    pub fn register(&mut self, tool: Box<dyn Tool>) {
        let name = tool.name();
        log::info!("Registering tool: {}", name);
        self.tools.insert(name, tool);
    }

    /// Execute a tool by name. Returns an error result if the tool is unknown.
    pub fn execute(&self, name: &str, input: &str) -> ToolResult {
        match self.tools.get(name) {
            Some(tool) => tool.execute(input),
            None => ToolResult {
                success: false,
                message: format!("Unknown tool: {}", name),
                data: None,
            },
        }
    }

    /// List all registered tool names and descriptions.
    pub fn list_tools(&self) -> Vec<(&'static str, &'static str)> {
        self.tools
            .iter()
            .map(|(_, tool)| (tool.name(), tool.description()))
            .collect()
    }
}
