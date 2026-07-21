use super::traits::{Tool, ToolResult};

pub struct AppLauncherTool;

impl Tool for AppLauncherTool {
    fn name(&self) -> &'static str {
        "app_launcher"
    }

    fn description(&self) -> &'static str {
        "Launch a desktop application. Input: application name (e.g. 'firefox', 'code', 'terminal')."
    }

    fn execute(&self, input: &str) -> ToolResult {
        let app = input.trim().to_lowercase();
        if app.is_empty() {
            return ToolResult {
                success: false,
                message: "No application name provided".into(),
                data: None,
            };
        }

        let action = match app.as_str() {
            "terminal" | "gnome-terminal" => crate::commands::app::AppAction::OpenTerminal,
            "code" | "vscode" | "vs code" => crate::commands::app::AppAction::OpenVSCode,
            "files" | "nautilus" | "file manager" => crate::commands::app::AppAction::OpenFileManager,
            "settings" => crate::commands::app::AppAction::OpenSettings,
            "browser" | "firefox" | "chrome" | "brave" => {
                crate::commands::app::AppAction::OpenBrowser
            }
            other => crate::commands::app::AppAction::Launch(other.to_string()),
        };

        match crate::commands::app::launch_app(action) {
            Ok(()) => ToolResult {
                success: true,
                message: format!("Launched: {}", app),
                data: None,
            },
            Err(e) => ToolResult {
                success: false,
                message: format!("Failed to launch '{}': {}", app, e),
                data: None,
            },
        }
    }
}
