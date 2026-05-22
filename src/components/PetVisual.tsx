import tomorinSpritesheet from "../assets/tomorin-hoodie-spritesheet.webp";
import type { PetState } from "../pet/petState";

type PetVisualProps = {
  state: PetState;
  animationClassName: string;
};

export function PetVisual({ state, animationClassName }: PetVisualProps) {
  return (
    <div
      className={`pet-figure pet-figure--image ${animationClassName}`}
      role="img"
      aria-label="高松灯 Q 版像素桌宠"
    >
      <div className="pet-float-layer">
        <span
          className={`pet-character-sprite pet-character-sprite--${state}`}
          style={{ backgroundImage: `url(${tomorinSpritesheet})` }}
          aria-hidden="true"
        />
      </div>

      {state === "thinking" && (
        <span className="pet-state-mark pet-state-mark--thinking pet-state-mark--image" aria-hidden="true">
          <span />
          <span />
          <span />
        </span>
      )}

      {state === "sleeping" && (
        <span className="pet-state-text pet-state-text--sleeping pet-state-text--image" aria-hidden="true">
          zzz
        </span>
      )}
    </div>
  );
}
