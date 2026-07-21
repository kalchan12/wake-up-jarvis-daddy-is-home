/// Text-to-Speech placeholder.
/// TODO: Integrate espeak, piper-tts, or a cloud TTS API.
pub struct TextToSpeech;

impl TextToSpeech {
    pub fn new() -> Self {
        Self
    }

    /// TODO: Implement audio synthesis.
    pub fn speak(&self, _text: &str) -> Result<(), TTSError> {
        Err(TTSError::NotImplemented)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TTSError {
    #[error("Text-to-speech not yet implemented")]
    NotImplemented,
    #[error("Synthesis failed: {0}")]
    SynthesisFailed(String),
}
