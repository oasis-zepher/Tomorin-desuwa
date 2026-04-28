import { useRef } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { DragHint } from "./DragHint";
import { PetVisual } from "./PetVisual";
import type { PetState } from "../pet/petState";
import { usePetAnimation } from "../pet/usePetAnimation";

type PointerStart = {
  x: number;
  y: number;
  pointerId: number;
  dragging: boolean;
};

type PetProps = {
  state: PetState;
  onSpeak: () => void;
  onDraggingChange: (isDragging: boolean) => void;
};

const DRAG_THRESHOLD_PX = 5;

export function Pet({ state, onSpeak, onDraggingChange }: PetProps) {
  const pointerStartRef = useRef<PointerStart | null>(null);
  const dragInProgressRef = useRef(false);
  const animation = usePetAnimation(state);

  const beginWindowDrag = async () => {
    dragInProgressRef.current = true;
    onDraggingChange(true);

    try {
      if (isTauri()) {
        await getCurrentWindow().startDragging();
      }
    } catch {
      // Dragging is best-effort; failed native drags should not trigger a click.
    } finally {
      onDraggingChange(false);
      window.setTimeout(() => {
        dragInProgressRef.current = false;
      }, 0);
    }
  };

  const handlePointerDown = (event: React.PointerEvent<HTMLButtonElement>) => {
    if (event.button !== 0) {
      return;
    }

    pointerStartRef.current = {
      x: event.clientX,
      y: event.clientY,
      pointerId: event.pointerId,
      dragging: false,
    };

    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const handlePointerMove = (event: React.PointerEvent<HTMLButtonElement>) => {
    const pointerStart = pointerStartRef.current;

    if (!pointerStart || pointerStart.dragging) {
      return;
    }

    const distance = Math.hypot(
      event.clientX - pointerStart.x,
      event.clientY - pointerStart.y,
    );

    if (distance <= DRAG_THRESHOLD_PX) {
      return;
    }

    pointerStart.dragging = true;
    void beginWindowDrag();
  };

  const handlePointerUp = (event: React.PointerEvent<HTMLButtonElement>) => {
    const pointerStart = pointerStartRef.current;

    if (!pointerStart) {
      return;
    }

    if (event.currentTarget.hasPointerCapture(pointerStart.pointerId)) {
      event.currentTarget.releasePointerCapture(pointerStart.pointerId);
    }

    pointerStartRef.current = null;

    if (!pointerStart.dragging && !dragInProgressRef.current) {
      onSpeak();
    }
  };

  const handlePointerCancel = () => {
    pointerStartRef.current = null;
    onDraggingChange(false);
  };

  return (
    <button
      className={`pet-surface pet-surface--${state}`}
      type="button"
      aria-label="桌宠"
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
      onPointerCancel={handlePointerCancel}
    >
      <PetVisual state={state} animationClassName={animation.className} />
      <DragHint />
    </button>
  );
}
