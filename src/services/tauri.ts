/**
 * Tauri backend API wrapper.
 * All communication with the Rust backend goes through this module.
 * TODO: Handle errors gracefully with user-facing notifications.
 */

import { invoke } from "@tauri-apps/api/core";
import type { ToolResult, Settings } from "../types";

export async function getStatus() {
  return invoke<{ aiProvider: string; voiceEnabled: boolean; listening: boolean; speaking: boolean }>("get_status");
}

export async function sendMessage(message: string) {
  return invoke<string>("send_message", { message });
}

export async function executeTool(toolName: string, input: string) {
  return invoke<ToolResult>("execute_tool", { toolName, input });
}

export async function getSettings() {
  return invoke<Settings>("get_settings");
}

export async function updateSettings(settings: Settings) {
  return invoke<void>("update_settings", { settings });
}

export async function getConversation() {
  return invoke<any[]>("get_conversation");
}

export async function listTools() {
  return invoke<{ name: string; description: string }[]>("list_tools");
}
