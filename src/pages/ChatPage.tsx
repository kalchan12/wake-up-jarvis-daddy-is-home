import { ChatWindow } from "../components/ChatWindow";
import { VoiceButton } from "../components/VoiceButton";
import { StatusIndicator } from "../components/StatusIndicator";
import { useAppState } from "../hooks/useAppState";

export function ChatPage() {
  const { messages, status, sendMessage, updateStatus } = useAppState();

  function toggleListening() {
    updateStatus({ listening: !status.listening });
    // TODO: Start/stop actual speech recognition.
  }

  return (
    <div className="chat-page">
      <header className="chat-header">
        <h1>Jarvis</h1>
        <StatusIndicator
          aiProvider={status.aiProvider}
          isListening={status.listening}
          isSpeaking={status.speaking}
        />
      </header>

      <ChatWindow
        messages={messages}
        onSend={sendMessage}
        isLoading={false}
      />

      <div className="voice-controls">
        <VoiceButton
          isListening={status.listening}
          onToggle={toggleListening}
        />
      </div>
    </div>
  );
}
