/// Wake-word detection placeholder.
/// TODO: Integrate Porcupine / Snowboy / Picovoice for hotword detection.
pub struct WakeWordDetector;

impl WakeWordDetector {
    pub fn new() -> Self {
        Self
    }

    /// TODO: Implement continuous microphone monitoring for the wake word.
    pub fn wait_for_wake_word(&self) -> Result<String, WakeWordError> {
        Err(WakeWordError::NotImplemented)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum WakeWordError {
    #[error("Wake-word detection not yet implemented")]
    NotImplemented,
    #[error("Audio stream error: {0}")]
    AudioError(String),
}
