import React, { useEffect, useState } from "react";
import { RefreshCw, X } from "lucide-react";
import { api } from "../lib/tauri";
import type {
  ExtensionItem,
  Fingerprint,
  Profile,
  ProfileInput,
  ProfileStatus,
  ProxyItem,
} from "../types";

interface ProfileModalProps {
  profile: Profile | null;
  proxies: ProxyItem[];
  extensions: ExtensionItem[];
  statuses: ProfileStatus[];
  onSaveStatus: (name: string, color: string) => Promise<void>;
  onDeleteStatus: (name: string) => Promise<void>;
  onClose: () => void;
  onSave: (input: ProfileInput, existingId?: string) => Promise<void>;
}

type ModalTab = "general" | "proxy" | "fingerprint" | "extensions" | "cookies";

const DEFAULT_FP: Fingerprint = {
  os: "windows",
  userAgent:
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
  platform: "Win32",
  screenWidth: 1920,
  screenHeight: 1080,
  hardwareConcurrency: 8,
  deviceMemory: 8,
  webglVendor: "Google Inc. (NVIDIA)",
  webglRenderer:
    "ANGLE (NVIDIA, NVIDIA GeForce RTX 3070 Direct3D11 vs_5_0 ps_5_0, D3D11)",
  canvasNoiseSeed: 482913,
  audioNoiseSeed: 192837,
  webrtcMode: "altered",
  timezone: "America/New_York",
  locale: "en-US",
  doNotTrack: false,
};

