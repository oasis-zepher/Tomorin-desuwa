import { listen } from "@tauri-apps/api/event";
import { invoke, isTauri } from "@tauri-apps/api/core";
import type { PetState } from "../pet/petState";
import type { TrayPetEvent } from "./trayTypes";

export const trayEventNames = {
  show: "tray://show",
  hide: "tray://hide",
  sleep: "tray://sleep",
  wake: "tray://wake",
  pause: "tray://pause",
  resume: "tray://resume",
  openSettings: "tray://open-settings",
  testAI: "tray://test-ai",
} as const;

type TrayEventHandlerMap = Partial<Record<TrayPetEvent, () => void>>;

export async function listenToTrayEvents(handlers: TrayEventHandlerMap) {
  if (!isTauri()) {
    return () => undefined;
  }

  const unlisteners = await Promise.all([
    listen(trayEventNames.show, () => handlers.show?.()),
    listen(trayEventNames.hide, () => handlers.hide?.()),
    listen(trayEventNames.sleep, () => handlers.sleep?.()),
    listen(trayEventNames.wake, () => handlers.wake?.()),
    listen(trayEventNames.pause, () => handlers.pause?.()),
    listen(trayEventNames.resume, () => handlers.resume?.()),
    listen(trayEventNames.openSettings, () => handlers["open-settings"]?.()),
    listen(trayEventNames.testAI, () => handlers["test-ai"]?.()),
  ]);

  return () => {
    unlisteners.forEach((unlisten) => unlisten());
  };
}

export async function syncTrayStatus(state: PetState) {
  if (!isTauri()) {
    return;
  }

  await invoke("set_pet_status", { status: state });
}
