export type PetState =
  | "idle"
  | "talking"
  | "dragging"
  | "sleeping"
  | "thinking"
  | "hidden"
  | "paused"
  | "error";

export type PetModelState = {
  state: PetState;
  speechText: string | null;
};

export const initialPetModelState: PetModelState = {
  state: "idle",
  speechText: null,
};
