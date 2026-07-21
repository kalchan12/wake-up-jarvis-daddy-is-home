import { SettingsPanel } from "../components/SettingsPanel";
import { ConversationHistory } from "../components/ConversationHistory";
import { useAppState } from "../hooks/useAppState";

export function SettingsPage() {
  const { messages, settings, saveSettings } = useAppState();

  return (
    <div className="settings-page">
      <SettingsPanel settings={settings} onSave={saveSettings} />
      <ConversationHistory messages={messages} />
    </div>
  );
}
