import { useState } from "react";
import type { Settings } from "../types";

interface SettingsPanelProps {
  settings: Settings;
  onSave: (settings: Settings) => void;
}

export function SettingsPanel({ settings, onSave }: SettingsPanelProps) {
  const [local, setLocal] = useState<Settings>({ ...settings });

  function handleChange(key: keyof Settings, value: string | boolean) {
    setLocal((prev) => ({ ...prev, [key]: value }));
  }

  function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    onSave(local);
  }

  return (
    <form className="settings-panel" onSubmit={handleSubmit}>
      <h2>Settings</h2>

      <label>
        AI Provider
        <select
          value={local.aiProvider}
          onChange={(e) => handleChange("aiProvider", e.target.value)}
        >
          <option value="opencode">OpenCode</option>
          <option value="openrouter">OpenRouter</option>
          <option value="openai">OpenAI</option>
          <option value="anthropic">Anthropic</option>
          <option value="ollama">Ollama</option>
        </select>
      </label>

      <label>
        API Key
        <input
          type="password"
          value={local.apiKey ?? ""}
          onChange={(e) =>
            handleChange("apiKey", e.target.value || null as any)
          }
          placeholder="Optional"
        />
      </label>

      <label>
        <input
          type="checkbox"
          checked={local.voiceEnabled}
          onChange={(e) => handleChange("voiceEnabled", e.target.checked)}
        />
        Enable Voice
      </label>

      <label>
        Wake Word
        <input
          type="text"
          value={local.wakeWord}
          onChange={(e) => handleChange("wakeWord", e.target.value)}
        />
      </label>

      <label>
        Theme
        <select
          value={local.theme}
          onChange={(e) => handleChange("theme", e.target.value)}
        >
          <option value="dark">Dark</option>
          <option value="light">Light</option>
        </select>
      </label>

      <button type="submit">Save Settings</button>
    </form>
  );
}
