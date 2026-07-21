export interface Message {
  role: "user" | "assistant" | "system";
  content: string;
  timestamp: string;
}

export interface Settings {
  aiProvider: string;
  apiKey: string | null;
  voiceEnabled: boolean;
  wakeWord: string;
  defaultBrowser: string;
  theme: string;
  language: string;
  loggingLevel: string;
}

export interface ToolInfo {
  name: string;
  description: string;
}

export interface ToolResult {
  success: boolean;
  message: string;
  data: string | null;
}

export interface AppStatus {
  aiProvider: string;
  voiceEnabled: boolean;
  listening: boolean;
  speaking: boolean;
}
