import { useEffect, useState } from "react";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";

import { translate, type I18nKey } from "../i18n";
import { backupData, getDataDir, openDataDir, saveSettings } from "../lib/api";
import type { Language, Settings } from "../lib/types";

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
  const [dataDir, setDataDir] = useState("");
  const [backupBusy, setBackupBusy] = useState(false);
  const [backupNotice, setBackupNotice] = useState<string | null>(null);
  const [backupError, setBackupError] = useState<string | null>(null);
  const tr = (key: I18nKey) => translate(settings.language, key);

  useEffect(() => {
    isEnabled()
      .then((enabled) => setAutoLaunch(enabled))
      .catch(() => {
        // 插件不可用时保留 settings.json 中的值
      })
      .finally(() => setReady(true));
    getDataDir()
      .then(setDataDir)
      .catch(() => {});
  }, []);

  const toggleAutoLaunch = async () => {    if (!ready || busy) return;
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

  const changeLanguage = async (language: Language) => {
    if (language === settings.language || busy) return;
    setBusy(true);
    setError(null);
    try {
      const nextSettings = { ...settings, language };
      await saveSettings(nextSettings);
      onSettingsChange(nextSettings);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleOpenDataDir = async () => {
    setBackupError(null);
    try {
      await openDataDir();
    } catch (err) {
      setBackupError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleBackup = async () => {
    if (backupBusy) return;
    setBackupBusy(true);
    setBackupNotice(null);
    setBackupError(null);
    try {
      await backupData();
      setBackupNotice(tr("backupDone"));
    } catch (err) {
      setBackupError(tr("backupFailed"));
      console.warn("备份数据失败:", err);
    } finally {
      setBackupBusy(false);
    }
  };

  return (
    <div
      className="settings-popover"
      onMouseDown={(e) => e.stopPropagation()}
    >
      <div className="sp-header">
        <span>{tr("settings")}</span>
        <button className="sp-close" title={tr("close")} onClick={onClose}>
          ✕
        </button>
      </div>

      <label className="sp-select-row">
        <span>{tr("language")}</span>
        <select
          value={settings.language}
          disabled={busy}
          onChange={(e) => changeLanguage(e.target.value as Language)}
        >
          <option value="zh-CN">简体中文</option>
          <option value="en">English</option>
        </select>
      </label>

      <label className="sp-toggle">
        <span>{tr("autoLaunch")}</span>
        <input
          type="checkbox"
          checked={autoLaunch}
          disabled={!ready || busy}
          onChange={toggleAutoLaunch}
        />
      </label>

      {error && <div className="sp-error">{error}</div>}
      <div className="sp-hint">{tr("autoLaunchHint")}</div>

      <section className="sp-section">
        <div className="sp-label">{tr("dataLocation")}</div>
        <div className="sp-path" title={dataDir}>
          {dataDir}
        </div>
        <div className="sp-data-actions">
          <button type="button" className="sp-btn" onClick={handleOpenDataDir}>
            {tr("openDataDir")}
          </button>
          <button
            type="button"
            className="sp-btn"
            disabled={backupBusy}
            onClick={handleBackup}
          >
            {tr("backupData")}
          </button>
        </div>
        {backupNotice && <div className="sp-hint">{backupNotice}</div>}
        {backupError && <div className="sp-error">{backupError}</div>}
        <div className="sp-hint">{tr("dataLocationHint")}</div>
      </section>
    </div>
  );
}
