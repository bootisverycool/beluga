import React, { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { Sidebar } from "./components/Sidebar";
import { ProfilesTable } from "./components/ProfilesTable";
import { ProfileModal } from "./components/ProfileModal";
import { ProxiesView } from "./components/ProxiesView";
import { ExtensionsView } from "./components/ExtensionsView";
import { TagsView } from "./components/TagsView";
import { SettingsView } from "./components/SettingsView";
import { api } from "./lib/tauri";
import type {
  AppSettings,
  DetectedBrowser,
  ExtensionItem,
  NavTab,
  Profile,
  ProfileInput,
  ProfileStatus,
  ProxyInput,
  ProxyItem,
  Tag,
} from "./types";

export function App() {
  const [activeTab, setActiveTab] = useState<NavTab>("profiles");
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [proxies, setProxies] = useState<ProxyItem[]>([]);
  const [extensions, setExtensions] = useState<ExtensionItem[]>([]);
  const [tags, setTags] = useState<Tag[]>([]);
  const [statuses, setStatuses] = useState<ProfileStatus[]>([
    { name: "Ready", color: "#3b82f6" },
    { name: "Active", color: "#22c55e" },
    { name: "Warmup", color: "#eab308" },
    { name: "Banned", color: "#ef4444" },
  ]);
  const [runningIds, setRunningIds] = useState<string[]>([]);
  const [settings, setSettings] = useState<AppSettings>({
    browserPath: "",
    dataDir: "",
    defaultStartupUrl: "",
  });
  const [detectedBrowsers, setDetectedBrowsers] = useState<DetectedBrowser[]>(
    []
  );

  const [modalOpen, setModalOpen] = useState(false);
  const [editingProfile, setEditingProfile] = useState<Profile | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const initialZoom = (() => {
    const saved = Number(localStorage.getItem("beluga_zoom"));
    return Number.isFinite(saved) && saved >= 0.7 && saved <= 2.2 ? saved : 1.0;
  })();
  const zoomLevelRef = useRef<number>(initialZoom);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast(null), 3000);
  }, []);

  // GUI Scaling via Ctrl + / Ctrl - / Ctrl 0
  useEffect(() => {
    const applyZoom = async (next: number) => {
      const clamped = Math.round(Math.min(2.2, Math.max(0.7, next)) * 10) / 10;
      zoomLevelRef.current = clamped;
      localStorage.setItem("beluga_zoom", String(clamped));
      try {
        await getCurrentWebview().setZoom(clamped);
      } catch {
        document.documentElement.style.zoom = String(clamped);
      }
      return clamped;
    };

    if (zoomLevelRef.current !== 1.0) {
      void applyZoom(zoomLevelRef.current);
    }

    const onKeyDown = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey)) return;
      if (e.key === "=" || e.key === "+" || e.code === "NumpadAdd") {
        e.preventDefault();
        void applyZoom(zoomLevelRef.current + 0.1).then((z) =>
          showToast(`Zoom ${Math.round(z * 100)}%`)
        );
      } else if (e.key === "-" || e.key === "_" || e.code === "NumpadSubtract") {
        e.preventDefault();
        void applyZoom(zoomLevelRef.current - 0.1).then((z) =>
          showToast(`Zoom ${Math.round(z * 100)}%`)
        );
      } else if (e.key === "0" || e.code === "Numpad0") {
        e.preventDefault();
        void applyZoom(1.0).then(() => showToast("Zoom 100%"));
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [showToast]);

  const refreshAll = useCallback(async () => {
    try {
      const [p, px, ext, tg, run, st, det, stats] = await Promise.all([
        api.listProfiles(),
        api.listProxies(),
        api.listExtensions(),
        api.listTags(),
        api.getRunningProfiles(),
        api.getSettings(),
        api.getDetectedBrowsers(),
        api.listStatuses(),
      ]);
      setProfiles(p);
      setProxies(px);
      setExtensions(ext);
      setTags(tg);
      setRunningIds(run);
      setSettings(st);
      setDetectedBrowsers(det);
      setStatuses(stats);
    } catch (err) {
      showToast(`Error loading data: ${String(err)}`);
    }
  }, [showToast]);

  useEffect(() => {
    refreshAll();
    const interval = setInterval(() => {
      api
        .getRunningProfiles()
        .then(setRunningIds)
        .catch(() => {});
    }, 2500);
    return () => clearInterval(interval);
  }, [refreshAll]);

  const handleSaveProfile = async (input: ProfileInput, existingId?: string) => {
    try {
      if (existingId) {
        await api.updateProfile(existingId, input);
        showToast("Profile updated");
      } else {
        await api.createProfile(input);
        showToast("Profile created");
      }
      await refreshAll();
    } catch (err) {
      showToast(`Failed to save profile: ${String(err)}`);
    }
  };

  const handleCloneProfile = async (id: string) => {
    try {
      await api.cloneProfile(id);
      showToast("Profile cloned with fresh fingerprint");
      await refreshAll();
    } catch (err) {
      showToast(`Clone failed: ${String(err)}`);
    }
  };

  const handleDeleteProfiles = async (ids: string[]) => {
    try {
      await api.deleteProfiles(ids);
      showToast(`Deleted ${ids.length} profile(s)`);
      await refreshAll();
    } catch (err) {
      showToast(`Delete failed: ${String(err)}`);
    }
  };

  const handleLaunchProfile = async (id: string) => {
    try {
      await api.launchProfile(id);
      const run = await api.getRunningProfiles();
      setRunningIds(run);
    } catch (err) {
      showToast(`Launch failed: ${String(err)}`);
    }
  };

  const handleStopProfile = async (id: string) => {
    try {
      await api.stopProfile(id);
      const run = await api.getRunningProfiles();
      setRunningIds(run);
    } catch (err) {
      showToast(`Stop failed: ${String(err)}`);
    }
  };

  const handleBulkAddTag = async (ids: string[], tag: string) => {
    try {
      await api.bulkAddTag(ids, tag);
      showToast(`Added tag #${tag} to ${ids.length} profile(s)`);
      await refreshAll();
    } catch (err) {
      showToast(`Bulk tag failed: ${String(err)}`);
    }
  };

  return (
    <div className="h-screen w-screen flex bg-[#09090b] text-white overflow-hidden">
      <Sidebar
        activeTab={activeTab}
        onSelect={setActiveTab}
        counts={{
          profiles: profiles.length,
          running: runningIds.length,
          proxiedProfiles: profiles.filter((p) => Boolean(p.proxyId)).length,
          proxies: proxies.length,
          activeProxies: proxies.filter((p) => p.status === "active").length,
          extensions: extensions.length,
          tags: tags.length,
        }}
      />

      <main className="flex-1 min-w-0 h-full bg-[#09090b] relative">
        {activeTab === "profiles" && (
          <ProfilesTable
            profiles={profiles}
            proxies={proxies}
            tags={tags}
            statuses={statuses}
            runningIds={runningIds}
            onCreate={() => {
              setEditingProfile(null);
              setModalOpen(true);
            }}
            onEdit={(p) => {
              setEditingProfile(p);
              setModalOpen(true);
            }}
            onClone={handleCloneProfile}
            onDelete={handleDeleteProfiles}
            onLaunch={handleLaunchProfile}
            onStop={handleStopProfile}
            onBulkAddTag={handleBulkAddTag}
            onQuickStatusChange={async (profile, newStatus) => {
              try {
                await api.updateProfile(profile.id, {
                  name: profile.name,
                  status: newStatus,
                  notes: profile.notes,
                  proxyId: profile.proxyId,
                  fingerprint: profile.fingerprint,
                  startupUrls: profile.startupUrls,
                  cookiesJson: profile.cookiesJson,
                  tags: profile.tags,
                  extensionIds: profile.extensionIds,
                });
                await refreshAll();
              } catch (err) {
                showToast(`Failed to update status: ${String(err)}`);
              }
            }}
          />
        )}

        {activeTab === "proxies" && (
          <ProxiesView
            proxies={proxies}
            onCreate={async (input: ProxyInput) => {
              await api.createProxy(input);
              await refreshAll();
            }}
            onBulkImport={async (text: string) => {
              const added = await api.bulkImportProxies(text);
              showToast(`Imported ${added.length} proxy(ies)`);
              await refreshAll();
            }}
            onTest={async (id: string) => {
              const res = await api.testProxy(id);
              showToast(
                res.ok
                  ? `Proxy active: ${res.ip} (${res.latencyMs}ms)`
                  : `Proxy failed: ${res.error}`
              );
              await refreshAll();
            }}
            onDelete={async (ids: string[]) => {
              await api.deleteProxies(ids);
              await refreshAll();
            }}
          />
        )}

        {activeTab === "extensions" && (
          <ExtensionsView
            extensions={extensions}
            onAdd={async (name, path, enabledGlobally) => {
              try {
                await api.addExtension(name, path, enabledGlobally);
                showToast(`Extension "${name}" added`);
                await refreshAll();
              } catch (err) {
                showToast(String(err));
              }
            }}
            onToggleGlobal={async (id, enabled) => {
              await api.toggleExtensionGlobal(id, enabled);
              await refreshAll();
            }}
            onDelete={async (id) => {
              await api.deleteExtension(id);
              await refreshAll();
            }}
          />
        )}

        {activeTab === "tags" && (
          <TagsView
            tags={tags}
            statuses={statuses}
            profiles={profiles}
            onCreateTag={async (name) => {
              await api.createTag(name);
              await refreshAll();
            }}
            onDeleteTag={async (name) => {
              await api.deleteTag(name);
              await refreshAll();
            }}
            onSaveStatus={async (name, color) => {
              await api.saveStatus(name, color);
              await refreshAll();
              showToast(`Status "${name}" saved`);
            }}
            onDeleteStatus={async (name) => {
              await api.deleteStatus(name);
              await refreshAll();
              showToast(`Status "${name}" deleted`);
            }}
          />
        )}

        {activeTab === "settings" && (
          <SettingsView
            settings={settings}
            detectedBrowsers={detectedBrowsers}
            onSave={async (st) => {
              await api.saveSettings(st);
              setSettings(st);
              showToast("Settings saved");
            }}
          />
        )}

        {/* Toast Notification */}
        {toast && (
          <div className="fixed bottom-4 right-4 bg-[#18181b] text-white px-3.5 py-2 rounded-md shadow-xl text-xs font-medium z-50 border border-[#27272a] border-l-2 border-l-[#3b82f6]">
            {toast}
          </div>
        )}
      </main>

      {modalOpen && (
        <ProfileModal
          profile={editingProfile}
          proxies={proxies}
          extensions={extensions}
          statuses={statuses}
          onSaveStatus={async (name, color) => {
            await api.saveStatus(name, color);
            await refreshAll();
            showToast(`Status "${name}" saved`);
          }}
          onDeleteStatus={async (name) => {
            await api.deleteStatus(name);
            await refreshAll();
            showToast(`Status "${name}" deleted`);
          }}
          onClose={() => setModalOpen(false)}
          onSave={handleSaveProfile}
        />
      )}
    </div>
  );
}

export default App;
