export type AIProvider = "mock" | "openai" | "gemini" | "deepseek";

export type ReplyStyle = "quiet" | "poetic" | "warm" | "short";

export interface CompanionReplyRequest {
  userText: string;
  mood?: string;
  style: ReplyStyle;
  provider: AIProvider;
  model?: string;
}

export interface CompanionReply {
  text: string;
  emotion?: string;
  provider: AIProvider;
  model?: string;
}

export interface AISettings {
  enableAI: boolean;
  provider: AIProvider;
  apiKey: string;
  model: string;
  baseUrl?: string;
  replyStyle: ReplyStyle;
}

export interface AIClient {
  generateReply(request: CompanionReplyRequest): Promise<CompanionReply>;
}
