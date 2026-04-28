import { useCallback, useEffect, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { defaultSettings } from "./defaultSettings";
import type { AppSettings } from "./settingsTypes";

export function useSettings() {
  const [settings, setSettings] = useState<AppSettings>(defaultSettings);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const loadSettings = useCallback(async () => {
    if (!isTauri()) {
      setSettings(defaultSettings);
      setIsLoading(false);
      return defaultSettings;
    }

    setIsLoading(true);
    try {
      const loaded = await invoke<AppSettings>("get_settings");
      setSettings(loaded);
      setError(null);
      return loaded;
    } catch (unknownError) {
      setError(String(unknownError));
      setSettings(defaultSettings);
      return defaultSettings;
    } finally {
      setIsLoading(false);
    }
  }, []);

  const saveSettings = useCallback(async (nextSettings: AppSettings) => {
    setSettings(nextSettings);

    if (!isTauri()) {
      return;
    }

    try {
      await invoke("save_settings", { settings: nextSettings });
      setError(null);
    } catch (unknownError) {
      setError(String(unknownError));
      throw unknownError;
    }
  }, []);

  useEffect(() => {
    void loadSettings();
  }, [loadSettings]);

  return {
    settings,
    setSettings,
    saveSettings,
    loadSettings,
    isLoading,
    error,
  };
}