export const ProfileModal: React.FC<ProfileModalProps> = ({
  profile,
  proxies,
  extensions,
  statuses,
  onSaveStatus,
  onDeleteStatus,
  onClose,
  onSave,
}) => {
  const [tab, setTab] = useState<ModalTab>("general");
  const [name, setName] = useState(profile?.name ?? "");
  const [status, setStatus] = useState(profile?.status ?? "Ready");
  const [showCustomStatus, setShowCustomStatus] = useState(false);
  const [customStatusName, setCustomStatusName] = useState("");
  const [customStatusColor, setCustomStatusColor] = useState("#a855f7");
  const [notes, setNotes] = useState(profile?.notes ?? "");
  const [tagsText, setTagsText] = useState(profile?.tags.join(", ") ?? "");
  const [proxyId, setProxyId] = useState<string>(profile?.proxyId ?? "");
  const [fingerprint, setFingerprint] = useState<Fingerprint>(
    profile?.fingerprint ?? DEFAULT_FP
  );
  const [extensionIds, setExtensionIds] = useState<string[]>(
    profile?.extensionIds ?? []
  );
  const [startupUrlsText, setStartupUrlsText] = useState(
    profile?.startupUrls.join("\n") ?? ""
  );
  const [cookiesJson, setCookiesJson] = useState(profile?.cookiesJson ?? "[]");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!profile) {
      api.generateFingerprint("windows").then(setFingerprint).catch(() => {});
    }
  }, [profile]);

  const handleRandomizeFp = async (os?: string) => {
    const targetOs = os ?? fingerprint.os;
    try {
      const fp = await api.generateFingerprint(targetOs);
      setFingerprint(fp);
    } catch {
      // ignore
    }
  };

  const toggleExt = (id: string) => {
    setExtensionIds((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    setSaving(true);
    try {
      const tags = tagsText
        .split(",")
        .map((t) => t.trim())
        .filter(Boolean);
      const startupUrls = startupUrlsText
        .split("\n")
        .map((u) => u.trim())
        .filter(Boolean);
      await onSave(
        {
          name: name.trim(),
          status,
          notes,
          proxyId: proxyId || null,
          fingerprint,
          tags,
          extensionIds,
          startupUrls,
          cookiesJson,
        },
        profile?.id
      );
      onClose();
    } finally {
      setSaving(false);
    }
  };

  const tabs: { id: ModalTab; label: string }[] = [
    { id: "general", label: "General" },
    { id: "proxy", label: "Proxy" },
    { id: "fingerprint", label: "Fingerprint" },
    { id: "extensions", label: "Extensions" },
    { id: "cookies", label: "Cookies & Tabs" },
  ];

  return (
    <div
      onClick={onClose}
      className="fixed inset-0 bg-black/80 backdrop-blur-xs flex items-center justify-center z-50 p-4"
    >
      <form
        onClick={(e) => e.stopPropagation()}
        onSubmit={handleSubmit}
        className="w-full max-w-2xl bg-[#111113] border border-[#27272a] rounded-lg shadow-2xl flex flex-col max-h-[88vh]"
      >
        {/* Header */}
        <div className="px-5 py-3.5 border-b border-[#27272a] flex items-center justify-between">
          <h2 className="text-sm font-semibold text-white">
            {profile ? `Edit Profile — ${profile.name}` : "Create Browser Profile"}
          </h2>
          <button
            type="button"
            onClick={onClose}
            className="btn-ghost p-1"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Tabs */}
        <div className="px-5 pt-2 border-b border-[#27272a] flex gap-1">
          {tabs.map((t) => (
            <button
              key={t.id}
              type="button"
              onClick={() => setTab(t.id)}
              className={`px-3 py-2 text-xs font-medium border-b-2 transition-colors ${
                tab === t.id
                  ? "border-[#3b82f6] text-white"
                  : "border-transparent text-[#71717a] hover:text-white"
              }`}
            >
              {t.label}
            </button>
          ))}
        </div>

        {/* Body */}
        <div className="p-5 overflow-y-auto space-y-4 flex-1 text-xs">
          {tab === "general" && (
            <>
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="block text-[#a1a1aa] mb-1">
                    Profile Name *
                  </label>
                  <input
                    required
                    value={name}
                    onChange={(e) => setName(e.target.value)}
                    placeholder="e.g. Account #01"
                    className="input-dark"
                  />
                </div>
                <div>
                  <label className="block text-[#a1a1aa] mb-1">Status</label>
                  <select
                    value={showCustomStatus ? "__custom__" : status}
                    onChange={(e) => {
                      if (e.target.value === "__custom__") {
                        setShowCustomStatus(true);
                      } else {
                        setShowCustomStatus(false);
                        setStatus(e.target.value);
                      }
                    }}
                    className="input-dark"
                  >
                    {statuses.map((s) => (
                      <option key={s.name} value={s.name}>
                        {s.name}
                      </option>
                    ))}
                    <option value="__custom__">+ Custom Status...</option>
                  </select>
                </div>
              </div>

              {showCustomStatus && (
                <div className="p-3 rounded-md bg-[#09090b] border border-[#27272a] space-y-2.5">
                  <div className="flex items-center gap-2">
                    <input
                      type="color"
                      value={customStatusColor}
                      onChange={(e) => setCustomStatusColor(e.target.value)}
                      className="w-8 h-8 rounded bg-transparent border border-[#27272a] cursor-pointer shrink-0"
                      title="Pick status color"
                    />
                    <input
                      value={customStatusName}
                      onChange={(e) => setCustomStatusName(e.target.value)}
                      placeholder="Custom status name (e.g. Farming, VIP)"
                      className="input-dark flex-1"
                    />
                    <button
                      type="button"
                      onClick={async () => {
                        const trimmed = customStatusName.trim();
                        if (!trimmed) return;
                        await onSaveStatus(trimmed, customStatusColor);
                        setStatus(trimmed);
                        setCustomStatusName("");
                        setShowCustomStatus(false);
                      }}
                      className="btn-primary shrink-0"
                    >
                      Add Status
                    </button>
                    <button
                      type="button"
                      onClick={() => setShowCustomStatus(false)}
                      className="btn-secondary shrink-0"
                    >
                      Cancel
                    </button>
                  </div>

                  {statuses.filter(
                    (s) =>
                      !["Ready", "Active", "Warmup", "Banned"].includes(s.name)
                  ).length > 0 && (
                    <div className="pt-1 border-t border-[#27272a]">
                      <div className="text-[11px] text-[#71717a] mb-1.5">
                        Manage custom statuses:
                      </div>
                      <div className="flex flex-wrap gap-1.5">
                        {statuses
                          .filter(
                            (s) =>
                              !["Ready", "Active", "Warmup", "Banned"].includes(
                                s.name
                              )
                          )
                          .map((s) => (
                            <span
                              key={s.name}
                              className="inline-flex items-center gap-1.5 px-2 py-0.5 rounded text-[11px] border"
                              style={{
                                backgroundColor: `${s.color}20`,
                                borderColor: `${s.color}55`,
                                color: s.color,
                              }}
                            >
                              {s.name}
                              <button
                                type="button"
                                onClick={async () => {
                                  await onDeleteStatus(s.name);
                                  if (status === s.name) setStatus("Ready");
                                }}
                                className="hover:text-white leading-none"
                                title={`Delete "${s.name}"`}
                              >
                                ×
                              </button>
                            </span>
                          ))}
                      </div>
                    </div>
                  )}
                </div>
              )}

              <div>
                <label className="block text-[#a1a1aa] mb-1">
                  Tags (comma-separated)
                </label>
                <input
                  value={tagsText}
                  onChange={(e) => setTagsText(e.target.value)}
                  placeholder="ecommerce, us-east, warmup"
                  className="input-dark"
                />
              </div>

              <div>
                <label className="block text-[#a1a1aa] mb-1">Notes</label>
                <textarea
                  rows={4}
                  value={notes}
                  onChange={(e) => setNotes(e.target.value)}
                  placeholder="Credentials, account notes, reminders..."
                  className="input-dark resize-none"
                />
              </div>
            </>
          )}

          {tab === "proxy" && (
            <div className="space-y-3">
              <div>
                <label className="block text-[#a1a1aa] mb-1">
                  Assigned Proxy
                </label>
                <select
                  value={proxyId}
                  onChange={(e) => setProxyId(e.target.value)}
                  className="input-dark font-mono"
                >
                  <option value="">No Proxy (Direct Connection)</option>
                  {proxies.map((p) => (
                    <option key={p.id} value={p.id}>
                      [{p.proxyType.toUpperCase()}] {p.name} — {p.host}:{p.port}
                      {p.lastCountry ? ` (${p.lastCountry})` : ""}
                    </option>
                  ))}
                </select>
              </div>
              <p className="text-[11px] text-[#71717a]">
                Authenticated HTTP/HTTPS proxies are automatically bridged via
                Beluga&apos;s local relay so Chromium never prompts for proxy
                credentials.
              </p>
            </div>
          )}

          {tab === "fingerprint" && (
            <div className="space-y-3">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <span className="text-[#a1a1aa]">OS Preset:</span>
                  {["windows", "macos", "linux"].map((os) => (
                    <button
                      key={os}
                      type="button"
                      onClick={() => handleRandomizeFp(os)}
                      className={`px-2.5 py-1 rounded text-[11px] border ${
                        fingerprint.os === os
                          ? "bg-[#2563eb] text-white border-[#2563eb] font-medium"
                          : "bg-[#09090b] text-[#a1a1aa] border-[#27272a] hover:text-white"
                      }`}
                    >
                      {os.toUpperCase()}
                    </button>
                  ))}
                </div>
                <button
                  type="button"
                  onClick={() => handleRandomizeFp()}
                  className="btn-secondary"
                >
                  <RefreshCw className="w-3 h-3" /> New Fingerprint
                </button>
              </div>

              <div>
                <label className="block text-[#a1a1aa] mb-1">User-Agent</label>
                <input
                  value={fingerprint.userAgent}
                  onChange={(e) =>
                    setFingerprint({ ...fingerprint, userAgent: e.target.value })
                  }
                  className="input-dark font-mono text-[11px]"
                />
              </div>

              <div className="grid grid-cols-4 gap-2.5">
                <div>
                  <label className="block text-[#a1a1aa] mb-1">Width</label>
                  <input
                    type="number"
                    value={fingerprint.screenWidth}
                    onChange={(e) =>
                      setFingerprint({
                        ...fingerprint,
                        screenWidth: Number(e.target.value),
                      })
                    }
                    className="input-dark font-mono"
                  />
                </div>
                <div>
                  <label className="block text-[#a1a1aa] mb-1">Height</label>
                  <input
                    type="number"
                    value={fingerprint.screenHeight}
                    onChange={(e) =>
                      setFingerprint({
                        ...fingerprint,
                        screenHeight: Number(e.target.value),
                      })
                    }
                    className="input-dark font-mono"
                  />
                </div>
                <div>
                  <label className="block text-[#a1a1aa] mb-1">CPU Cores</label>
                  <input
                    type="number"
                    value={fingerprint.hardwareConcurrency}
                    onChange={(e) =>
                      setFingerprint({
                        ...fingerprint,
                        hardwareConcurrency: Number(e.target.value),
                      })
                    }
                    className="input-dark font-mono"
                  />
                </div>
                <div>
                  <label className="block text-[#a1a1aa] mb-1">RAM (GB)</label>
                  <input
                    type="number"
                    value={fingerprint.deviceMemory}
                    onChange={(e) =>
                      setFingerprint({
                        ...fingerprint,
                        deviceMemory: Number(e.target.value),
                      })
                    }
                    className="input-dark font-mono"
                  />
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="block text-[#a1a1aa] mb-1">
                    WebGL Vendor
                  </label>
                  <input
                    value={fingerprint.webglVendor}
                    onChange={(e) =>
                      setFingerprint({
                        ...fingerprint,
                        webglVendor: e.target.value,
                      })
                    }
                    className="input-dark font-mono text-[11px]"
                  />
                </div>
                <div>
                  <label className="block text-[#a1a1aa] mb-1">
                    WebGL Renderer
                  </label>
                  <input
                    value={fingerprint.webglRenderer}
                    onChange={(e) =>
                      setFingerprint({
                        ...fingerprint,
                        webglRenderer: e.target.value,
                      })
                    }
                    className="input-dark font-mono text-[11px]"
                  />
                </div>
              </div>

              <div className="grid grid-cols-3 gap-3">
                <div>
                  <label className="block text-[#a1a1aa] mb-1">Timezone</label>
                  <input
                    value={fingerprint.timezone}
                    onChange={(e) =>
                      setFingerprint({ ...fingerprint, timezone: e.target.value })
                    }
                    className="input-dark font-mono"
                  />
                </div>
                <div>
                  <label className="block text-[#a1a1aa] mb-1">Locale</label>
                  <input
                    value={fingerprint.locale}
                    onChange={(e) =>
                      setFingerprint({ ...fingerprint, locale: e.target.value })
                    }
                    className="input-dark font-mono"
                  />
                </div>
                <div>
                  <label className="block text-[#a1a1aa] mb-1">WebRTC</label>
                  <select
                    value={fingerprint.webrtcMode}
                    onChange={(e) =>
                      setFingerprint({
                        ...fingerprint,
                        webrtcMode: e.target.value,
                      })
                    }
                    className="input-dark"
                  >
                    <option value="altered">Altered</option>
                    <option value="disabled">Disabled</option>
                    <option value="real">Real</option>
                  </select>
                </div>
              </div>
            </div>
          )}

          {tab === "extensions" && (
            <div className="space-y-2">
              <p className="text-[11px] text-[#71717a] mb-2">
                Select extensions to load for this profile. Extensions marked
                Global are always loaded automatically.
              </p>
              {extensions.length === 0 ? (
                <div className="py-8 text-center text-[#71717a] border border-dashed border-[#27272a] rounded-md">
                  No extensions added yet. Add unpacked extensions in the
                  Extensions tab.
                </div>
              ) : (
                extensions.map((ext) => {
                  const checked =
                    ext.enabledGlobally || extensionIds.includes(ext.id);
                  return (
                    <label
                      key={ext.id}
                      className="flex items-center justify-between p-2.5 rounded-md bg-[#09090b] border border-[#27272a] cursor-pointer hover:border-[#3f3f46]"
                    >
                      <div className="flex items-center gap-2.5">
                        <input
                          type="checkbox"
                          checked={checked}
                          disabled={ext.enabledGlobally}
                          onChange={() => toggleExt(ext.id)}
                          className="accent-white"
                        />
                        <div>
                          <div className="text-white font-medium">
                            {ext.name}
                          </div>
                          <div className="text-[10px] text-[#71717a] font-mono">
                            {ext.path}
                          </div>
                        </div>
                      </div>
                      {ext.enabledGlobally && (
                        <span className="text-[10px] px-1.5 py-0.5 rounded bg-[#2563eb]/20 text-[#60a5fa] border border-[#2563eb]/40 font-medium">
                          GLOBAL
                        </span>
                      )}
                    </label>
                  );
                })
              )}
            </div>
          )}

          {tab === "cookies" && (
            <div className="space-y-3">
              <div>
                <label className="block text-[#a1a1aa] mb-1">
                  Startup URLs (one per line)
                </label>
                <textarea
                  rows={3}
                  value={startupUrlsText}
                  onChange={(e) => setStartupUrlsText(e.target.value)}
                  placeholder="https://browserleaks.com/ip"
                  className="input-dark font-mono text-[11px]"
                />
              </div>
              <div>
                <label className="block text-[#a1a1aa] mb-1">
                  Cookies (JSON)
                </label>
                <textarea
                  rows={6}
                  value={cookiesJson}
                  onChange={(e) => setCookiesJson(e.target.value)}
                  placeholder='[{"name":"session","value":"...","domain":".example.com"}]'
                  className="input-dark font-mono text-[11px]"
                />
              </div>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="px-5 py-3 border-t border-[#27272a] flex items-center justify-end gap-2">
          <button type="button" onClick={onClose} className="btn-secondary">
            Cancel
          </button>
          <button type="submit" disabled={saving} className="btn-primary">
            {saving ? "Saving..." : profile ? "Save Changes" : "Create Profile"}
          </button>
        </div>
      </form>
    </div>
  );
};
