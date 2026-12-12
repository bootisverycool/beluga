# Beluga

Free, open-source anti-detect browser profile manager. Unlimited isolated Chromium profiles, per-profile proxies, fingerprint spoofing, extensions, tags, and statuses — all local-first, no account required.

## Features

- **Unlimited profiles** with isolated `--user-data-dir` storage
- **Per-profile proxies** (HTTP / HTTPS / SOCKS4 / SOCKS5) with authenticated proxy relay
- **Fingerprint spoofing** via CDP + MV3 stealth extension (UA, WebGL, Canvas, Audio, timezone, locale, WebRTC leak protection)
- **Cookie import** from Cookie-Editor / EditThisCookie / DevTools JSON
- **Extensions manager** for unpacked Chromium extensions (global or per-profile)
- **Tags & custom statuses** with color-coded badges and quick status switching
- Dark UI with rich blue accents (`Ctrl+` / `Ctrl-` / `Ctrl+0` for zoom)

## Requirements

- [Node.js](https://nodejs.org/) 20+
- [Rust](https://rustup.rs/) (stable) + Windows MSVC Build Tools
- A Chromium-based browser (Chrome, Brave, Edge, or Chromium)

## Getting Started

```bash
npm install
npm run tauri dev
```

Production build:

```bash
npm run tauri build
```

## Project Structure

```
beluga/
├── src/                 # React + TypeScript frontend
├── src-tauri/           # Rust / Tauri backend
│   ├── src/
│   │   ├── browser.rs   # Chromium launcher + preferences
│   │   ├── cdp.rs       # DevTools Protocol (cookies, stealth, extensions)
│   │   ├── db.rs        # SQLite persistence
│   │   ├── proxy_relay.rs
│   │   └── stealth.rs   # Fingerprint injection
│   └── ...
├── beluga.svg
└── package.json
```

## Notes

- Profile data and the SQLite database live under your OS app data directory (`%APPDATA%/beluga` on Windows).
- Unpacked browser extensions you add locally stay on your machine and are not part of this repo.
- WebRTC leak protection is applied via Chromium flags, profile preferences, and JS guards (`Altered` / `Disabled` modes).

## License

MIT
