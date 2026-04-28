import type { PetState } from "../pet/petState";

export type TrayPetEvent =
  | "show"
  | "hide"
  | "sleep"
  | "wake"
  | "pause"
  | "resume"
  | "open-settings"
  | "test-ai";

export type TrayStatusPayload = {
  state: PetState;
};
