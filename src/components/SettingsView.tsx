import React, { useEffect, useState } from "react";
import { Check, FolderOpen, Save } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import type { AppSettings, DetectedBrowser } from "../types";

interface SettingsViewProps {
  settings: AppSettings;
  detectedBrowsers: DetectedBrowser[];
  onSave: (settings: AppSettings) => Promise<void>;
}

export const SettingsView: React.FC<SettingsViewProps> = ({
  settings,
  detectedBrowsers,
  onSave,
}) => {
  const [browserPath, setBrowserPath] = useState(settings.browserPath);
  const [dataDir, setDataDir] = useState(settings.dataDir);
  const [defaultStartupUrl, setDefaultStartupUrl] = useState(
    settings.defaultStartupUrl
  );
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    setBrowserPath(settings.browserPath);
    setDataDir(settings.dataDir);
    setDefaultStartupUrl(settings.defaultStartupUrl);
  }, [settings]);

  const handlePickBrowser = async () => {
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        title: "Select Chromium / Chrome / Brave Executable",
      });
      if (typeof selected === "string") setBrowserPath(selected);
    } catch {
      // ignore
    }
  };

  const handlePickDataDir = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Select Profile Storage Directory",
      });
      if (typeof selected === "string") setDataDir(selected);
    } catch {
      // ignore
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    await onSave({ browserPath, dataDir, defaultStartupUrl });
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  return (
    <div className="flex flex-col h-full">
      <div className="h-14 px-5 border-b border-[#27272a] flex items-center justify-between bg-[#09090b] shrink-0">
        <div>
          <h1 className="text-sm font-semibold text-white">Settings</h1>
          <p className="text-[11px] text-[#71717a]">
            Configure Chromium executable, profile storage, and defaults
          </p>
        </div>
      </div>

      <form
        onSubmit={handleSubmit}
        className="flex-1 overflow-auto p-6 max-w-2xl space-y-6 text-xs"
      >
        {/* Detected Browsers */}
        <div className="space-y-2">
          <label className="block text-[#a1a1aa] font-medium">
            Detected System Browsers
          </label>
          {detectedBrowsers.length === 0 ? (
            <div className="p-3 rounded-md bg-[#111113] border border-[#27272a] text-[#71717a]">
              No Chromium-based browser auto-detected. Browse to select Chrome,
              Brave, Edge, or Chromium manually below.
            </div>
          ) : (
            <div className="space-y-1.5">
              {detectedBrowsers.map((b) => {
                const selected = browserPath === b.path;
                return (
                  <button
                    key={b.path}
                    type="button"
                    onClick={() => setBrowserPath(b.path)}
                    className={`w-full text-left p-2.5 rounded-md border flex items-center justify-between transition-colors ${
                      selected
                        ? "bg-[#2563eb]/15 text-white border-[#3b82f6]"
                        : "bg-[#111113] text-white border-[#27272a] hover:border-[#3f3f46]"
                    }`}
                  >
                    <div>
                      <div className="font-medium">{b.name}</div>
                      <div
                        className={`text-[10px] font-mono ${
                          selected ? "text-[#93c5fd]" : "text-[#71717a]"
                        }`}
                      >
                        {b.path}
                      </div>
                    </div>
                    {selected && <Check className="w-4 h-4 text-[#60a5fa]" />}
                  </button>
                );
              })}
            </div>
          )}
        </div>

        {/* Custom Browser Path */}
        <div className="space-y-1.5">
          <label className="block text-[#a1a1aa] font-medium">
            Browser Executable Path (leave blank for auto-detect)
          </label>
          <div className="flex gap-2">
            <input
              value={browserPath}
              onChange={(e) => setBrowserPath(e.target.value)}
              placeholder="C:\Program Files\Google\Chrome\Application\chrome.exe"
              className="input-dark font-mono flex-1"
            />
            <button
              type="button"
              onClick={handlePickBrowser}
              className="btn-secondary"
            >
              <FolderOpen className="w-3.5 h-3.5" /> Browse
            </button>
          </div>
        </div>

        {/* Profile Storage Directory */}
        <div className="space-y-1.5">
          <label className="block text-[#a1a1aa] font-medium">
            Isolated Profile Data Directory
          </label>
          <div className="flex gap-2">
            <input
              value={dataDir}
              onChange={(e) => setDataDir(e.target.value)}
              className="input-dark font-mono flex-1"
            />
            <button
              type="button"
              onClick={handlePickDataDir}
              className="btn-secondary"
            >
              <FolderOpen className="w-3.5 h-3.5" /> Browse
            </button>
          </div>
        </div>

        {/* Default Startup URL */}
        <div className="space-y-1.5">
          <label className="block text-[#a1a1aa] font-medium">
            Default Startup URL
          </label>
          <input
            value={defaultStartupUrl}
            onChange={(e) => setDefaultStartupUrl(e.target.value)}
            placeholder="https://browserleaks.com/ip"
            className="input-dark font-mono"
          />
        </div>

        <div className="pt-2">
          <button type="submit" className="btn-primary">
            <Save className="w-3.5 h-3.5" />
            {saved ? "Saved!" : "Save Settings"}
          </button>
        </div>
      </form>
    </div>
  );
};
