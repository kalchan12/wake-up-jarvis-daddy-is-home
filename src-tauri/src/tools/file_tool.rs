use super::traits::{Tool, ToolResult};

pub struct FileTool;

impl Tool for FileTool {
    fn name(&self) -> &'static str {
        "file"
    }

    fn description(&self) -> &'static str {
        "Read or list files. Prefix with 'ls ' to list a directory, or 'cat ' to read a file."
    }

    fn execute(&self, _input: &str) -> ToolResult {
        // TODO: Implement file operations using the filesystem command module.
        ToolResult {
            success: false,
            message: "File tool not yet implemented".into(),
            data: None,
        }
    }
}
