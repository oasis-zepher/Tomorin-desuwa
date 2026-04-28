import type { AppSettings } from "./settingsTypes";

export const defaultSettings: AppSettings = {
  ai: {
    enableAI: false,
    provider: "mock",
    apiKey: "",
    model: "mock-local",
    baseUrl: "",
    replyStyle: "quiet",
  },
};
