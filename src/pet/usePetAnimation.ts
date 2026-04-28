import { animationClips } from "./animationClips";
import type { AnimationClip } from "./animationTypes";
import type { PetState } from "./petState";

export function usePetAnimation(state: PetState): AnimationClip {
  return animationClips[state];
}
