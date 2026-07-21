/**
 * Displays the current assistant status.
 * Shows AI provider, voice state, and listening indicator.
 */

interface StatusIndicatorProps {
  aiProvider: string;
  isListening: boolean;
  isSpeaking: boolean;
}

export function StatusIndicator({
  aiProvider,
  isListening,
  isSpeaking,
}: StatusIndicatorProps) {
  return (
    <div className="status-indicator">
      <span
        className={`status-dot ${isListening ? "listening" : ""} ${isSpeaking ? "speaking" : ""}`}
      />
      <span className="status-text">
        {isSpeaking ? "Speaking..." : isListening ? "Listening..." : "Idle"}
      </span>
      <span className="status-provider">{aiProvider}</span>
    </div>
  );
}
