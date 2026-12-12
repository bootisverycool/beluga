import React from "react";
import {
  Globe,
  Layers,
  Puzzle,
  Settings,
  Tag as TagIcon,
} from "lucide-react";
import belugaLogo from "../../beluga.svg";
import type { NavTab } from "../types";

interface SidebarProps {
  activeTab: NavTab;
  onSelect: (tab: NavTab) => void;
  counts: {
    profiles: number;
    running: number;
    proxiedProfiles: number;
    proxies: number;
    activeProxies: number;
    extensions: number;
    tags: number;
  };
}

export const Sidebar: React.FC<SidebarProps> = ({
  activeTab,
  onSelect,
  counts,
}) => {
  const navItems: {
    id: NavTab;
    label: string;
    icon: React.ReactNode;
    badge?: string | number;
  }[] = [
    {
      id: "profiles",
      label: "Profiles",
      icon: <Layers className="w-4 h-4" />,
      badge: counts.profiles,
    },
    {
      id: "proxies",
      label: "Proxies",
      icon: <Globe className="w-4 h-4" />,
      badge: counts.proxies,
    },
    {
      id: "extensions",
      label: "Extensions",
      icon: <Puzzle className="w-4 h-4" />,
      badge: counts.extensions,
    },
    {
      id: "tags",
      label: "Tags & Statuses",
      icon: <TagIcon className="w-4 h-4" />,
      badge: counts.tags,
    },
    {
      id: "settings",
      label: "Settings",
      icon: <Settings className="w-4 h-4" />,
    },
  ];

  return (
    <aside className="w-56 shrink-0 bg-[#09090b] border-r border-[#27272a] flex flex-col justify-between select-none">
      <div>
        {/* Brand Header */}
        <div className="h-14 px-4 flex items-center gap-2.5 border-b border-[#27272a]">
          <img
            src={belugaLogo}
            alt="Beluga"
            className="w-8 h-8 object-contain shrink-0"
          />
          <div className="text-sm font-semibold tracking-tight text-white">
            BELUGA
          </div>
        </div>

        {/* Navigation */}
        <nav className="p-2 space-y-0.5">
          {navItems.map((item) => {
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => onSelect(item.id)}
                className={`w-full flex items-center justify-between px-3 py-2 rounded-md text-xs font-medium transition-colors ${
                  active
                    ? "bg-[#2563eb] text-white"
                    : "text-[#a1a1aa] hover:text-white hover:bg-[#18181b]"
                }`}
              >
                <span className="flex items-center gap-2.5">
                  {item.icon}
                  {item.label}
                </span>
                {item.badge !== undefined && (
                  <span
                    className={`text-[10px] font-mono px-1.5 py-0.5 rounded ${
                      active
                        ? "bg-white/20 text-white"
                        : "bg-[#18181b] text-[#a1a1aa]"
                    }`}
                  >
                    {item.badge}
                  </span>
                )}
              </button>
            );
          })}
        </nav>
      </div>

      {/* Footer Stats */}
      <div className="p-3 border-t border-[#27272a] text-[11px] text-[#71717a] space-y-1.5">
        <div className="flex items-center justify-between">
          <span>Active Sessions</span>
          <span className="font-mono text-white flex items-center gap-1.5">
            <span
              className={`w-1.5 h-1.5 rounded-full ${
                counts.running > 0 ? "bg-[#3b82f6] animate-pulse" : "bg-[#3f3f46]"
              }`}
            />
            {counts.running}
          </span>
        </div>
        <div className="flex items-center justify-between">
          <span>Proxied Profiles</span>
          <span className="font-mono text-zinc-300">
            {counts.proxiedProfiles}/{counts.profiles}
          </span>
        </div>
        <div className="flex items-center justify-between">
          <span>Healthy Proxies</span>
          <span className="font-mono text-zinc-300">
            {counts.activeProxies}/{counts.proxies}
          </span>
        </div>
      </div>
    </aside>
  );
};
