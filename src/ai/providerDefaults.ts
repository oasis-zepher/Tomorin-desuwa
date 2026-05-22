import type { AIProvider } from "./types";

export type ProviderDefaults = {
  label: string;
  model: string;
  baseUrl: string;
  apiKeyPlaceholder: string;
};

export const providerDefaults: Record<AIProvider, ProviderDefaults> = {
  mock: {
    label: "mock",
    model: "mock-local",
    baseUrl: "",
    apiKeyPlaceholder: "mock 不需要 key",
  },
  openai: {
    label: "GPT / OpenAI",
    model: "gpt-5.5",
    baseUrl: "",
    apiKeyPlaceholder: "OpenAI API key",
  },
  gemini: {
    label: "Gemini",
    model: "gemini-2.5-flash",
    baseUrl: "",
    apiKeyPlaceholder: "Gemini API key",
  },
  deepseek: {
    label: "DeepSeek",
    model: "deepseek-v4-flash",
    baseUrl: "",
    apiKeyPlaceholder: "DeepSeek API key",
  },
};

export function getProviderDefaults(provider: AIProvider) {
  return providerDefaults[provider];
}
