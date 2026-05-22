import { getProviderDefaults } from "../ai/providerDefaults";
import type { AppSettings } from "./settingsTypes";

const mockDefaults = getProviderDefaults("mock");

export const defaultSettings: AppSettings = {
  ai: {
    enableAI: false,
    provider: "mock",
    apiKey: "",
    model: mockDefaults.model,
    baseUrl: mockDefaults.baseUrl,
    replyStyle: "quiet",
  },
};
