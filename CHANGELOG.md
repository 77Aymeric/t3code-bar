# Changelog

This log records user-visible changes. GitHub releases contain package downloads and release-specific installation notes.

## Unreleased

## 2.0.0-alpha.4 (community fork) — 2026-12-02

### Added

- Estimate time to a quota limit from recent consumption and send a desktop notification when a new reading confirms a reset. Each quota also says when the pace is still being measured, when usage has not moved, or when the window resets before the limit.

- Show provider quota percentages beside the thread inbox and offer Minimal, Quotas, and Complete macOS menu-bar modes with per-window selection.
- Decode HTTP `quotaAccounts` from T3 Code's `usageLimitSources`, show account labels and exact reset times, and prioritize urgent tasks first.
- Use a minimalist text `T3` menu-bar mark, macOS Liquid Glass (`NSGlassEffectView` / `NSVisualEffectView` fallback) panel translucency, and optional T3 Code lifecycle linking (`Launch when T3 Code starts` and `Quit when T3 Code closes`) without launching at macOS boot.

### Changed

- Start onboarding with one pairing-link entry for local or remote environments and show Settings after pairing. Settings shows a compact local status with a separate Manage connection page.
- Exclude Local from remote pairing controls so an unpaired local server cannot submit through the remote-only pairing command.
- Identify the link's environment before pairing, select it after connecting, and support remote-only installations without local T3 Code state.
- Make importing T3 Code's encrypted environment catalog opt-in; preserve Bar's own pairing credentials and independent manual and T3 Connect connections.
- Distinguish a running local server from an authorized Bar connection instead of showing unpaired installations as connected.

### Fixed

- Threads from remote environments no longer resolve project icons from this computer's files. Remote project paths name files on the remote machine, so their threads show the default icon.
- Forget access and Remove connection work for a Tailscale HTTP route after its peer leaves the tailnet or Tailscale stops, instead of failing and leaving the saved grant in the credential store.

### Maintenance

- Add contribution, security, support, community, and issue-reporting guidance.
- Add an upstream compatibility evidence record and a release-note checklist.

## 2.0.0-alpha.3 - 2026-11-11

### Added

- Environment selection and per-environment thread identity.
- Direct pairing and T3 Connect environment directory discovery.

### Fixed

- Exclude settled, snoozed, and delegated threads from the sidebar list.
- Improve Relay credential diagnostics and SSH test fixtures.

### Compatibility and validation

The published release notes record passing CI on macOS 15 and Ubuntu 24.04 for commit `21310daf0d310ed54bf41685ff149d403357f348`. They do not record an exact tested T3 Code version or commit. That upstream compatibility remains unverified in this log.

### Migration and limitations

This is a Tauri v2 alpha. Swift v1 settings and credentials are not migrated. Updates use manual installation. macOS packages target Apple Silicon and are ad hoc signed, without Apple notarization. Linux packages target x86_64 and require a StatusNotifier tray host.

Source: [v2.0.0-alpha.3 release notes](https://github.com/eliophan/t3code-bar/releases/tag/v2.0.0-alpha.3). Earlier releases remain available in [GitHub releases](https://github.com/eliophan/t3code-bar/releases).
