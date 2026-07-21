import type { Message } from "../types";

interface ConversationHistoryProps {
  messages: Message[];
}

export function ConversationHistory({ messages }: ConversationHistoryProps) {
  if (messages.length === 0) {
    return (
      <div className="conversation-history empty">
        <p>No conversation history yet.</p>
      </div>
    );
  }

  return (
    <div className="conversation-history">
      <h3>History</h3>
      <ul>
        {messages.map((msg, i) => (
          <li key={i}>
            <strong>{msg.role}:</strong>{" "}
            {msg.content.length > 80
              ? msg.content.slice(0, 80) + "..."
              : msg.content}
          </li>
        ))}
      </ul>
    </div>
  );
}
