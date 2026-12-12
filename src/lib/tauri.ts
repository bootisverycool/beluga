import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  DetectedBrowser,
  ExtensionItem,
  Fingerprint,
  Profile,
  ProfileInput,
  ProfileStatus,
  ProxyCheckResult,
  ProxyInput,
  ProxyItem,
  Tag,
} from "../types";

export const api = {
  // Profiles
  listProfiles: () => invoke<Profile[]>("list_profiles"),
  createProfile: (input: ProfileInput) => invoke<Profile>("create_profile", { input }),
  updateProfile: (id: string, input: ProfileInput) =>
    invoke<Profile>("update_profile", { id, input }),
  cloneProfile: (id: string) => invoke<Profile>("clone_profile", { id }),
  deleteProfiles: (ids: string[]) => invoke<void>("delete_profiles", { ids }),
  bulkAddTag: (profileIds: string[], tag: string) =>
    invoke<void>("bulk_add_tag", { profileIds, tag }),
  generateFingerprint: (os: string) => invoke<Fingerprint>("generate_fingerprint", { os }),

  // Browser lifecycle
  launchProfile: (id: string) => invoke<void>("launch_profile", { id }),
  stopProfile: (id: string) => invoke<void>("stop_profile", { id }),
  getRunningProfiles: () => invoke<string[]>("get_running_profiles"),

  // Proxies
  listProxies: () => invoke<ProxyItem[]>("list_proxies"),
  createProxy: (input: ProxyInput) => invoke<ProxyItem>("create_proxy", { input }),
  bulkImportProxies: (text: string) => invoke<ProxyItem[]>("bulk_import_proxies", { text }),
  testProxy: (id: string) => invoke<ProxyCheckResult>("test_proxy", { id }),
  deleteProxies: (ids: string[]) => invoke<void>("delete_proxies", { ids }),

  // Tags
  listTags: () => invoke<Tag[]>("list_tags"),
  createTag: (name: string) => invoke<Tag>("create_tag", { name }),
  deleteTag: (name: string) => invoke<void>("delete_tag", { name }),

  // Extensions
  listExtensions: () => invoke<ExtensionItem[]>("list_extensions"),
  addExtension: (name: string, path: string, enabledGlobally: boolean) =>
    invoke<ExtensionItem>("add_extension", { name, path, enabledGlobally }),
  toggleExtensionGlobal: (id: string, enabledGlobally: boolean) =>
    invoke<void>("toggle_extension_global", { id, enabledGlobally }),
  deleteExtension: (id: string) => invoke<void>("delete_extension", { id }),

  // Settings
  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) => invoke<AppSettings>("save_settings", { settings }),
  getDetectedBrowsers: () => invoke<DetectedBrowser[]>("get_detected_browsers"),

  // Statuses
  listStatuses: () => invoke<ProfileStatus[]>("list_statuses"),
  saveStatus: (name: string, color: string) =>
    invoke<ProfileStatus>("save_status", { name, color }),
  deleteStatus: (name: string) => invoke<void>("delete_status", { name }),
};
