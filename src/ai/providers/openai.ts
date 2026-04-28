import type { AIClient, CompanionReply, CompanionReplyRequest } from "../types";

export class OpenAIClient implements AIClient {
  async generateReply(_request: CompanionReplyRequest): Promise<CompanionReply> {
    // TODO: Real OpenAI requests are implemented by the Rust command layer.
    throw new Error("OpenAI provider must be called through generate_companion_reply.");
  }
}
