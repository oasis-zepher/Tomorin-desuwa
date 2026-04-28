import { pickRandom } from "./random";

export const localLines = {
  idle: [
    "今天也在这里。",
    "说不清楚也没关系。",
    "小小的事情，也可以被记住。",
  ],
  talking: [
    "我听见了。",
    "这句话，可以先放在这里。",
    "不用马上变好。",
  ],
  sleeping: [
    "有点困了。",
    "今天就到这里也可以。",
    "明天再继续吧。",
  ],
  thinking: [
    "我想一下……",
    "让我把这句话慢慢整理一下。",
    "可能需要一点点时间。",
  ],
  error: [
    "好像没有连上，但我还在这里。",
    "这次没有收到回音。",
    "没关系，我们可以先用很小的声音说话。",
  ],
} as const;

export type LocalLineCategory = keyof typeof localLines;

export function getRandomLocalLine(category: LocalLineCategory = "idle") {
  return pickRandom(localLines[category]);
}
