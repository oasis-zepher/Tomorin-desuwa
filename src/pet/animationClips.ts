import type { PetAnimationMap } from "./animationTypes";

export const animationClips: PetAnimationMap = {
  idle: {
    name: "idleFloat",
    className: "pet-animation--idle",
    loops: true,
  },
  talking: {
    name: "talkingBreathe",
    className: "pet-animation--talking",
    loops: true,
  },
  dragging: {
    name: "draggingStill",
    className: "pet-animation--dragging",
    loops: false,
  },
  sleeping: {
    name: "sleepingStill",
    className: "pet-animation--sleeping",
    loops: true,
  },
  thinking: {
    name: "thinkingPulse",
    className: "pet-animation--thinking",
    loops: true,
  },
  hidden: {
    name: "pausedStill",
    className: "pet-animation--hidden",
    loops: false,
  },
  paused: {
    name: "pausedStill",
    className: "pet-animation--paused",
    loops: false,
  },
  error: {
    name: "errorDip",
    className: "pet-animation--error",
    loops: false,
  },
};
