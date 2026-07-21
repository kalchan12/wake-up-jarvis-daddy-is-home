/// Speech-to-Text placeholder.
/// TODO: Integrate Vosk / Whisper / DeepSpeech for offline or cloud STT.
pub struct SpeechToText;

impl SpeechToText {
    pub fn new() -> Self {
        Self
    }

    /// TODO: Implement actual audio capture and transcription.
    pub fn transcribe(&self, _audio_data: &[u8]) -> Result<String, STTError> {
        Err(STTError::NotImplemented)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum STTError {
    #[error("Speech-to-text not yet implemented")]
    NotImplemented,
    #[error("No microphone available")]
    NoMicrophone,
    #[error("Transcription failed: {0}")]
    TranscriptionFailed(String),
}
