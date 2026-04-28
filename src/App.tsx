import { useCallback, useEffect, useMemo, useReducer } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { MoodInput } from "./components/MoodInput";
import { Pet } from "./components/Pet";
import { SettingsPanel } from "./components/SettingsPanel";
import { SpeechBubble } from "./components/SpeechBubble";
import { StatusBadge } from "./components/StatusBadge";
import type { CompanionReply } from "./ai/types";
import { getRandomLocalLine } from "./lib/localLines";
import { initialPetModelState } from "./pet/petState";
import { petReducer } from "./pet/petReducer";
import { defaultSettings } from "./settings/defaultSettings";
import { useSettings } from "./settings/useSettings";
import { listenToTrayEvents, syncTrayStatus } from "./tray/trayEvents";

const BUBBLE_VISIBLE_MS = 3000;
const ERROR_VISIBLE_MS = 3000;

function App() {
  const windowLabel = useMemo(() => {
    if (!isTauri()) {
      return "main";
    }

    return getCurrentWindow().label;
  }, []);

  if (windowLabel === "settings") {
    return <SettingsPanel />;
  }

  return <CompanionApp />;
}

function CompanionApp() {
  const [pet, dispatch] = useReducer(petReducer, initialPetModelState);
  const { settings, loadSettings } = useSettings();
  const activeSettings = settings ?? defaultSettings;

  const showLocalLine = useCallback(() => {
    if (pet.state === "sleeping") {
      dispatch({ type: "WAKE" });
      return;
    }

    if (pet.state === "paused" || pet.state === "thinking") {
      return;
    }

    dispatch({ type: "CLICK" });
    dispatch({ type: "SAY", text: getRandomLocalLine("talking") });
  }, [pet.state]);

  const submitMood = useCallback(
    async (userText: string) => {
      dispatch({ type: "START_THINKING" });

      try {
        const latestSettings = await loadSettings();
        const aiSettings = latestSettings.ai;
        const reply = await invoke<CompanionReply>("generate_companion_reply", {
          request: {
            userText,
            mood: userText,
            style: aiSettings.replyStyle,
            provider: aiSettings.provider,
            model: aiSettings.model,
          },
          settings: aiSettings,
        });
        dispatch({ type: "SAY", text: reply.text });
      } catch {
        dispatch({ type: "ERROR", message: getRandomLocalLine("error") });
      }
    },
    [loadSettings],
  );

  const openSettings = useCallback(async () => {
    if (!isTauri()) {
      return;
    }

    await invoke("open_settings_window");
  }, []);

  const runTrayTestAI = useCallback(async () => {
    await submitMood("今天有点累。");
  }, [submitMood]);

  useEffect(() => {
    if (pet.state !== "talking") {
      return;
    }

    const timer = window.setTimeout(() => dispatch({ type: "RESET" }), BUBBLE_VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [pet.state, pet.speechText]);

  useEffect(() => {
    if (pet.state !== "error") {
      return;
    }

    const timer = window.setTimeout(() => dispatch({ type: "RESET" }), ERROR_VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [pet.state, pet.speechText]);

  useEffect(() => {
    void syncTrayStatus(pet.state);
  }, [pet.state]);

  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | null = null;

    void listenToTrayEvents({
      show: () => dispatch({ type: "SHOW" }),
      hide: () => dispatch({ type: "HIDE" }),
      sleep: () => dispatch({ type: "SLEEP" }),
      wake: () => dispatch({ type: "WAKE" }),
      pause: () => dispatch({ type: "PAUSE" }),
      resume: () => dispatch({ type: "RESUME" }),
      "open-settings": () => {
        void openSettings();
      },
      "test-ai": () => {
        void runTrayTestAI();
      },
    }).then((unlisten) => {
      if (disposed) {
        unlisten();
        return;
      }

      cleanup = unlisten;
    });

    return () => {
      disposed = true;
      cleanup?.();
    };
  }, [openSettings, runTrayTestAI]);

  const isInputDisabled = pet.state === "thinking" || pet.state === "sleeping" || pet.state === "paused";

  return (
    <main className="companion-shell" aria-label="Tomorin Companion">
      <StatusBadge state={pet.state} />
      <SpeechBubble
        text={pet.speechText}
        visible={(pet.state === "talking" || pet.state === "error") && Boolean(pet.speechText)}
      />
      <Pet
        state={pet.state}
        onSpeak={showLocalLine}
        onDraggingChange={(isDragging) => dispatch({ type: isDragging ? "START_DRAG" : "END_DRAG" })}
      />
      <MoodInput disabled={isInputDisabled} onSubmit={submitMood} onOpenSettings={openSettings} />
      {activeSettings.ai.enableAI && activeSettings.ai.provider !== "mock" && (
        <span className="provider-mark">{activeSettings.ai.provider}</span>
      )}
    </main>
  );
}

export default App;
