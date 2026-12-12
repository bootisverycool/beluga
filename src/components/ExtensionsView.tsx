import React, { useState } from "react";
import { FolderOpen, Plus, Trash2 } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import type { ExtensionItem } from "../types";

interface ExtensionsViewProps {
  extensions: ExtensionItem[];
  onAdd: (name: string, path: string, enabledGlobally: boolean) => Promise<void>;
  onToggleGlobal: (id: string, enabled: boolean) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
}

export const ExtensionsView: React.FC<ExtensionsViewProps> = ({
  extensions,
  onAdd,
  onToggleGlobal,
  onDelete,
}) => {
  const [name, setName] = useState("");
  const [path, setPath] = useState("");
  const [enabledGlobally, setEnabledGlobally] = useState(false);

  const handleBrowse = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Select Unpacked Chrome Extension Folder",
      });
      if (typeof selected === "string") {
        setPath(selected);
        if (!name) {
          const parts = selected.split(/[\\/]/);
          setName(parts[parts.length - 1] || "Extension");
        }
      }
    } catch {
      // ignore if dialog canceled or unavailable
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !path.trim()) return;
    await onAdd(name.trim(), path.trim(), enabledGlobally);
    setName("");
    setPath("");
    setEnabledGlobally(false);
  };

  return (
    <div className="flex flex-col h-full">
      <div className="h-14 px-5 border-b border-[#27272a] flex items-center justify-between bg-[#09090b] shrink-0">
        <div>
          <h1 className="text-sm font-semibold text-white">Extensions</h1>
          <p className="text-[11px] text-[#71717a]">
            Load unpacked Chromium extensions globally or per-profile
          </p>
        </div>
      </div>

      <form
        onSubmit={handleSubmit}
        className="px-5 py-3 bg-[#111113] border-b border-[#27272a] flex flex-wrap items-center gap-2 shrink-0"
      >
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Extension Name *"
          className="input-dark w-48"
          required
        />
        <div className="flex-1 flex gap-1.5 min-w-[260px]">
          <input
            value={path}
            onChange={(e) => setPath(e.target.value)}
            placeholder="Path to unpacked extension folder (contains manifest.json) *"
            className="input-dark font-mono text-xs flex-1"
            required
          />
          <button
            type="button"
            onClick={handleBrowse}
            className="btn-secondary shrink-0"
          >
            <FolderOpen className="w-3.5 h-3.5" /> Browse
          </button>
        </div>
        <label className="flex items-center gap-1.5 text-xs text-[#a1a1aa] px-2 cursor-pointer">
          <input
            type="checkbox"
            checked={enabledGlobally}
            onChange={(e) => setEnabledGlobally(e.target.checked)}
            className="accent-white"
          />
          Global
        </label>
        <button type="submit" className="btn-primary h-[34px]">
          <Plus className="w-3.5 h-3.5" /> Add
        </button>
      </form>

      <div className="flex-1 overflow-auto p-5 space-y-2">
        {extensions.length === 0 ? (
          <div className="py-16 text-center text-[#71717a] text-sm border border-dashed border-[#27272a] rounded-lg">
            No extensions added yet. Point Beluga to any unpacked Chrome
            extension directory.
          </div>
        ) : (
          extensions.map((ext) => (
            <div
              key={ext.id}
              className="p-3.5 rounded-md bg-[#111113] border border-[#27272a] flex items-center justify-between gap-4"
            >
              <div className="min-w-0">
                <div className="text-sm font-medium text-white flex items-center gap-2">
                  {ext.name}
                  {ext.enabledGlobally && (
                    <span className="text-[10px] px-1.5 py-0.5 rounded bg-[#2563eb]/20 text-[#60a5fa] border border-[#2563eb]/40 font-mono font-semibold">
                      GLOBAL
                    </span>
                  )}
                </div>
                <div className="text-[11px] text-[#71717a] font-mono truncate mt-0.5">
                  {ext.path}
                </div>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                <button
                  onClick={() => onToggleGlobal(ext.id, !ext.enabledGlobally)}
                  className="btn-secondary"
                >
                  {ext.enabledGlobally ? "Make Per-Profile" : "Enable Globally"}
                </button>
                <button
                  onClick={() => onDelete(ext.id)}
                  className="btn-ghost"
                  title="Remove extension"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
};
