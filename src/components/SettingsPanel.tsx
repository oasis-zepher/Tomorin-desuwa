import { useMemo, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getProviderDefaults } from "../ai/providerDefaults";
import type { AIProvider, CompanionReply, ReplyStyle } from "../ai/types";
import { defaultSettings } from "../settings/defaultSettings";
import type { AppSettings } from "../settings/settingsTypes";
import { useSettings } from "../settings/useSettings";

const providers: AIProvider[] = ["mock", "openai", "gemini", "deepseek"];
const replyStyles: ReplyStyle[] = ["quiet", "poetic", "warm", "short"];

export function SettingsPanel() {
  const { settings, setSettings, saveSettings, isLoading, error } = useSettings();
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [testResult, setTestResult] = useState<string | null>(null);
  const [testError, setTestError] = useState<string | null>(null);
  const [isTesting, setIsTesting] = useState(false);

  const ai = settings.ai;
  const providerDefaults = useMemo(() => getProviderDefaults(ai.provider), [ai.provider]);

  const updateAI = (patch: Partial<AppSettings["ai"]>) => {
    setSettings({
      ...settings,
      ai: {
        ...settings.ai,
        ...patch,
      },
    });
    setSaveMessage(null);
  };

  const handleProviderChange = (provider: AIProvider) => {
    const defaults = getProviderDefaults(provider);
    updateAI({
      provider,
      model: defaults.model,
      baseUrl: defaults.baseUrl,
      apiKey: provider === "mock" ? "" : ai.apiKey,
    });
  };

  const handleSave = async () => {
    try {
      await saveSettings(settings);
      setSaveMessage("已保存。");
    } catch (unknownError) {
      setSaveMessage(String(unknownError));
    }
  };

  const handleTest = async () => {
    setIsTesting(true);
    setTestResult(null);
    setTestError(null);

    try {
      if (!isTauri()) {
        setTestResult("本地预览模式使用 mock。");
        return;
      }

      const reply = await invoke<CompanionReply>("generate_companion_reply", {
        request: {
          userText: "今天有点累。",
          style: ai.replyStyle,
          provider: ai.provider,
          model: ai.model,
        },
        settings: {
          ...ai,
          enableAI: ai.provider === "mock" ? ai.enableAI : true,
        },
      });
      const fallbackNote =
        ai.provider !== "mock" && reply.provider === "mock" ? "缺少可用 API key，已使用 mock 回复。\n" : "";
      setTestResult(`${fallbackNote}${reply.text}`);
    } catch (unknownError) {
      setTestError(String(unknownError));
    } finally {
      setIsTesting(false);
    }
  };

  return (
    <main className="settings-page">
      <section className="settings-panel" aria-label="Tomorin Companion Settings">
        <header className="settings-header">
          <div>
            <p className="settings-kicker">Tomorin Companion</p>
            <h1>Settings</h1>
          </div>
          <button className="settings-secondary" type="button" onClick={() => setSettings(defaultSettings)}>
            Reset
          </button>
        </header>

        <div className="settings-grid">
          <label className="settings-row settings-row--inline">
            <span>Enable AI</span>
            <input
              type="checkbox"
              checked={ai.enableAI}
              onChange={(event) => updateAI({ enableAI: event.target.checked })}
            />
          </label>

          <label className="settings-row">
            <span>Provider</span>
            <select value={ai.provider} onChange={(event) => handleProviderChange(event.target.value as AIProvider)}>
              {providers.map((provider) => (
                <option key={provider} value={provider}>
                  {getProviderDefaults(provider).label}
                </option>
              ))}
            </select>
          </label>

          <label className="settings-row">
            <span>API Key</span>
            <input
              type="password"
              value={ai.apiKey}
              autoComplete="off"
              placeholder={providerDefaults.apiKeyPlaceholder}
              onChange={(event) => updateAI({ apiKey: event.target.value })}
            />
          </label>

          <label className="settings-row">
            <span>Model</span>
            <input
              value={ai.model}
              placeholder={providerDefaults.model}
              onChange={(event) => updateAI({ model: event.target.value })}
            />
          </label>

          <label className="settings-row">
            <span>Base URL</span>
            <input
              value={ai.baseUrl ?? ""}
              placeholder="可选"
              onChange={(event) => updateAI({ baseUrl: event.target.value })}
            />
          </label>

          <label className="settings-row">
            <span>Reply Style</span>
            <select value={ai.replyStyle} onChange={(event) => updateAI({ replyStyle: event.target.value as ReplyStyle })}>
              {replyStyles.map((style) => (
                <option key={style} value={style}>
                  {style}
                </option>
              ))}
            </select>
          </label>
        </div>

        <div className="settings-actions">
          <button className="settings-primary" type="button" onClick={handleSave} disabled={isLoading}>
            Save
          </button>
          <button className="settings-secondary" type="button" onClick={handleTest} disabled={isTesting}>
            Test AI
          </button>
        </div>

        <div className="settings-result" aria-live="polite">
          {error && <p className="settings-error">{error}</p>}
          {saveMessage && <p>{saveMessage}</p>}
          {testResult && <p>{testResult}</p>}
          {testError && <p className="settings-error">{testError}</p>}
        </div>
      </section>
    </main>
  );
}
