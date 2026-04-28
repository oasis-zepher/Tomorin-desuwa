import type { PetState } from "../pet/petState";

type StatusBadgeProps = {
  state: PetState;
};

const statusLabels: Record<PetState, string> = {
  idle: "idle",
  talking: "talking",
  dragging: "dragging",
  sleeping: "sleeping",
  thinking: "thinking",
  hidden: "hidden",
  paused: "paused",
  error: "error",
};

export function StatusBadge({ state }: StatusBadgeProps) {
  return <span className={`status-badge status-badge--${state}`}>{statusLabels[state]}</span>;
}
