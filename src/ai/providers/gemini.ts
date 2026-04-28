import type { AIClient, CompanionReply, CompanionReplyRequest } from "../types";

export class GeminiClient implements AIClient {
  async generateReply(_request: CompanionReplyRequest): Promise<CompanionReply> {
    // TODO: Real Gemini requests are implemented by the Rust command layer.
    throw new Error("Gemini provider must be called through generate_companion_reply.");
  }
}
