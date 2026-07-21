import { useState } from "react";
import { ChatPage } from "./pages/ChatPage";
import { SettingsPage } from "./pages/SettingsPage";
import "./App.css";

function App() {
  const [page, setPage] = useState<"chat" | "settings">("chat");

  return (
    <div className="app">
      <nav className="app-nav">
        <button
          className={page === "chat" ? "active" : ""}
          onClick={() => setPage("chat")}
        >
          Chat
        </button>
        <button
          className={page === "settings" ? "active" : ""}
          onClick={() => setPage("settings")}
        >
          Settings
        </button>
      </nav>

      {page === "chat" ? <ChatPage /> : <SettingsPage />}
    </div>
  );
}

export default App;
