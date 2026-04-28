import type { AIClient, CompanionReply, CompanionReplyRequest } from "../types";

export class DeepSeekClient implements AIClient {
  async generateReply(_request: CompanionReplyRequest): Promise<CompanionReply> {
    // TODO: Real DeepSeek requests are implemented by the Rust command layer.
    throw new Error("DeepSeek provider must be called through generate_companion_reply.");
  }
}
