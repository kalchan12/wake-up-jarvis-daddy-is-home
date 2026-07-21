use super::traits::{Tool, ToolResult};

pub struct BrowserTool;

impl Tool for BrowserTool {
    fn name(&self) -> &'static str {
        "browser"
    }

    fn description(&self) -> &'static str {
        "Open a URL in the default web browser. Input: a URL string."
    }

    fn execute(&self, input: &str) -> ToolResult {
        let input = input.trim();
        if input.is_empty() {
            return ToolResult {
                success: false,
                message: "No URL provided".into(),
                data: None,
            };
        }
        // TODO: Use the browser command module with configurable default browser
        match crate::commands::browser::open_url(input) {
            Ok(()) => ToolResult {
                success: true,
                message: format!("Opened URL: {}", input),
                data: None,
            },
            Err(e) => ToolResult {
                success: false,
                message: format!("Failed to open URL: {}", e),
                data: None,
            },
        }
    }
}
