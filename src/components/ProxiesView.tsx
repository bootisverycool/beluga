import React, { useState } from "react";
import { Activity, Plus, Trash2, Upload } from "lucide-react";
import type { ProxyInput, ProxyItem } from "../types";

interface ProxiesViewProps {
  proxies: ProxyItem[];
  onCreate: (input: ProxyInput) => Promise<void>;
  onBulkImport: (text: string) => Promise<void>;
  onTest: (id: string) => Promise<void>;
  onDelete: (ids: string[]) => Promise<void>;
}

export const ProxiesView: React.FC<ProxiesViewProps> = ({
  proxies,
  onCreate,
  onBulkImport,
  onTest,
  onDelete,
}) => {
  const [showBulk, setShowBulk] = useState(false);
  const [bulkText, setBulkText] = useState("");
  const [testingId, setTestingId] = useState<string | null>(null);

  const [name, setName] = useState("");
  const [proxyType, setProxyType] = useState("http");
  const [host, setHost] = useState("");
  const [port, setPort] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");

  const handleAddSingle = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!host.trim() || !port.trim()) return;
    await onCreate({
      name: name.trim() || undefined,
      proxyType,
      host: host.trim(),
      port: Number(port),
      username: username.trim() || null,
      password: password.trim() || null,
    });
    setName("");
    setHost("");
    setPort("");
    setUsername("");
    setPassword("");
  };

  const handleBulk = async () => {
    if (!bulkText.trim()) return;
    await onBulkImport(bulkText);
    setBulkText("");
    setShowBulk(false);
  };

  const handleTest = async (id: string) => {
    setTestingId(id);
    try {
      await onTest(id);
    } finally {
      setTestingId(null);
    }
  };

  return (
    <div className="flex flex-col h-full">
      <div className="h-14 px-5 border-b border-[#27272a] flex items-center justify-between bg-[#09090b] shrink-0">
        <div>
          <h1 className="text-sm font-semibold text-white">Proxies</h1>
          <p className="text-[11px] text-[#71717a]">
            HTTP, HTTPS, SOCKS4 &amp; SOCKS5 with automatic local auth relay
          </p>
        </div>
        <button
          onClick={() => setShowBulk((v) => !v)}
          className="btn-secondary"
        >
          <Upload className="w-3.5 h-3.5" />
          Bulk Import
        </button>
      </div>

      {/* Add Single Proxy Bar */}
      <form
        onSubmit={handleAddSingle}
        className="px-5 py-3 bg-[#111113] border-b border-[#27272a] grid grid-cols-12 gap-2 items-center shrink-0"
      >
        <select
          value={proxyType}
          onChange={(e) => setProxyType(e.target.value)}
          className="input-dark col-span-2"
        >
          <option value="http">HTTP</option>
          <option value="https">HTTPS</option>
          <option value="socks4">SOCKS4</option>
          <option value="socks5">SOCKS5</option>
        </select>
        <input
          value={host}
          onChange={(e) => setHost(e.target.value)}
          placeholder="Host / IP *"
          className="input-dark col-span-3 font-mono"
          required
        />
        <input
          type="number"
          value={port}
          onChange={(e) => setPort(e.target.value)}
          placeholder="Port *"
          className="input-dark col-span-1 font-mono"
          required
        />
        <input
          value={username}
          onChange={(e) => setUsername(e.target.value)}
          placeholder="Username"
          className="input-dark col-span-2 font-mono"
        />
        <input
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          placeholder="Password"
          className="input-dark col-span-2 font-mono"
        />
        <button type="submit" className="btn-primary col-span-2 h-[34px]">
          <Plus className="w-3.5 h-3.5" /> Add Proxy
        </button>
      </form>

      {/* Bulk Import Box */}
      {showBulk && (
        <div className="px-5 py-3 bg-[#111113] border-b border-[#27272a] space-y-2 shrink-0">
          <div className="text-xs text-[#a1a1aa]">
            Paste one proxy per line (<code>http://user:pass@host:port</code>,{" "}
            <code>socks5://host:port</code>, or <code>host:port:user:pass</code>)
          </div>
          <textarea
            rows={4}
            value={bulkText}
            onChange={(e) => setBulkText(e.target.value)}
            placeholder="http://user:pass@1.2.3.4:8080&#10;5.6.7.8:3128:user:pass"
            className="input-dark font-mono text-xs"
          />
          <div className="flex justify-end gap-2">
            <button
              onClick={() => setShowBulk(false)}
              className="btn-secondary"
            >
              Cancel
            </button>
            <button onClick={handleBulk} className="btn-primary">
              Import Proxies
            </button>
          </div>
        </div>
      )}

      {/* Table */}
      <div className="flex-1 overflow-auto">
        <table className="w-full text-left border-collapse">
          <thead className="sticky top-0 bg-[#111113] border-b border-[#27272a] text-[11px] uppercase tracking-wider text-[#71717a]">
            <tr>
              <th className="py-2.5 pl-5 pr-3">Name / Endpoint</th>
              <th className="py-2.5 px-3">Type</th>
              <th className="py-2.5 px-3">Auth</th>
              <th className="py-2.5 px-3">Status</th>
              <th className="py-2.5 px-3">Exit IP / Country</th>
              <th className="py-2.5 px-3">Latency</th>
              <th className="py-2.5 pl-3 pr-5 text-right">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[#18181b] text-xs">
            {proxies.length === 0 ? (
              <tr>
                <td
                  colSpan={7}
                  className="py-16 text-center text-[#71717a] text-sm"
                >
                  No proxies configured yet.
                </td>
              </tr>
            ) : (
              proxies.map((p) => (
                <tr key={p.id} className="hover:bg-[#111113]">
                  <td className="py-3 pl-5 pr-3 font-mono text-white">
                    {p.host}:{p.port}
                  </td>
                  <td className="py-3 px-3 uppercase font-mono text-[11px] text-[#a1a1aa]">
                    {p.proxyType}
                  </td>
                  <td className="py-3 px-3 text-[#a1a1aa]">
                    {p.username ? (
                      <span className="font-mono text-zinc-300">
                        {p.username}:***
                      </span>
                    ) : (
                      <span className="text-[#52525b]">None</span>
                    )}
                  </td>
                  <td className="py-3 px-3">
                    <span
                      className={`inline-flex items-center px-2 py-0.5 rounded text-[10px] font-mono uppercase border ${
                        p.status === "active"
                          ? "bg-[#2563eb]/20 text-[#60a5fa] border-[#2563eb]/40 font-semibold"
                          : p.status === "dead"
                          ? "bg-[#18181b] text-[#71717a] border-[#27272a] line-through"
                          : "bg-[#18181b] text-[#a1a1aa] border-[#27272a]"
                      }`}
                    >
                      {p.status}
                    </span>
                  </td>
                  <td className="py-3 px-3 font-mono text-[11px] text-[#a1a1aa]">
                    {p.lastIp ? (
                      <span>
                        {p.lastIp}{" "}
                        {p.lastCountry ? `(${p.lastCountry})` : ""}
                      </span>
                    ) : (
                      <span className="text-[#52525b]">—</span>
                    )}
                  </td>
                  <td className="py-3 px-3 font-mono text-[11px] text-[#a1a1aa]">
                    {p.lastLatencyMs !== null ? `${p.lastLatencyMs} ms` : "—"}
                  </td>
                  <td className="py-3 pl-3 pr-5">
                    <div className="flex items-center justify-end gap-1.5">
                      <button
                        onClick={() => handleTest(p.id)}
                        disabled={testingId === p.id}
                        className="btn-secondary"
                      >
                        <Activity className="w-3 h-3" />
                        {testingId === p.id ? "Testing..." : "Test"}
                      </button>
                      <button
                        onClick={() => onDelete([p.id])}
                        className="btn-ghost"
                        title="Delete proxy"
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
};
