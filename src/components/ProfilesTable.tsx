import React, { useMemo, useState } from "react";
import {
  Copy,
  Edit3,
  Eye,
  Play,
  Plus,
  Search,
  Square,
  Tag as TagIcon,
  Trash2,
} from "lucide-react";
import type { Profile, ProfileStatus, ProxyItem, Tag } from "../types";

interface ProfilesTableProps {
  profiles: Profile[];
  proxies: ProxyItem[];
  tags: Tag[];
  statuses: ProfileStatus[];
  runningIds: string[];
  onCreate: () => void;
  onEdit: (profile: Profile) => void;
  onClone: (id: string) => void;
  onDelete: (ids: string[]) => void;
  onLaunch: (id: string) => void;
  onStop: (id: string) => void;
  onBulkAddTag: (ids: string[], tag: string) => void;
  onQuickStatusChange: (profile: Profile, newStatus: string) => void;
}

const DEFAULT_STATUS_COLORS: Record<string, string> = {
  Ready: "#3b82f6",
  Active: "#22c55e",
  Warmup: "#eab308",
  Banned: "#ef4444",
};

const SKIP_DELETE_CONFIRM_KEY = "beluga_skip_delete_confirm";
const HIDDEN_NOTES_KEY = "beluga_hidden_notes";

function readHiddenNoteIds(): string[] {
  try {
    const raw = localStorage.getItem(HIDDEN_NOTES_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed)
      ? parsed.filter((id): id is string => typeof id === "string")
      : [];
  } catch {
    return [];
  }
}

function maskNote(note: string): string {
  const length = Math.min(Math.max(note.trim().length, 6), 18);
  return "*".repeat(length);
}

