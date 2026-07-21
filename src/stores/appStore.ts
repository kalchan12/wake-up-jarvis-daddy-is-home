import { useState, useCallback } from "react";
import type { Message, Settings, AppStatus } from "../types";

/**
 * Global application store using React state.
 * TODO: Replace with Zustand / Redux Toolkit if the app grows.
 */
export function useAppStore() {
  const [messages, setMessages] = useState<Message[]>([]);
  const [status, setStatus] = useState<AppStatus>({
    aiProvider: "opencode",
    voiceEnabled: false,
    listening: false,
    speaking: false,
  });
  const [settings, setSettings] = useState<Settings>({
    aiProvider: "opencode",
    apiKey: null,
    voiceEnabled: false,
    wakeWord: "jarvis",
    defaultBrowser: "xdg-open",
    theme: "dark",
    language: "en",
    loggingLevel: "info",
  });

  const addMessage = useCallback((msg: Message) => {
    setMessages((prev) => [...prev, msg]);
  }, []);

  const updateStatus = useCallback((partial: Partial<AppStatus>) => {
    setStatus((prev) => ({ ...prev, ...partial }));
  }, []);

  const updateSettings = useCallback((partial: Partial<Settings>) => {
    setSettings((prev) => ({ ...prev, ...partial }));
  }, []);

  return {
    messages,
    status,
    settings,
    addMessage,
    updateStatus,
    updateSettings,
    setMessages,
    setSettings,
  };
}

export type AppStore = ReturnType<typeof useAppStore>;
