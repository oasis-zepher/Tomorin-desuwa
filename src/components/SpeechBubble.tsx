type SpeechBubbleProps = {
  text: string | null;
  visible: boolean;
};

export function SpeechBubble({ text, visible }: SpeechBubbleProps) {
  return (
    <div className={`speech-bubble${visible ? " speech-bubble--visible" : ""}`} aria-live="polite">
      {text}
    </div>
  );
}
