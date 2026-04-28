import type { AIClient, AIProvider } from "./types";
import { DeepSeekClient } from "./providers/deepseek";
import { GeminiClient } from "./providers/gemini";
import { MockAIClient } from "./providers/mock";
import { OpenAIClient } from "./providers/openai";

export type { AIClient, AIProvider, CompanionReply, CompanionReplyRequest } from "./types";

export function createAIClient(provider: AIProvider = "mock"): AIClient {
  switch (provider) {
    case "mock":
      return new MockAIClient();
    case "openai":
      return new OpenAIClient();
    case "gemini":
      return new GeminiClient();
    case "deepseek":
      return new DeepSeekClient();
    default: {
      const exhaustiveCheck: never = provider;
      throw new Error(`Unsupported AI provider: ${exhaustiveCheck}`);
    }
  }
}
