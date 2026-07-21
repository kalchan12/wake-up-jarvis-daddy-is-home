use serde::{Deserialize, Serialize};
use std::process::Command;

/// Supported application shortcuts.
/// Extend this enum as more apps are added.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AppAction {
    OpenTerminal,
    OpenVSCode,
    OpenFileManager,
    OpenSettings,
    OpenBrowser,
    Launch(String),
}

/// Error type for app-command operations.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Failed to launch application: {0}")]
    LaunchFailed(String),
    #[error("Unsupported action: {0}")]
    UnsupportedAction(String),
}

/// Launch a desktop application by name or action.
/// TODO: Add XDG desktop-file resolution for better portability.
pub fn launch_app(action: AppAction) -> Result<(), AppError> {
    let cmd: &str = match &action {
        AppAction::OpenTerminal => "gnome-terminal",
        AppAction::OpenVSCode => "code",
        AppAction::OpenFileManager => "nautilus",
        AppAction::OpenSettings => "gnome-control-center",
        AppAction::OpenBrowser => "xdg-open https://google.com",
        AppAction::Launch(app) => return launch_raw(app),
    };

    launch_raw(cmd)
}

fn launch_raw(cmd: &str) -> Result<(), AppError> {
    log::info!("Launching: {}", cmd);
    Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .spawn()
        .map_err(|e| AppError::LaunchFailed(e.to_string()))?;
    Ok(())
}

/// System-level power commands.
pub fn system_action(action: &str) -> Result<(), AppError> {
    match action {
        "lock" => launch_raw("loginctl lock-session"),
        "shutdown" => launch_raw("shutdown now"),
        "restart" => launch_raw("shutdown -r now"),
        "suspend" => launch_raw("systemctl suspend"),
        other => Err(AppError::UnsupportedAction(other.to_string())),
    }
}