export const ProfilesTable: React.FC<ProfilesTableProps> = ({
  profiles,
  proxies,
  tags,
  statuses,
  runningIds,
  onCreate,
  onEdit,
  onClone,
  onDelete,
  onLaunch,
  onStop,
  onBulkAddTag,
  onQuickStatusChange,
}) => {
  const [search, setSearch] = useState("");
  const [selectedTag, setSelectedTag] = useState<string>("all");
  const [selectedStatus, setSelectedStatus] = useState<string>("all");
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [bulkTagInput, setBulkTagInput] = useState("");
  const [showBulkTag, setShowBulkTag] = useState(false);
  const [openStatusMenuId, setOpenStatusMenuId] = useState<string | null>(null);
  const [hiddenNoteIds, setHiddenNoteIds] = useState<string[]>(readHiddenNoteIds);

  // Delete confirmation modal state
  const [pendingDeleteIds, setPendingDeleteIds] = useState<string[] | null>(
    null
  );
  const [dontAskAgain, setDontAskAgain] = useState(false);

  const proxyMap = useMemo(() => {
    const m = new Map<string, ProxyItem>();
    proxies.forEach((p) => m.set(p.id, p));
    return m;
  }, [proxies]);

  const statusColorMap = useMemo(() => {
    const m = new Map<string, string>(Object.entries(DEFAULT_STATUS_COLORS));
    statuses.forEach((s) => m.set(s.name, s.color));
    return m;
  }, [statuses]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return profiles.filter((p) => {
      if (selectedTag !== "all" && !p.tags.includes(selectedTag)) return false;
      if (selectedStatus !== "all" && p.status !== selectedStatus) return false;
      if (!q) return true;
      return (
        p.name.toLowerCase().includes(q) ||
        (!hiddenNoteIds.includes(p.id) && p.notes.toLowerCase().includes(q)) ||
        p.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [profiles, search, selectedTag, selectedStatus, hiddenNoteIds]);

  const toggleNoteHidden = (id: string) => {
    setHiddenNoteIds((prev) => {
      const next = prev.includes(id)
        ? prev.filter((hiddenId) => hiddenId !== id)
        : [...prev, id];
      localStorage.setItem(HIDDEN_NOTES_KEY, JSON.stringify(next));
      return next;
    });
  };

  const toggleSelectAll = () => {
    if (selectedIds.length === filtered.length && filtered.length > 0) {
      setSelectedIds([]);
    } else {
      setSelectedIds(filtered.map((p) => p.id));
    }
  };

  const toggleSelect = (id: string) => {
    setSelectedIds((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );
  };

  const handleBulkStart = () => {
    selectedIds.forEach((id) => {
      if (!runningIds.includes(id)) onLaunch(id);
    });
  };

  const handleBulkStop = () => {
    selectedIds.forEach((id) => {
      if (runningIds.includes(id)) onStop(id);
    });
  };

  const requestDelete = (ids: string[], e: React.MouseEvent) => {
    if (ids.length === 0) return;
    const skipSaved = localStorage.getItem(SKIP_DELETE_CONFIRM_KEY) === "true";
    if (e.shiftKey || skipSaved) {
      onDelete(ids);
      setSelectedIds((prev) => prev.filter((id) => !ids.includes(id)));
      return;
    }
    setDontAskAgain(false);
    setPendingDeleteIds(ids);
  };

  const confirmDelete = () => {
    if (!pendingDeleteIds) return;
    if (dontAskAgain) {
      localStorage.setItem(SKIP_DELETE_CONFIRM_KEY, "true");
    }
    onDelete(pendingDeleteIds);
    setSelectedIds((prev) =>
      prev.filter((id) => !pendingDeleteIds.includes(id))
    );
    setPendingDeleteIds(null);
  };

  const handleApplyBulkTag = () => {
    if (!bulkTagInput.trim() || selectedIds.length === 0) return;
    onBulkAddTag(selectedIds, bulkTagInput.trim());
    setBulkTagInput("");
    setShowBulkTag(false);
  };

  return (
    <div className="flex flex-col h-full">
      {/* Top Toolbar */}
      <div className="h-14 px-5 border-b border-[#27272a] flex items-center justify-between gap-3 bg-[#09090b] shrink-0">
        <div className="flex items-center gap-2.5 flex-1 max-w-2xl">
          <div className="relative flex-1">
            <Search className="w-3.5 h-3.5 text-[#71717a] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search profiles, notes, tags..."
              className="input-dark pl-9"
            />
          </div>

          <select
            value={selectedTag}
            onChange={(e) => setSelectedTag(e.target.value)}
            className="bg-[#111113] border border-[#27272a] rounded-md px-2.5 py-1.5 text-xs text-white focus:outline-none focus:border-[#3b82f6]"
          >
            <option value="all">All Tags</option>
            {tags.map((t) => (
              <option key={t.id} value={t.name}>
                #{t.name}
              </option>
            ))}
          </select>

          <select
            value={selectedStatus}
            onChange={(e) => setSelectedStatus(e.target.value)}
            className="bg-[#111113] border border-[#27272a] rounded-md px-2.5 py-1.5 text-xs text-white focus:outline-none focus:border-[#3b82f6]"
          >
            <option value="all">All Statuses</option>
            {statuses.map((s) => (
              <option key={s.name} value={s.name}>
                {s.name}
              </option>
            ))}
          </select>
        </div>

        <button onClick={onCreate} className="btn-primary">
          <Plus className="w-3.5 h-3.5" />
          New Profile
        </button>
      </div>

      {/* Bulk Action Bar */}
      {selectedIds.length > 0 && (
        <div className="px-5 py-2 bg-[#111113] border-b border-[#27272a] flex items-center justify-between gap-3 shrink-0">
          <span className="text-xs text-white font-mono">
            {selectedIds.length} selected
          </span>
          <div className="flex items-center gap-2">
            <button onClick={handleBulkStart} className="btn-secondary">
              <Play className="w-3 h-3" /> Start
            </button>
            <button onClick={handleBulkStop} className="btn-secondary">
              <Square className="w-3 h-3" /> Stop
            </button>
            {showBulkTag ? (
              <div className="flex items-center gap-1.5">
                <input
                  value={bulkTagInput}
                  onChange={(e) => setBulkTagInput(e.target.value)}
                  onKeyDown={(e) => e.key === "Enter" && handleApplyBulkTag()}
                  placeholder="Tag name..."
                  className="bg-[#09090b] border border-[#27272a] rounded px-2 py-1 text-xs text-white w-32 focus:outline-none focus:border-[#3b82f6]"
                  autoFocus
                />
                <button onClick={handleApplyBulkTag} className="btn-primary">
                  Apply
                </button>
              </div>
            ) : (
              <button
                onClick={() => setShowBulkTag(true)}
                className="btn-secondary"
              >
                <TagIcon className="w-3 h-3" /> Add Tag
              </button>
            )}
            <button
              onClick={(e) => requestDelete(selectedIds, e)}
              className="btn-danger"
              title="Delete selected (Shift+Click to skip confirmation)"
            >
              <Trash2 className="w-3 h-3" /> Delete
            </button>
          </div>
        </div>
      )}

      {/* Table */}
      <div className="flex-1 overflow-auto">
        <table className="w-full text-left border-collapse">
          <thead className="sticky top-0 bg-[#111113] border-b border-[#27272a] text-[11px] uppercase tracking-wider text-[#71717a] z-10">
            <tr>
              <th className="py-2.5 pl-5 pr-2 w-8">
                <input
                  type="checkbox"
                  checked={
                    filtered.length > 0 &&
                    selectedIds.length === filtered.length
                  }
                  onChange={toggleSelectAll}
                  className="accent-[#2563eb] rounded"
                />
              </th>
              <th className="py-2.5 px-3 text-left">Profile</th>
              <th className="py-2.5 px-3 text-left">Status</th>
              <th className="py-2.5 px-3 text-left">Proxy</th>
              <th className="py-2.5 px-3 text-left">Tags</th>
              <th className="py-2.5 px-3 text-left">Notes</th>
              <th className="py-2.5 pl-3 pr-5 text-left">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[#18181b] text-xs">
            {filtered.length === 0 ? (
              <tr>
                <td
                  colSpan={7}
                  className="py-16 text-center text-[#71717a] text-sm"
                >
                  {profiles.length === 0
                    ? 'No browser profiles yet. Click "New Profile" to create your first isolated profile.'
                    : "No profiles match your current filters."}
                </td>
              </tr>
            ) : (
              filtered.map((p) => {
                const isRunning = runningIds.includes(p.id);
                const proxy = p.proxyId ? proxyMap.get(p.proxyId) : undefined;
                const isSelected = selectedIds.includes(p.id);
                const statusColor =
                  statusColorMap.get(p.status) ?? "#a1a1aa";
                return (
                  <tr
                    key={p.id}
                    className={`transition-colors ${
                      isSelected ? "bg-[#18181b]" : "hover:bg-[#111113]"
                    }`}
                  >
                    <td className="py-3 pl-5 pr-2">
                      <input
                        type="checkbox"
                        checked={isSelected}
                        onChange={() => toggleSelect(p.id)}
                        className="accent-[#2563eb] rounded"
                      />
                    </td>
                    <td className="py-3 px-3">
                      <div>
                        <div className="font-medium text-white">{p.name}</div>
                        <div className="text-[10px] text-[#71717a] font-mono">
                          {p.fingerprint.os.toUpperCase()} ·{" "}
                          {p.fingerprint.screenWidth}x
                          {p.fingerprint.screenHeight}
                        </div>
                      </div>
                    </td>
                    <td className="py-3 px-3 relative">
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          setOpenStatusMenuId(
                            openStatusMenuId === p.id ? null : p.id
                          );
                        }}
                        className="inline-flex items-center px-2 py-0.5 rounded text-[11px] font-medium border hover:brightness-110 transition-all cursor-pointer"
                        style={{
                          backgroundColor: `${statusColor}20`,
                          borderColor: `${statusColor}55`,
                          color: statusColor,
                        }}
                        title="Click to change status"
                      >
                        {p.status}
                      </button>

                      {openStatusMenuId === p.id && (
                        <>
                          <div
                            className="fixed inset-0 z-20"
                            onClick={() => setOpenStatusMenuId(null)}
                          />
                          <div className="absolute left-3 top-10 z-30 w-36 bg-[#111113] border border-[#27272a] rounded-md shadow-xl py-1">
                            {statuses.map((s) => (
                              <button
                                key={s.name}
                                type="button"
                                onClick={() => {
                                  setOpenStatusMenuId(null);
                                  if (s.name !== p.status) {
                                    onQuickStatusChange(p, s.name);
                                  }
                                }}
                                className={`w-full text-left px-2.5 py-1.5 text-xs flex items-center gap-2 hover:bg-[#18181b] transition-colors ${
                                  s.name === p.status
                                    ? "text-white font-medium"
                                    : "text-[#a1a1aa]"
                                }`}
                              >
                                <span
                                  className="w-2 h-2 rounded-full shrink-0"
                                  style={{ backgroundColor: s.color }}
                                />
                                <span className="truncate">{s.name}</span>
                              </button>
                            ))}
                          </div>
                        </>
                      )}
                    </td>
                    <td className="py-3 px-3 font-mono text-[11px] text-[#a1a1aa]">
                      {proxy ? (
                        <div>
                          <div className="text-white">
                            {proxy.proxyType.toUpperCase()} {proxy.host}:
                            {proxy.port}
                          </div>
                          {proxy.lastCountry && (
                            <div className="text-[10px] text-[#71717a]">
                              {proxy.lastCountry}{" "}
                              {proxy.lastLatencyMs
                                ? `· ${proxy.lastLatencyMs}ms`
                                : ""}
                            </div>
                          )}
                        </div>
                      ) : (
                        <span className="text-[#52525b]">Direct</span>
                      )}
                    </td>
                    <td className="py-3 px-3">
                      <div className="flex flex-wrap gap-1">
                        {p.tags.length === 0 ? (
                          <span className="text-[#52525b]">—</span>
                        ) : (
                          p.tags.map((t) => (
                            <span
                              key={t}
                              className="px-1.5 py-0.5 rounded bg-[#18181b] border border-[#27272a] text-[10px] text-zinc-300"
                            >
                              #{t}
                            </span>
                          ))
                        )}
                      </div>
                    </td>
                    <td className="py-3 px-3 max-w-[220px]">
                      {p.notes ? (
                        <div className="group flex items-center gap-1.5 min-w-0">
                          <span
                            className={`truncate ${
                              hiddenNoteIds.includes(p.id)
                                ? "font-mono tracking-wider text-[#71717a]"
                                : "text-[#a1a1aa]"
                            }`}
                          >
                            {hiddenNoteIds.includes(p.id)
                              ? maskNote(p.notes)
                              : p.notes}
                          </span>
                          <button
                            type="button"
                            onClick={() => toggleNoteHidden(p.id)}
                            className="shrink-0 p-0.5 rounded text-[#71717a] opacity-0 group-hover:opacity-100 hover:text-white focus-visible:opacity-100 transition-opacity"
                            title={
                              hiddenNoteIds.includes(p.id)
                                ? "Show note"
                                : "Hide note"
                            }
                            aria-label={
                              hiddenNoteIds.includes(p.id)
                                ? "Show note"
                                : "Hide note"
                            }
                            aria-pressed={hiddenNoteIds.includes(p.id)}
                          >
                            <Eye className="w-3.5 h-3.5" />
                          </button>
                        </div>
                      ) : (
                        <span className="text-[#52525b]">—</span>
                      )}
                    </td>
                    <td className="py-3 pl-3 pr-5">
                      <div className="flex items-center justify-start gap-1.5">
                        {isRunning ? (
                          <button
                            onClick={() => onStop(p.id)}
                            className="btn-secondary"
                            title="Stop browser"
                          >
                            <Square className="w-3 h-3 fill-white" />
                            Stop
                          </button>
                        ) : (
                          <button
                            onClick={() => onLaunch(p.id)}
                            className="btn-primary"
                            title="Launch browser"
                          >
                            <Play className="w-3 h-3 fill-white" />
                            Start
                          </button>
                        )}
                        <button
                          onClick={() => onEdit(p)}
                          className="btn-ghost"
                          title="Edit profile"
                        >
                          <Edit3 className="w-3.5 h-3.5" />
                        </button>
                        <button
                          onClick={() => onClone(p.id)}
                          className="btn-ghost"
                          title="Clone profile"
                        >
                          <Copy className="w-3.5 h-3.5" />
                        </button>
                        <button
                          onClick={(e) => requestDelete([p.id], e)}
                          className="btn-ghost hover:text-red-400"
                          title="Delete profile (Shift+Click to skip confirmation)"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })
            )}
          </tbody>
        </table>
      </div>

      {/* Delete Confirmation Modal */}
      {pendingDeleteIds && (
        <div className="fixed inset-0 bg-black/80 backdrop-blur-xs flex items-center justify-center z-50 p-4">
          <div className="w-full max-w-sm bg-[#111113] border border-[#27272a] rounded-lg shadow-2xl p-5 space-y-4">
            <div>
              <h3 className="text-sm font-semibold text-white">
                {pendingDeleteIds.length === 1
                  ? "Delete Profile?"
                  : `Delete ${pendingDeleteIds.length} Profiles?`}
              </h3>
              <p className="text-xs text-[#a1a1aa] mt-1.5 leading-relaxed">
                Are you sure? This will permanently remove the selected{" "}
                {pendingDeleteIds.length === 1 ? "profile" : "profiles"} and all
                isolated browser data. Tip: hold{" "}
                <kbd className="px-1 py-0.5 rounded bg-[#18181b] border border-[#27272a] font-mono text-[10px] text-white">
                  Shift
                </kbd>{" "}
                while clicking delete to skip this prompt.
              </p>
            </div>

            <label className="flex items-center gap-2 text-xs text-[#a1a1aa] cursor-pointer select-none">
              <input
                type="checkbox"
                checked={dontAskAgain}
                onChange={(e) => setDontAskAgain(e.target.checked)}
                className="accent-[#2563eb] rounded"
              />
              Don&apos;t ask again
            </label>

            <div className="flex items-center justify-end gap-2 pt-1">
              <button
                onClick={() => setPendingDeleteIds(null)}
                className="btn-secondary"
              >
                Cancel
              </button>
              <button
                onClick={confirmDelete}
                className="inline-flex items-center justify-center gap-1.5 px-3 py-1.5 rounded-md bg-red-600 text-white font-medium text-xs hover:bg-red-700 transition-colors"
              >
                Delete
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
