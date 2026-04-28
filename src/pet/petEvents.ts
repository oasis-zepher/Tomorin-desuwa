export type PetEvent =
  | { type: "CLICK" }
  | { type: "START_DRAG" }
  | { type: "END_DRAG" }
  | { type: "START_THINKING" }
  | { type: "SAY"; text: string }
  | { type: "SLEEP" }
  | { type: "WAKE" }
  | { type: "HIDE" }
  | { type: "SHOW" }
  | { type: "PAUSE" }
  | { type: "RESUME" }
  | { type: "ERROR"; message: string }
  | { type: "RESET" };
