import { useEffect, useCallback } from "react";
import { useAppStore } from "../stores/appStore";
import * as tauri from "../services/tauri";

/**
 * Hook that bridges the React frontend to the Tauri backend.
 * Loads initial state on mount and provides actions that call Rust commands.
 * TODO: Add error handling, loading states, and reconnection logic.
 */
export function useAppState() {
  const store = useAppStore();

  useEffect(() => {
    async function load() {
      try {
        const [status, settings] = await Promise.all([
          tauri.getStatus(),
          tauri.getSettings(),
        ]);
        store.updateStatus({
          aiProvider: status.aiProvider,
          voiceEnabled: status.voiceEnabled,
          listening: status.listening,
          speaking: status.speaking,
        });
        store.setSettings(settings);
      } catch (err) {
        console.error("Failed to load app state:", err);
      }
    }
    load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const sendMessage = useCallback(async (text: string) => {
    const userMsg = {
      role: "user" as const,
      content: text,
      timestamp: new Date().toISOString(),
    };
    store.addMessage(userMsg);
    store.updateStatus({ listening: false, speaking: false });

    try {
      const reply = await tauri.sendMessage(text);
      const assistantMsg = {
        role: "assistant" as const,
        content: reply,
        timestamp: new Date().toISOString(),
      };
      store.addMessage(assistantMsg);
    } catch (err) {
      const errorMsg = {
        role: "assistant" as const,
        content: `Error: ${err}`,
        timestamp: new Date().toISOString(),
      };
      store.addMessage(errorMsg);
    }
  }, [store]);

  const saveSettings = useCallback(
    async (settings: any) => {
      try {
        await tauri.updateSettings(settings);
        store.setSettings(settings);
      } catch (err) {
        console.error("Failed to save settings:", err);
      }
    },
    [store],
  );

  return { ...store, sendMessage, saveSettings };
}
