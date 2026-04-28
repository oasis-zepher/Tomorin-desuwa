import type { PetState } from "./petState";

export type AnimationClipName =
  | "idleFloat"
  | "talkingBreathe"
  | "thinkingPulse"
  | "sleepingStill"
  | "errorDip"
  | "pausedStill"
  | "draggingStill";

export type AnimationClip = {
  name: AnimationClipName;
  className: string;
  loops: boolean;
};

export type PetAnimationMap = Record<PetState, AnimationClip>;
