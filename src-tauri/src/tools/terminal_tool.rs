use super::traits::{Tool, ToolResult};

pub struct TerminalTool;

impl Tool for TerminalTool {
    fn name(&self) -> &'static str {
        "terminal"
    }

    fn description(&self) -> &'static str {
        "Execute a shell command. Input: a shell command string. Use with caution."
    }

    fn execute(&self, input: &str) -> ToolResult {
        if input.trim().is_empty() {
            return ToolResult {
                success: false,
                message: "No command provided".into(),
                data: None,
            };
        }

        // TODO: Implement with proper sandboxing and output capture.
        // For now, this is a placeholder that logs the intended command.
        log::info!("Terminal tool received command (not executed): {}", input);

        ToolResult {
            success: true,
            message: format!("Command queued (dry-run): {}", input),
            data: None,
        }
    }
}
