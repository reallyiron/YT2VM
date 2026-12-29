# YT2VM - Rust edition

The Python app (`yt2vm.py`) is being moved to Rust in stages. Keep running the Python version on stream until the Rust one has everything you use. Both read the same `settings.json`, `snapshot.txt` and `keycodes.json`, so you can switch back and forth.

## Run it

Put `yt2vm.exe` in the same folder as your `settings.json` and start it. The overlays are on the same ports as before (`http://127.0.0.1:5000/pulse` and so on).

- `yt2vm.exe --headless` runs without the window and reads commands from the terminal.
- `--multistream`, `--multistream2` ... work like they do in Python.
- `--debug` logs extra detail to `output_log.txt`.

## What's in stage 1

| Part | State |
|---|---|
| Settings (same file, backup + damaged-file recovery, type repair) | done |
| YouTube live chat (own client, replaces pytchat) | done |
| Command parser, chains with `\|`, aliases, custom macros | done, matches Python on 3081 test chains |
| Security gate (cooldown, rate limit, auto timeout, protect mode, Commands Power) | done |
| Fair command queue | done |
| Votes (revert / restart / forcefixvm) | done |
| Mod commands (ban, timeout, lock/unlock, purge, slowmode, whois, flash, protect...) | done |
| VirtualBox: start, revert, restart, shutdown, snapshots, lock recovery, crash dialogs | done |
| VirtualBox input: COM keyboard + mouse on Windows, VBoxManage keyboard fallback | done |
| VM status banner | done |
| Overlay server (Pulse, /vmstatus, OG chat, debug chat, stats, clock, every JSON route) | done, same pages byte for byte |
| Studio UI (all 36 pages, 8 themes, Ctrl K palette; 20 pages fully working) | done |
| Encoding filter | next |
| Discord bridge | next |
| OBS websocket | next |
| VMware backend + per-VM program | next |
| !changevm / OS voting | next |
| Music | next |
| AI player | next |
| Plugins (Rhai) | next |
| Pico, automations, replay, auto-updater, send file | next |
| Watchdogs | next |

Commands that belong to a part that isn't ported yet answer with a short "isn't in the Rust build yet" note instead of doing nothing.

## Build

Linux: `cargo build --release`

Windows exe from Linux: `./build-windows.sh` (mingw-w64; uses `-Z build-std` when the prebuilt Windows std isn't installed).

## Tests

- `python3 tools/difftest.py` runs the same inputs through the Python functions and the Rust port and compares the results (7754 cases: chain splitting, keyboard scancodes for every layout, danger filter, YouTube chat protocol, chat item parsing, avatars, waits, coordinates...).
- `python3 tools/e2e_test.py` starts the real binary against a mock YouTube server and a fake VBoxManage and plays a whole stream: viewers typing, chains, votes, lockdown, protect mode, slowmode, spam, failed reverts, snapshots, overlays, logs.
- `python3 tools/ui_shots.py` takes screenshots of every page under xvfb.
