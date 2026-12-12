import React, { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import type { Profile, ProfileStatus, Tag } from "../types";

interface TagsViewProps {
  tags: Tag[];
  statuses: ProfileStatus[];
  profiles: Profile[];
  onCreateTag: (name: string) => Promise<void>;
  onDeleteTag: (name: string) => Promise<void>;
  onSaveStatus: (name: string, color: string) => Promise<void>;
  onDeleteStatus: (name: string) => Promise<void>;
}

const DEFAULT_STATUS_NAMES = ["Ready", "Active", "Warmup", "Banned"];

export const TagsView: React.FC<TagsViewProps> = ({
  tags,
  statuses,
  profiles,
  onCreateTag,
  onDeleteTag,
  onSaveStatus,
  onDeleteStatus,
}) => {
  const [tagName, setTagName] = useState("");
  const [statusName, setStatusName] = useState("");
  const [statusColor, setStatusColor] = useState("#a855f7");

  const handleCreateTag = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!tagName.trim()) return;
    await onCreateTag(tagName.trim());
    setTagName("");
  };

  const handleCreateStatus = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!statusName.trim()) return;
    await onSaveStatus(statusName.trim(), statusColor);
    setStatusName("");
  };

  return (
    <div className="flex flex-col h-full">
      <div className="h-14 px-5 border-b border-[#27272a] flex items-center justify-between bg-[#09090b] shrink-0">
        <div>
          <h1 className="text-sm font-semibold text-white">Tags &amp; Statuses</h1>
          <p className="text-[11px] text-[#71717a]">
            Create and manage profile tags and custom colored statuses
          </p>
        </div>
      </div>

      <div className="flex-1 overflow-auto p-5 space-y-8">
        {/* Statuses Section */}
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-xs font-semibold uppercase tracking-wider text-[#a1a1aa]">
              Statuses
            </h2>
          </div>

          <form
            onSubmit={handleCreateStatus}
            className="p-3 rounded-md bg-[#111113] border border-[#27272a] flex items-center gap-2"
          >
            <input
              type="color"
              value={statusColor}
              onChange={(e) => setStatusColor(e.target.value)}
              className="w-8 h-8 rounded bg-transparent border border-[#27272a] cursor-pointer shrink-0"
              title="Pick status color"
            />
            <input
              value={statusName}
              onChange={(e) => setStatusName(e.target.value)}
              placeholder="New status name (e.g. Farming, VIP, Needs Review)..."
              className="input-dark max-w-sm"
              required
            />
            <button type="submit" className="btn-primary h-[34px]">
              <Plus className="w-3.5 h-3.5" /> Add Status
            </button>
          </form>

          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2.5">
            {statuses.map((s) => {
              const count = profiles.filter((p) => p.status === s.name).length;
              const isDefault = DEFAULT_STATUS_NAMES.includes(s.name);
              return (
                <div
                  key={s.name}
                  className="p-3 rounded-md bg-[#111113] border border-[#27272a] flex items-center justify-between"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <span
                      className="inline-flex items-center px-2 py-0.5 rounded text-[11px] font-medium border shrink-0"
                      style={{
                        backgroundColor: `${s.color}20`,
                        borderColor: `${s.color}55`,
                        color: s.color,
                      }}
                    >
                      {s.name}
                    </span>
                    <span className="text-[11px] text-[#71717a] font-mono truncate">
                      {count} {count === 1 ? "profile" : "profiles"}
                    </span>
                  </div>
                  {isDefault ? (
                    <span className="text-[10px] font-mono text-[#52525b] px-1.5">
                      DEFAULT
                    </span>
                  ) : (
                    <button
                      onClick={() => onDeleteStatus(s.name)}
                      className="btn-ghost hover:text-red-400"
                      title={`Delete status "${s.name}"`}
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  )}
                </div>
              );
            })}
          </div>
        </section>

        {/* Tags Section */}
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-xs font-semibold uppercase tracking-wider text-[#a1a1aa]">
              Tags
            </h2>
          </div>

          <form
            onSubmit={handleCreateTag}
            className="p-3 rounded-md bg-[#111113] border border-[#27272a] flex items-center gap-2"
          >
            <input
              value={tagName}
              onChange={(e) => setTagName(e.target.value)}
              placeholder="New tag name (e.g. warmup, us-east, client-a)..."
              className="input-dark max-w-sm"
              required
            />
            <button type="submit" className="btn-primary h-[34px]">
              <Plus className="w-3.5 h-3.5" /> Create Tag
            </button>
          </form>

          {tags.length === 0 ? (
            <div className="py-10 text-center text-[#71717a] text-sm border border-dashed border-[#27272a] rounded-lg">
              No tags yet. Create a tag above or add tags directly when editing
              a profile.
            </div>
          ) : (
            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2.5">
              {tags.map((t) => {
                const count = profiles.filter((p) =>
                  p.tags.includes(t.name)
                ).length;
                return (
                  <div
                    key={t.id}
                    className="p-3 rounded-md bg-[#111113] border border-[#27272a] flex items-center justify-between"
                  >
                    <div>
                      <div className="text-xs font-medium text-white">
                        #{t.name}
                      </div>
                      <div className="text-[11px] text-[#71717a] font-mono mt-0.5">
                        {count} {count === 1 ? "profile" : "profiles"}
                      </div>
                    </div>
                    <button
                      onClick={() => onDeleteTag(t.name)}
                      className="btn-ghost hover:text-red-400"
                      title={`Delete tag "#${t.name}"`}
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      </div>
    </div>
  );
};
