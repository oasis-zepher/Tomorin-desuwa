import type { PetEvent } from "./petEvents";
import type { PetModelState } from "./petState";

export function petReducer(state: PetModelState, event: PetEvent): PetModelState {
  switch (event.type) {
    case "CLICK":
      return state.state === "idle" ? { state: "talking", speechText: state.speechText } : state;
    case "START_DRAG":
      return { state: "dragging", speechText: state.speechText };
    case "END_DRAG":
      return { state: "idle", speechText: null };
    case "START_THINKING":
      return { state: "thinking", speechText: null };
    case "SAY":
      return { state: "talking", speechText: event.text };
    case "SLEEP":
      return { state: "sleeping", speechText: null };
    case "WAKE":
      return state.state === "sleeping" ? { state: "idle", speechText: null } : state;
    case "HIDE":
      return { state: "hidden", speechText: null };
    case "SHOW":
      return state.state === "hidden" ? { state: "idle", speechText: null } : state;
    case "PAUSE":
      return { state: "paused", speechText: state.speechText };
    case "RESUME":
      return state.state === "paused" ? { state: "idle", speechText: null } : state;
    case "ERROR":
      return { state: "error", speechText: event.message };
    case "RESET":
      return { state: "idle", speechText: null };
    default: {
      const exhaustiveCheck: never = event;
      return exhaustiveCheck;
    }
  }
}
