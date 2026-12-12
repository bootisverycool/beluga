export interface Fingerprint {
  os: string;
  userAgent: string;
  platform: string;
  screenWidth: number;
  screenHeight: number;
  hardwareConcurrency: number;
  deviceMemory: number;
  webglVendor: string;
  webglRenderer: string;
  canvasNoiseSeed: number;
  audioNoiseSeed: number;
  webrtcMode: "altered" | "disabled" | "real" | string;
  timezone: string;
  locale: string;
  doNotTrack: boolean;
}

export interface Profile {
  id: string;
  name: string;
  status: string;
  notes: string;
  proxyId: string | null;
  fingerprint: Fingerprint;
  startupUrls: string[];
  cookiesJson: string;
  tags: string[];
  extensionIds: string[];
  createdAt: string;
  updatedAt: string;
  lastLaunchedAt: string | null;
}

export interface ProfileInput {
  name: string;
  status?: string;
  notes?: string;
  proxyId?: string | null;
  fingerprint?: Fingerprint;
  startupUrls?: string[];
  cookiesJson?: string;
  tags?: string[];
  extensionIds?: string[];
}

export interface ProxyItem {
  id: string;
  name: string;
  proxyType: "http" | "https" | "socks4" | "socks5" | string;
  host: string;
  port: number;
  username: string | null;
  password: string | null;
  lastIp: string | null;
  lastCountry: string | null;
  lastLatencyMs: number | null;
  status: "unchecked" | "active" | "dead" | string;
  createdAt: string;
}

export interface ProxyInput {
  name?: string;
  proxyType: string;
  host: string;
  port: number;
  username?: string | null;
  password?: string | null;
}

export interface ProxyCheckResult {
  proxyId: string;
  ok: boolean;
  ip: string | null;
  country: string | null;
  latencyMs: number | null;
  error: string | null;
}

export interface Tag {
  id: string;
  name: string;
  createdAt: string;
}

export interface ExtensionItem {
  id: string;
  name: string;
  path: string;
  enabledGlobally: boolean;
  createdAt: string;
}

export interface AppSettings {
  browserPath: string;
  dataDir: string;
  defaultStartupUrl: string;
}

export interface DetectedBrowser {
  name: string;
  path: string;
}

export interface ProfileStatus {
  name: string;
  color: string;
}

export type NavTab = "profiles" | "proxies" | "extensions" | "tags" | "settings";
