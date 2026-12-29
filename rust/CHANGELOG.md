# Rust edition changelog

## 0.1.0 - 2026-12-29

### Added
- Stage 1 of the Rust port: settings, YouTube chat client, command parser with chains and macros, security gate, fair queue, votes, mod commands, VirtualBox control and input, VM status banner, the full overlay server and a new dark UI.
- Single `yt2vm.exe`, no Python or pip packages needed.

### Fixed (compared to the Python version)
- `@channel` stream links resolved to a lowercased video ID (YouTube IDs are case-sensitive), so chat could fail to connect. The Rust client keeps the original case.
