#![recursion_limit = "512"]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod com;
mod config;
mod difftest;
mod exec;
mod keys;
mod log;
mod obs;
mod overlay;
mod parser;
mod queue;
mod ui;
mod util;
mod vm;
mod winutil;
mod youtube;

use app::App;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

pub const PORT_STATUS: &[(bool, &str)] = &[
    (true, "Settings: same settings.json, backup + damaged-file recovery, type repair"),
    (true, "Keyboard layouts and scancodes (same keycodes.json), dead keys, AltGr"),
    (true, "YouTube live chat client (replaces pytchat), @channel/live lookup, backlog skip, reconnects"),
    (true, "Command parser: chains with |, aliases, custom macros, prefix, text commands"),
    (true, "Security gate: cooldown, rate limit + auto timeout, protect mode, spelled-out words, Commands Power"),
    (true, "Fair command queue (per-viewer turns, caps, stale drop)"),
    (true, "Votes: revert / restart / forcefixvm with timers"),
    (true, "Mod commands: ban, timeout, lock/unlock, purge, slowmode, whois, flash, protect and more"),
    (true, "VirtualBox: start with retries, revert, restart, shutdown, snapshots, lock recovery, crash dialogs"),
    (true, "VirtualBox input: COM keyboard + mouse on Windows, VBoxManage keyboard fallback"),
    (true, "VM status banner (Reverting! / Reverted Successfully! / Revert Failed :()"),
    (true, "Overlay server: Pulse, /vmstatus, OG chat, debug chat, stats, clock, all JSON routes"),
    (true, "Dark UI: dashboard, chat, console, VM, settings, overlays"),
    (false, "Encoding filter (base64 / hex / base85 payload blocking)"),
    (false, "Discord bridge (crossplay, screenshots, file drop)"),
    (false, "OBS websocket (scenes, anti scene bug, media)"),
    (false, "VMware backend (vmrun + VNC) and per-VM program picker"),
    (false, "!changevm / OS voting / multi-VM"),
    (false, "Music player and song votes"),
    (false, "AI player (Ollama, remote PC)"),
    (false, "Plugins (Rhai scripts) and marketplace"),
    (false, "Pico HID controller, automations, replay, auto-updater, send file to VM"),
    (false, "Watchdogs: VM health, freeze recovery, relaunch"),
];

pub fn restart_self() {
    log::plog("START", "restarting yt2vm");
    log::jlog_flush();
    if let Ok(exe) = std::env::current_exe() {
        let args: Vec<String> = std::env::args().skip(1).filter(|a| a.starts_with("--multistream") || a == "--headless").collect();
        let _ = std::process::Command::new(exe).args(args).spawn();
    }
    std::thread::sleep(Duration::from_millis(300));
    std::process::exit(0);
}

pub fn start_listener(app: &Arc<App>) {
    let gen = app.listener_gen.fetch_add(1, Ordering::Relaxed) + 1;
    let a = app.clone();
    std::thread::Builder::new().name("chat-listener".into()).spawn(move || a.chat_listener_loop(gen)).ok();
}

fn start_threads(app: &Arc<App>) {
    let a = app.clone();
    std::thread::Builder::new().name("executor".into()).spawn(move || a.executor_loop()).ok();
    start_listener(app);
    let a = app.clone();
    std::thread::Builder::new().name("stats".into()).spawn(move || a.stats_loop()).ok();
    let a = app.clone();
    std::thread::Builder::new()
        .name("ticker".into())
        .spawn(move || {
            let mut last_save = util::now();
            while a.running.load(Ordering::Relaxed) {
                a.vote_tick();
                let status = if a.vm_maintenance.load(Ordering::Relaxed) {
                    "vm maintenance".to_string()
                } else if a.chat_connected.load(Ordering::Relaxed) {
                    if a.chat_paused.load(Ordering::Relaxed) { "locked - mods only".into() } else { "listening to chat".into() }
                } else if a.active_url.lock().is_empty() {
                    "no stream url set".into()
                } else {
                    "connecting to yt chat...".into()
                };
                a.ov.lock().status = status;
                if util::now() - last_save > 30.0 {
                    last_save = util::now();
                    let s = serde_json::json!({"commands": a.total_cmds.load(Ordering::Relaxed), "failed": a.failed_cmds.load(Ordering::Relaxed), "uptime": util::now() - a.start_time});
                    let _ = std::fs::write(config::stats_path(), s.to_string());
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        })
        .ok();
}

fn console_thread(app: Arc<App>) {
    std::thread::Builder::new()
        .name("terminal".into())
        .spawn(move || {
            let stdin = std::io::stdin();
            let mut line = String::new();
            while app.running.load(Ordering::Relaxed) {
                line.clear();
                match stdin.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let t = line.trim();
                        if !t.is_empty() {
                            app.manual_cmd(t);
                        }
                    }
                }
            }
        })
        .ok();
}

impl App {
    pub fn manual_cmd(&self, text: &str) {
        let t = text.trim();
        if t.is_empty() {
            return;
        }
        self.log("[console]", t, "sysmsg");
        let pfx = self.prefix();
        let msg = if t.starts_with(&pfx) { t.to_string() } else { format!("{}{}", pfx, t) };
        self.parse_command(&msg, "[console]", true, true, "console");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--difftest") {
        log::PRINT.store(false, Ordering::Relaxed);
        difftest::run();
        return;
    }
    if args.iter().any(|a| a == "--debug") {
        log::VERBOSE.store(true, Ordering::Relaxed);
    }
    if args.iter().any(|a| a == "--no-print") {
        log::PRINT.store(false, Ordering::Relaxed);
    }
    log::plog("START", &format!("yt2vm {} (rust)  instance {}  pid {}", config::VERSION, *config::INSTANCE_ID, std::process::id()));
    log::plog("START", &format!("app folder {}", config::app_dir().display()));
    let app = App::new();
    {
        let a = Arc::downgrade(&app);
        app.vbox.set_logger(Arc::new(move |msg: &str, tag: &str| {
            if let Some(a) = a.upgrade() {
                a.log("[system]", msg, tag);
            }
        }));
    }
    if let Some(n) = app.cfg.lock().note.clone() {
        app.toast(&n, "warn");
    }
    overlay::start(app.clone());
    start_threads(&app);
    if app.cfg.lock().bool("auto_start", false) && !app.vbox.is_running() {
        app.trigger_command(queue::Action::new("startvm", "", "[console]"));
    }
    if args.iter().any(|a| a == "--headless") {
        console_thread(app.clone());
        while app.running.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(300));
        }
        app.shutdown();
        return;
    }
    ui::run(app.clone());
    app.shutdown();
}
