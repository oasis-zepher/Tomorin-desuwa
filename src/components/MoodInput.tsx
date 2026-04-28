import { useState } from "react";
import { trimUserText } from "../lib/text";

type MoodInputProps = {
  disabled?: boolean;
  onSubmit: (text: string) => void;
  onOpenSettings: () => void;
};

export function MoodInput({ disabled = false, onSubmit, onOpenSettings }: MoodInputProps) {
  const [isOpen, setIsOpen] = useState(false);
  const [value, setValue] = useState("");

  const submit = () => {
    const text = trimUserText(value);

    if (!text) {
      return;
    }

    setValue("");
    setIsOpen(false);
    onSubmit(text);
  };

  if (!isOpen) {
    return (
      <div className="mood-actions">
        <button className="mood-chip" type="button" onClick={() => setIsOpen(true)} disabled={disabled}>
          心情
        </button>
        <button className="mood-chip mood-chip--quiet" type="button" onClick={onOpenSettings}>
          设置
        </button>
      </div>
    );
  }

  return (
    <form
      className="mood-input"
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
    >
      <input
        className="mood-input__field"
        value={value}
        maxLength={120}
        placeholder="写一句心情"
        disabled={disabled}
        onChange={(event) => setValue(event.target.value)}
      />
      <button className="mood-input__send" type="submit" disabled={disabled || !trimUserText(value)}>
        Send
      </button>
    </form>
  );
}
