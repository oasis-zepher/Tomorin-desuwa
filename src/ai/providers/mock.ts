import { getRandomLocalLine } from "../../lib/localLines";
import type { AIClient, CompanionReply, CompanionReplyRequest } from "../types";

export class MockAIClient implements AIClient {
  async generateReply(_request: CompanionReplyRequest): Promise<CompanionReply> {
    return {
      text: getRandomLocalLine("talking"),
      emotion: "quiet",
      provider: "mock",
    };
  }
}
