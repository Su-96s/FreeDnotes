import { useEffect, useState } from "react";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";

import { saveSettings } from "../lib/api";
import type { Settings } from "../lib/types";

interface Props {
  settings: Settings;
  onSettingsChange: (settings: Settings) => void;
  onClose: () => void;
}

export default function AppSettings({
  settings,
  onSettingsChange,
  onClose,
}: Props) {
  const [autoLaunch, setAutoLaunch] = useState(settings.autoLaunch);
  const [ready, setReady] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    isEnabled()
      .then((enabled) => setAutoLaunch(enabled))
      .catch(() => {
        // 插件不可用时保留 settings.json 中的值
      })
      .finally(() => setReady(true));
  }, []);

  const toggleAutoLaunch = async () => {
    if (!ready || busy) return;
    const next = !autoLaunch;
    setBusy(true);
    setError(null);

    try {
      if (next) {
        await enable();
      } else {
        await disable();
      }
      const nextSettings = { ...settings, autoLaunch: next };
      await saveSettings(nextSettings);
      onSettingsChange(nextSettings);
      setAutoLaunch(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      className="settings-popover"
      onMouseDown={(e) => e.stopPropagation()}
    >
      <div className="sp-header">
        <span>设置</span>
        <button className="sp-close" title="关闭" onClick={onClose}>
          ✕
        </button>
      </div>

      <label className="sp-toggle">
        <span>开机时自动启动</span>
        <input
          type="checkbox"
          checked={autoLaunch}
          disabled={!ready || busy}
          onChange={toggleAutoLaunch}
        />
      </label>

      {error && <div className="sp-error">{error}</div>}
      <div className="sp-hint">
        开启后，登录 Windows 时会自动启动 FreeDnotes。
      </div>
    </div>
  );
}
