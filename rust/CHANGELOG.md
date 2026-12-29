# Rust edition changelog

## 0.2.0 - 2026-12-30

### Changed
- The UI is rebuilt to match the Python Studio desk: icon rail with the logo, grouped sidebar with search and the executor card, page header with status pills, metric cards with sparklines, tinted buttons, live chat pane with avatars, badges and command chips, toasts and a status bar.
- All 36 pages are in the sidebar. 20 of them work fully in Rust (Dashboard, VM Config, Commands, Settings, Keys, Mouse, Macros, Quick Type, Win Apps, Snapshots, System, Overlays with the Pulse builder, Chat Tools, Moderation, Event Log, Backup, Appearance, Extra Things, Help, Diagnostics). The rest show what they are and which stage brings them.
- Ctrl K command palette, Ctrl Tab / Ctrl Shift Tab page cycling, Ctrl L console, Ctrl J chat pane.
- All 8 themes and 9 accent colours from the Python version, read from the same `ui_theme` / `accent_color` / `ui_text_size` settings. Segoe UI on Windows, bundled Inter elsewhere.

### Fixed
- Opening the window could hang before the first frame (two locks taken in opposite order).
- Button text ignored its colour, so tinted buttons were unreadable on the light themes.

## 0.1.0 - 2026-12-29

### Added
- Stage 1 of the Rust port: settings, YouTube chat client, command parser with chains and macros, security gate, fair queue, votes, mod commands, VirtualBox control and input, VM status banner, the full overlay server and a new dark UI.
- Single `yt2vm.exe`, no Python or pip packages needed.

### Fixed (compared to the Python version)
- `@channel` stream links resolved to a lowercased video ID (YouTube IDs are case-sensitive), so chat could fail to connect. The Rust client keeps the original case.
