<p align="center">
  <img src="desktop/src-tauri/icons/128x128@2x.png" width="96" height="96" alt="T3 Code Bar icon">
</p>

<h1 align="center">T3 Code Bar</h1>

<p align="center">
  <strong>Enhanced macOS &amp; Linux menu bar companion for <a href="https://github.com/pingdotgg/t3code">T3 Code</a></strong><br>
  Concentric 5h + Weekly quota rings · Live menu bar percentages · Auto-launch with T3 Code · Apple-notarized DMG
</p>

<p align="center">
  <a href="https://github.com/77Aymeric/t3code-bar/releases/latest"><img src="https://img.shields.io/badge/Download-macOS%20DMG%20(Notarized)-0a84ff?style=for-the-badge&logo=apple&logoColor=white" alt="Download macOS DMG"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS-14%2B%20(Apple%20Silicon)-blue" alt="macOS 14+">
  <img src="https://img.shields.io/badge/Apple-Notarized%20Developer%20ID-30d158" alt="Apple Notarized">
  <img src="https://img.shields.io/badge/Linux-x86__64-blue" alt="Linux x86_64">
  <img src="https://img.shields.io/badge/License-MIT-green" alt="MIT License">
</p>

> **Unofficial community fork** based on [eliophan/t3code-bar](https://github.com/eliophan/t3code-bar) (MIT License). Independent companion app, not affiliated with T3 Tools / Ping Labs.

---

<p align="center">
  <img src="docs/screenshots/dashboard-rings.png" width="460" alt="T3 Code Bar dashboard with concentric 5h and Weekly quota rings and live menu bar percentages">
  <img src="docs/screenshots/settings-menubar.png" width="350" alt="T3 Code Bar settings showing menu bar quota modes and Launch with T3 Code">
</p>

---

## What's new in this fork

This fork builds on top of `eliophan/t3code-bar` with a redesigned quota dashboard, live macOS menu bar indicators, and smoother onboarding:

| Area | Upstream `t3code-bar` | This Enhanced Fork |
|---|---|---|
| **Quota dashboard** | Flat list of progress bars | **Concentric 5h (outer) + Weekly 7d (inner) rings** with provider icons (including dual logos) and exact reset timers |
| **Weekly-exhausted state** | 5h bar stays colored even when Weekly is `0%` | **Smart dimming**: automatically grays out the 5h session ring, percentage & reset timer whenever Weekly hits `0%` (unavailable until weekly reset) |
| **Codex 5h vs Weekly** | Clamped to `0%` when Weekly is exhausted | **Independent 5h %** matching ChatGPT's reported 5-hour window, dimmed cleanly when Weekly is `0%` |
| **macOS menu bar** | Task badge only | **3 display modes** (*Minimal*, *Quotas*, *Complete*) with live remaining percentages right in the menu bar and per-provider checkboxes |
| **Startup behavior** | Manual launch | **Launch with T3 Code (macOS)**: lightweight LaunchAgent watches T3 Code's runtime (`--if-t3-running`) — starts with T3 Code, never clutters macOS boot |
| **Pairing UX** | Full pairing URL required | **Paste raw pairing code (`Copy code`) OR full link** — automatically resolves your local T3 Code server, exchanges both 12-char & long bootstrap tokens, and surfaces auth errors cleanly |
| **Light mode & UI** | Dark-first styling | **Adaptive dark/light translucent macOS vibrancy** with high-contrast onboarding inputs and labels |
| **Distribution & identity** | Unnotarized build (`T3 Code Bar Tauri`) | Renamed to **T3 Code Bar**, new native macOS menu bar app icon, **Developer ID signed & Apple-notarized `.dmg`** (zero Gatekeeper warnings) |
| **macOS credential storage** | OS Keychain (prompts on updates) | Private local file store (`0700`) under `~/Library/Application Support/` — persistent pairing without repeated Keychain popups |

## Core features (inherited from `eliophan/t3code-bar`)

- Track running and attention-needed T3 Code threads and jump straight to them in one click.
- Hover over any thread to preview the latest assistant reply.
- View estimated cost, token usage, and provider limits across local and remote T3 Code environments.
- Check when a quota is likely to run out at your recent pace, alongside its scheduled reset. Bar uses up to an hour of local observations gathered while it runs. It needs at least five minutes of fresh readings and measurable consumption. The dashboard shows the earliest projected limit before a reset.
- Desktop notifications when threads finish or need approval/input, and when a fresh reading confirms a quota reset. The existing Notifications switch controls these alerts.
- Works with **any standard T3 Code installation** — no custom T3 Code build required.

---

## Install

### macOS (Apple Silicon · macOS 14+)

1. Download **`T3.Code.Bar_2.0.0-alpha.3_aarch64.dmg`** from [**GitHub Releases**](https://github.com/77Aymeric/t3code-bar/releases/latest) *(signed & Apple-notarized — opens directly with no Gatekeeper warnings)*.
2. Open the `.dmg` and drag **T3 Code Bar** into **`/Applications`**.
3. Launch **T3 Code Bar** once.

### Connect to T3 Code (takes 15 seconds)

1. Open **T3 Code** and go to **Settings → Sharing & access**.
2. Under **Authorized clients**, click **Create link**.
3. Under **Permissions**, click the **Read only** preset *(no write access is needed)*, then click **Create pairing link**.
4. Click **Copy code** *(or **Copy link** for a remote machine)*, open **T3 Code Bar** in your menu bar, and paste it.
5. Open **Settings** (gear icon) inside the popover to choose your menu bar mode (**Minimal**, **Quotas**, or **Complete**) and toggle **Launch with T3 Code**.

---

## Build from source (macOS & Linux)

Requires **Node.js 20+** and **Rust** (`rustup`).

```sh
git clone https://github.com/77Aymeric/t3code-bar.git
cd t3code-bar/desktop
npm install
npm run tauri build
```

Built bundles (`.app`, `.dmg`, `.AppImage`, `.deb`) are written to `desktop/src-tauri/target/release/bundle/`.

To run the full test suite:

```sh
cd desktop
npm run typecheck && npm test
cargo test --manifest-path crates/bar-core/Cargo.toml
cargo test --manifest-path crates/bar-limits/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

---

## Privacy & security

- **Read-only by design**: only requires T3 Code's `Read only` pairing preset (`orchestration:read`).
- **Zero telemetry** and **zero direct calls to AI provider APIs** — reads only what your local/remote T3 Code server already exposes.
- Pairing tokens stay local on your machine with private (`0700` / OS keyring) permissions.

## Credits & license

- Original project: [**eliophan/t3code-bar**](https://github.com/eliophan/t3code-bar) — MIT License (`Copyright (c) 2026 T3 Code Bar contributors`).
- Shared UI/protocol pieces from [**pingdotgg/t3code**](https://github.com/pingdotgg/t3code) — MIT License (`Copyright (c) 2026 T3 Tools Inc.`).
- See [LICENSE](LICENSE), [desktop/src/T3-CODE-LICENSE](desktop/src/T3-CODE-LICENSE), and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
