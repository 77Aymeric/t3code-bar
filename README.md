# T3 Code Bar (Enhanced Fork)

![macOS 14+](https://img.shields.io/badge/macOS-14%2B-blue)
![Linux x86_64](https://img.shields.io/badge/Linux-x86__64-blue)
![License: MIT](https://img.shields.io/badge/License-MIT-green)

An enhanced macOS & Linux menu bar companion for [T3 Code](https://github.com/pingdotgg/t3code) — live concentric **5h + Weekly quota rings**, menu bar quota percentages, thread inbox with hover previews, and auto-launch synced with T3 Code.

> **Unofficial community fork** based on [eliophan/t3code-bar](https://github.com/eliophan/t3code-bar) (MIT License). Independent companion app, not affiliated with T3 Tools / Ping Labs.

<p align="center">
  <img src="docs/screenshots/macos-preview.png" width="350" alt="Thread list and last reply preview on macOS">
  <img src="docs/screenshots/macos-usage.png" width="408" alt="Usage charts and provider breakdown on macOS">
</p>

## What's new in this fork

- **Concentric 5h + Weekly quota rings**: see both your **Session (5h)** outer ring and **Weekly (7d)** inner ring at a glance in the dashboard, with provider logos and exact reset timers.
- **Smart weekly-limit dimming**: when a provider's **Weekly** quota hits `0%`, its **5h session** ring, percentage, and bar automatically dim/gray out so you immediately know it is unavailable until the weekly reset.
- **Live quotas in the macOS menu bar**: switch between **Minimal** (task badge), **Quotas** (live percentages in the menu bar), or **Complete** (running tasks + quotas), and pick which providers appear.
- **Sync launch with T3 Code (macOS)**: automatically starts when you open T3 Code (via a lightweight LaunchAgent watching T3 Code's runtime) without cluttering your Mac at boot.
- **Translucent native macOS panel**: crisp dark/light adaptive vibrancy anchored directly beneath the menu bar icon.
- **Works with any standard T3 Code install**: reads only local T3 Code data and pairing credentials — no modified T3 Code build required, no direct provider API calls, no telemetry.

## Core features (from `eliophan/t3code-bar`)

- See which threads are running or need attention, and jump straight to them in T3 Code.
- Hover over a thread to preview the latest reply.
- Track estimated cost, token usage, and provider limits across local and remote environments.
- Desktop notifications and persistent local/remote pairing.

## Install

### macOS (Apple Silicon · macOS 14+)

1. Download the latest `.dmg` from [**GitHub Releases**](https://github.com/77Aymeric/t3code-bar/releases/latest) (signed & Apple-notarized — no Gatekeeper warnings).
2. Drag **T3 Code Bar** into `/Applications` and launch it.

### Build from source (macOS & Linux)

Requires **Node.js 20+** and **Rust** (`rustup`).

```sh
git clone https://github.com/77Aymeric/t3code-bar.git
cd t3code-bar/desktop
npm install
npm run tauri build
```

The built app bundle / installer will be in `desktop/src-tauri/target/release/bundle/`.

## Get started

1. Open **T3 Code** and go to **Settings → Sharing & access → Authorized clients → Create link**.
2. Click the **Read only** permission preset (no write access needed), then click **Create pairing link**.
3. Click **Copy code** (or **Copy link** for a remote machine), open **T3 Code Bar** in your menu bar, and paste it.
4. Open **Settings** inside the popover to pick your menu bar display mode (**Minimal**, **Quotas**, or **Complete**) and toggle **Launch with T3 Code**.

## Privacy & compatibility

- Reads local T3 Code data in read-only mode without modifying T3 Code.
- **Zero telemetry** and **zero direct calls to AI provider APIs**.
- Pairing credentials stay local on your machine with private (`0700` / OS keyring) permissions.

## Credits & License

- Original project: [eliophan/t3code-bar](https://github.com/eliophan/t3code-bar) — MIT License (`Copyright (c) 2026 T3 Code Bar contributors`).
- Shared UI/protocol pieces from [pingdotgg/t3code](https://github.com/pingdotgg/t3code) — MIT License (`Copyright (c) 2026 T3 Tools Inc.`).
- See [LICENSE](LICENSE), [desktop/src/T3-CODE-LICENSE](desktop/src/T3-CODE-LICENSE), and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
