import type { PetState } from "../pet/petState";

type PetVisualProps = {
  state: PetState;
  animationClassName: string;
};

export function PetVisual({ state, animationClassName }: PetVisualProps) {
  return (
    <svg
      className={`pet-figure ${animationClassName}`}
      viewBox="0 0 220 260"
      role="img"
      aria-label="原创短发桌宠，身边有星星、笔记本和小石头"
    >
      <defs>
        <linearGradient id="coatGradient" x1="58" y1="126" x2="166" y2="230" gradientUnits="userSpaceOnUse">
          <stop stopColor="#7aa79b" />
          <stop offset="1" stopColor="#557a72" />
        </linearGradient>
        <linearGradient id="hairGradient" x1="62" y1="42" x2="158" y2="112" gradientUnits="userSpaceOnUse">
          <stop stopColor="#4d403b" />
          <stop offset="1" stopColor="#2f2a29" />
        </linearGradient>
      </defs>

      <g className="pet-shadow" aria-hidden="true">
        <ellipse cx="111" cy="238" rx="58" ry="11" />
      </g>

      <g className="pet-float-layer">
        <g className="pet-stars" aria-hidden="true">
          <path className="pet-star pet-star--one" d="M47 68l4 9 9 4-9 4-4 9-4-9-9-4 9-4 4-9z" />
          <path className="pet-star pet-star--two" d="M171 49l3 7 7 3-7 3-3 7-3-7-7-3 7-3 3-7z" />
          <circle className="pet-dot pet-dot--one" cx="35" cy="126" r="3" />
          <circle className="pet-dot pet-dot--two" cx="188" cy="102" r="2.5" />
        </g>

        <g className="pet-body">
          <path
            className="pet-coat"
            d="M66 151c9-25 25-38 48-38 22 0 39 14 47 39l15 67c2 9-5 18-14 18H60c-10 0-17-9-14-19l20-67z"
          />
          <path
            className="pet-scarf"
            d="M78 139c18 10 43 11 66 0 4-2 9 1 9 6 0 12-18 24-42 24-24 0-42-11-42-24 0-5 5-8 9-6z"
          />
          <path className="pet-shirt" d="M92 168h38l7 47H85l7-47z" />
          <path className="pet-neck" d="M96 114h31v27c0 8-7 14-16 14s-15-6-15-14v-27z" />

          <g className="pet-arm pet-arm--left">
            <path d="M72 162c-11 13-16 28-17 45" />
            <circle cx="55" cy="209" r="8" />
          </g>
          <g className="pet-arm pet-arm--right">
            <path d="M151 162c10 13 15 28 15 45" />
            <circle cx="166" cy="209" r="8" />
          </g>

          <g className="pet-notebook">
            <rect x="76" y="183" width="70" height="45" rx="7" />
            <path d="M91 194h39M91 205h37M91 216h23" />
            <path className="pet-notebook-spine" d="M82 188v35" />
          </g>
        </g>

        <g className="pet-head">
          <path
            className="pet-face"
            d="M66 88c0-31 20-54 47-54s47 22 47 54c0 35-18 58-47 58S66 123 66 88z"
          />
          <path
            className="pet-hair"
            d="M64 88c0-34 21-60 51-60 25 0 43 17 49 42 2 9-1 27-6 34-3-17-10-25-20-28-3 18-16 27-38 26 8-6 11-12 11-20-12 14-26 21-47 21V88z"
          />
          <path className="pet-bang pet-bang--left" d="M84 60c-9 11-13 23-13 38" />
          <path className="pet-bang pet-bang--right" d="M132 55c12 10 18 22 18 38" />
          <g className="pet-face-lines">
            <path className="pet-eye pet-eye--left" d="M91 95c4 3 9 3 13 0" />
            <path className="pet-eye pet-eye--right" d="M123 95c4 3 9 3 13 0" />
            <path className="pet-mouth" d="M105 116c5 4 11 4 16 0" />
            <circle className="pet-blush" cx="82" cy="108" r="4" />
            <circle className="pet-blush" cx="145" cy="108" r="4" />
          </g>
        </g>

        <g className="pet-stones" aria-hidden="true">
          <ellipse cx="72" cy="239" rx="13" ry="7" />
          <ellipse cx="101" cy="243" rx="18" ry="8" />
          <ellipse cx="139" cy="239" rx="15" ry="7" />
        </g>
      </g>

      {state === "thinking" && (
        <g className="pet-state-mark pet-state-mark--thinking" aria-hidden="true">
          <circle cx="95" cy="22" r="3" />
          <circle cx="110" cy="18" r="3" />
          <circle cx="125" cy="22" r="3" />
        </g>
      )}

      {state === "sleeping" && (
        <text className="pet-state-text pet-state-text--sleeping" x="144" y="42" aria-hidden="true">
          zzz
        </text>
      )}
    </svg>
  );
}
