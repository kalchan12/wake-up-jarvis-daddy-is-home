use crate::ai::provider::AIError;
use crate::commands::app::AppError as CmdAppError;
use crate::commands::browser::BrowserError;
use crate::commands::filesystem::FileSystemError;
use crate::speech::stt::STTError;
use crate::speech::tts::TTSError;
use crate::speech::wakeword::WakeWordError;

/// Unified error type covering all application domains.
/// Converted to strings when sent to the frontend via Tauri commands.
/// Using `thiserror` makes it easy to add more variants without breaking
/// existing error handling.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("AI error: {0}")]
    AI(#[from] AIError),
    #[error("Command error: {0}")]
    Command(#[from] CmdAppError),
    #[error("Browser error: {0}")]
    Browser(#[from] BrowserError),
    #[error("Filesystem error: {0}")]
    FileSystem(#[from] FileSystemError),
    #[error("STT error: {0}")]
    STT(#[from] STTError),
    #[error("TTS error: {0}")]
    TTS(#[from] TTSError),
    #[error("Wake word error: {0}")]
    WakeWord(#[from] WakeWordError),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Unknown error: {0}")]
    Unknown(String),
}

/// Convenience conversion from String to AppError.
impl From<String> for AppError {
    fn from(s: String) -> Self {
        AppError::Unknown(s)
    }
}

impl From<&str> for AppError {
    fn from(s: &str) -> Self {
        AppError::Unknown(s.to_string())
    }
}
