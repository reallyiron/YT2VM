use super::icons::draw_icon;
use super::theme::{self, alpha, mix, t, ACCENTS, THEMES};
use super::widgets::*;
use super::{open_url, Ui};
use crate::app::App;
use crate::queue::Action;
use crate::util::now;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;

pub struct Forms {
    pub keys_text: String,
    pub mouse_x: String,
    pub mouse_y: String,
    pub qt_text: String,
    pub snippet_new: String,
    pub mod_user: String,
    pub announce: String,
    pub flash: String,
    pub test_msg: String,
    pub help_filter: String,
    pub snap_name: String,
    pub snap_sel: String,
    pub ev_tab: String,
    pub ev_filter: String,
    pub ev_auto: bool,
    pub ev_cache: Vec<(String, Color32)>,
    pub ev_t: f64,
    pub ev_key: String,
    pub mac_trigger: String,
    pub mac_actions: String,
    pub mac_sel: Option<String>,
    pub s: Settings,
    pub vm_path: String,
    pub vm_name: String,
    pub diag: Vec<(String, Color32)>,
    pub diag_t: f64,
}

pub struct Settings {
    pub prefix: String,
    pub layout: String,
    pub app_name: String,
    pub auto_start: bool,
    pub enable_chat: bool,
    pub say_admin: bool,
    pub starting_scene: bool,
    pub strict_live: bool,
    pub ultra: bool,
    pub stats_int: String,
    pub typing: String,
    pub key_delay: String,
    pub mouse_delay: String,
    pub cooldown: String,
    pub per_user: String,
    pub max_age: String,
    pub music_max: String,
    pub rate_on: bool,
    pub rate_limit: String,
    pub protect: bool,
    pub allow_shell: bool,
    pub max_type: String,
    pub vote_revert: String,
    pub vote_restart: String,
    pub vote_time: String,
    pub lan: bool,
}

fn n(v: f64) -> String {
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

impl Settings {
    pub fn load(app: &App) -> Settings {
        let say_admin = app.st.lock().say_admin_only;
        let c = app.cfg.lock();
        Settings {
            prefix: c.str("command_prefix", "!"),
            layout: c.str("keyboard_layout", "US"),
            app_name: c.str("app_name", "YT2VM"),
            auto_start: c.bool("auto_start", false),
            enable_chat: c.bool("enable_chat", true),
            say_admin,
            starting_scene: c.bool("enable_starting_scene", true),
            strict_live: c.bool("strict_live_check", true),
            ultra: c.bool("ultra_speed", false),
            stats_int: n(c.f64("stats_interval", 15.0)),
            typing: n(c.f64("typing_speed", 0.015)),
            key_delay: n(c.f64("key_delay", 0.015)),
            mouse_delay: n(c.f64("mouse_delay", 0.005)),
            cooldown: n(c.f64("viewer_cooldown", 1.5)),
            per_user: n(c.f64("queue_per_user", 2.0)),
            max_age: n(c.f64("queue_max_age", 30.0)),
            music_max: n(c.f64("music_queue_max", 8.0)),
            rate_on: c.bool("rate_limit_enabled", true),
            rate_limit: n(c.f64("viewer_rate_limit", 7.0)),
            protect: c.bool("protect_vm", false),
            allow_shell: c.bool("allow_viewer_shell", false),
            max_type: n(c.f64("max_type_len", 200.0)),
            vote_revert: n(c.f64("vote_needed_revert", 2.0)),
            vote_restart: n(c.f64("vote_needed_restart", 2.0)),
            vote_time: n(c.f64("vote_time", 60.0)),
            lan: c.bool("flask_bind_lan", false),
        }
    }
}

impl Forms {
    pub fn load(app: &App) -> Forms {
        let (path, name) = {
            let c = app.cfg.lock();
            (c.str("vbox_path", "VBoxManage"), c.str("vm_name", ""))
        };
        let snap = app.st.lock().current_snapshot.clone();
        Forms {
            keys_text: String::new(),
            mouse_x: String::new(),
            mouse_y: String::new(),
            qt_text: String::new(),
            snippet_new: String::new(),
            mod_user: String::new(),
            announce: String::new(),
            flash: String::new(),
            test_msg: String::new(),
            help_filter: String::new(),
            snap_name: String::new(),
            snap_sel: snap,
            ev_tab: "mod".into(),
            ev_filter: String::new(),
            ev_auto: false,
            ev_cache: vec![],
            ev_t: 0.0,
            ev_key: String::new(),
            mac_trigger: String::new(),
            mac_actions: String::new(),
            mac_sel: None,
            s: Settings::load(app),
            vm_path: path,
            vm_name: name,
            diag: vec![],
            diag_t: 0.0,
        }
    }
}

const BUILTIN_HELP: &str = "!type (!t) <text>\n   Types raw text into the VM.\n\n!key (!k) <key>\n   Presses a single key (e.g. !k enter)\n\n!combo (!c) <key>+<key>\n   Key combo (e.g. !c win+r)\n\n!click (!lc) [count]\n   Left clicks mouse.\n\n!rclick (!rc) [count]\n   Right clicks mouse.\n\n!move (!m) <dir> <amt>\n   Moves cursor by amount.\n\n!abs <x> <y>\n   Moves cursor to exact coords.\n\n!scroll <amt>\n   Scrolls mouse wheel.\n\n!drag (!d) <dx> <dy>\n   Clicks and drags mouse.\n\n!wait (!w) <seconds>\n   Pauses the action chain.\n\n!cmd <command>\n   Runs command in admin CMD.\n\n!run <command>\n   Runs command in Win+R dialog.\n\n!startvm\n   Boots the selected VM.\n\n!restartvm\n   Force restarts the VM.\n\n!shutdown\n   Power offs the VM.\n\n!revert\n   Restores target snapshot.\n\n!roll\n   Rolls a random number 1-100.\n\n!coinflip\n   Flips heads or tails.\n";

const HELP_LINES: &[(&str, &str, &str)] = &[
    ("VIEWER", "!type <text>", "type text into the VM"),
    ("VIEWER", "!send <text>", "type text then press Enter"),
    ("VIEWER", "!key <key>", "press a single key (enter, esc, f5...)"),
    ("VIEWER", "!combo a+b", "key combo (win+r, ctrl+c...)"),
    ("VIEWER", "!click / !rclick / !mclick [n]", "mouse clicks"),
    ("VIEWER", "!move <dir> <amt>", "move cursor"),
    ("VIEWER", "!abs <x> <y>", "move cursor to coords"),
    ("VIEWER", "!scroll <amt>", "scroll wheel"),
    ("VIEWER", "!drag <dx> <dy>", "click-drag mouse"),
    ("VIEWER", "!cmd / !run <text>", "run in cmd / Win+R"),
    ("VIEWER", "!startvm", "boot the VM"),
    ("VIEWER", "!music <url> [true]", "queue a song"),
    ("VIEWER", "!roll / !coinflip", "random number / coin"),
    ("VIEWER", "!skipsong / !pausesong ...", "start a music vote"),
    ("VIEWER", "!revert / !restartvm", "start a vote (mods bypass)"),
    ("VIEWER", "!changevm <os>", "vote for the next OS (if enabled)"),
    ("MOD", "!ban / !unban <user>", "blacklist / un-blacklist"),
    ("MOD", "!timeout / !mute <user> <mins>", "timed ban"),
    ("MOD", "!warn <user> <msg>", "warn flash"),
    ("MOD", "!scene <name>", "switch OBS scene"),
    ("MOD", "!shout / !alert / !pin <msg>", "flash overlays"),
    ("MOD", "!announce / !nuke", "announce / clear chat"),
    ("MOD", "!flash <msg>", "flash overlays"),
    ("MOD", "!skip / !kill / !rebuild", "skip song / kill vbox / rebuild COM"),
    ("MOD", "!vmstatus / !stats", "status flashes"),
    ("MOD", "!lockdown / !unlock", "mods-only chat toggle"),
    ("MOD", "!snapshotnow / !revertnow / !restartnow", "instant VM actions"),
    ("MOD", "!clearvotes / !title <text>", "clear votes / set title"),
    ("MOD", "!unblock <user>", "clear a sender blocked by the encoding filter"),
    ("OWNER", "!replay", "replay chat with original timing"),
    ("OWNER", "!pausechat / !enablechat", "freeze / open chat"),
    ("OWNER", "!tob64 / !eb64", "turn the encoding filter off / on"),
];

const NOT_YET: &[(&str, &str)] = &[
    ("AI", "The AI player (Ollama, remote PC, learning) is part of a later Rust stage."),
    ("Updates", "The Rust edition doesn't update itself yet. New builds come through GitHub."),
    ("VMS", "The VMware backend (vmrun + VNC input) and the per-VM program picker arrive in a later stage."),
    ("ChangeVM", "!changevm and the VM whitelist arrive together with OS voting in a later stage."),
    ("Command Power", "Command Power rules already work - the Rust build reads them from settings.json. The editor page comes later."),
    ("OS Voting", "OS voting arrives together with !changevm in a later stage."),
    ("Real PC", "The Pico HID controller arrives in a later stage."),
    ("OBS", "OBS websocket control (scenes, the anti scene bug, media) is part of stage 2."),
    ("Discord", "The Discord bridge (crossplay, screenshots, file drop) is part of stage 2."),
    ("Media", "The music player and VM volume controls arrive in a later stage."),
    ("Music Queue", "The music queue arrives in a later stage."),
    ("Plugins", "Plugins come back as Rhai scripts in a later stage."),
    ("Plugin Market", "The plugin market comes back with Rhai plugins."),
    ("Plugin Docs", "The plugin docs come back with Rhai plugins."),
    ("Automation", "Timed commands arrive in a later stage."),
    ("Replay", "Chat replay arrives in a later stage."),
];

impl Ui {
    fn act(&self, cmd: &str, arg: &str) {
        self.app.trigger_command(Action::new(cmd, arg, "[console]"));
    }

    fn chain(&self, steps: &[(&str, &str)]) {
        let v: Vec<Action> = steps.iter().map(|(c, a)| Action::new(c, a, "[console]")).collect();
        self.app.trigger_command_chain(v, true);
    }

    pub(crate) fn page_ui(&mut self, ui: &mut egui::Ui, page: &str) {
        if let Some((_, why)) = NOT_YET.iter().find(|(p, _)| *p == page) {
            self.not_yet(ui, page, why);
            return;
        }
        match page {
            "Dashboard" => self.dashboard(ui),
            "VM Config" => self.vm_config(ui),
            "Commands" => self.commands(ui),
            "Settings" => self.settings(ui),
            "Keys" => self.keys(ui),
            "Mouse" => self.mouse(ui),
            "Macros" => self.macros(ui),
            "Quick Type" => self.quick_type(ui),
            "Win Apps" => self.win_apps(ui),
            "Snapshots" => self.snapshots(ui),
            "System" => self.system(ui),
            "Overlays" => self.overlays(ui),
            "Chat Tools" => self.chat_tools(ui),
            "Moderation" => self.moderation(ui),
            "Event Log" => self.event_log(ui),
            "Backup" => self.backup(ui),
            "Appearance" => self.appearance(ui),
            "Extra Things" => self.extra(ui),
            "Help" => self.help(ui),
            "Diagnostics" => self.diagnostics(ui),
            _ => self.not_yet(ui, page, "This page arrives in a later stage."),
        }
    }

    fn not_yet(&mut self, ui: &mut egui::Ui, page: &str, why: &str) {
        let t = t();
        card(ui, None, None, None, |ui| {
            ui.add_space(18.0);
            ui.vertical_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(16), mix(t.card, t.accent, 0.14));
                draw_icon(ui.painter(), super::icons::page_icon(page), r.shrink(18.0), t.accent, 1.7, t.card);
                ui.add_space(10.0);
                ui.label(egui::RichText::new(format!("{} isn't in the Rust build yet", page)).font(theme::display(13.5)).color(t.hi));
                ui.add_space(2.0);
                ui.label(egui::RichText::new(why).font(theme::ui(9.6)).color(t.muted));
                ui.add_space(2.0);
                ui.label(egui::RichText::new("Keep using the Python version for this until it lands here.").font(theme::ui(9.2)).color(t.faint));
                ui.add_space(14.0);
                if button(ui, "See what's ported", Tone::Neutral, Size::Md, Some("list")).clicked() {
                    self.go("Diagnostics");
                }
            });
            ui.add_space(18.0);
        });
    }

    fn dashboard(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let app = self.app.clone();
        let full = ui.max_rect();
        let gap = 14.0;
        let mw = ((full.width() - gap * 3.0) / 4.0).floor();
        let ov = app.ov.lock();
        let (viewers, likes) = (ov.viewers.clone(), ov.likes.clone());
        drop(ov);
        let q = app.queue.qsize();
        let waiting = app.queue.waiting_viewers();
        let total = app.total_cmds.load(Ordering::Relaxed);
        let failed = app.failed_cmds.load(Ordering::Relaxed);
        let succ = if total == 0 { 100.0 } else { 100.0 * (1.0 - failed as f32 / total as f32) };
        let s = (now() - app.start_time) as i64;
        let trend = |h: &std::collections::VecDeque<f32>| {
            let a = h.iter().rev().nth(30).copied().unwrap_or(0.0);
            let b = h.back().copied().unwrap_or(0.0);
            if b > a + 0.5 {
                "rising"
            } else if b + 0.5 < a {
                "falling"
            } else {
                "steady"
            }
        };
        let metrics: [(&str, String, String, &str, Color32, Vec<f32>); 4] = [
            ("Viewers", viewers, format!("{} likes", likes), trend(&self.hist_viewers), t.info, self.hist_viewers.iter().copied().collect()),
            ("Command queue", q.to_string(), if waiting == 0 { "Nobody waiting".into() } else { format!("{} viewer(s) waiting", waiting) }, "", t.accent, self.hist_queue.iter().copied().collect()),
            ("Commands / min", format!("{}", self.cpm() as i64), format!("{} run  /  {} failed", total, failed), "", t.ok, self.hist_cpm.iter().copied().collect()),
            ("Uptime", format!("{}h {:02}m", s / 3600, (s % 3600) / 60), format!("Success rate {:.0}%", succ), "", t.ok, vec![]),
        ];
        for (i, (title, val, subt, tr, col, hist)) in metrics.iter().enumerate() {
            let r = Rect::from_min_size(pos2(full.min.x + i as f32 * (mw + gap), full.min.y), vec2(mw, 132.0));
            let p = ui.painter();
            let hov = ui.rect_contains_pointer(r);
            p.rect_filled(r, CornerRadius::same(12), t.card);
            p.rect_stroke(r, CornerRadius::same(12), Stroke::new(1.0_f32, if hov { mix(t.line, t.accent, 0.6) } else { t.line }), StrokeKind::Inside);
            p.text(pos2(r.min.x + 18.0, r.min.y + 22.0), Align2::LEFT_CENTER, *title, theme::semi(9.0), t.muted);
            if !tr.is_empty() {
                p.text(pos2(r.max.x - 18.0, r.min.y + 22.0), Align2::RIGHT_CENTER, *tr, theme::ui(8.4), t.faint);
            }
            p.text(pos2(r.min.x + 17.0, r.min.y + 52.0), Align2::LEFT_CENTER, val, theme::display(21.0), t.hi);
            p.text(pos2(r.min.x + 18.0, r.min.y + 79.0), Align2::LEFT_CENTER, subt, theme::ui(8.4), t.faint);
            let sr = Rect::from_min_max(pos2(r.min.x + 2.0, r.max.y - 42.0), pos2(r.max.x - 2.0, r.max.y - 2.0));
            if *title == "Uptime" {
                let bar = Rect::from_min_size(pos2(r.min.x + 18.0, r.max.y - 22.0), vec2(r.width() - 36.0, 6.0));
                p.rect_filled(bar, CornerRadius::same(3), t.raised);
                p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * succ / 100.0, 6.0)), CornerRadius::same(3), if succ > 90.0 { t.ok } else if succ > 60.0 { t.warn } else { t.bad });
            } else {
                spark(p, sr, hist, *col);
            }
        }
        let sy = full.min.y + 132.0 + gap;
        let sr = Rect::from_min_size(pos2(full.min.x, sy), vec2(full.width(), 54.0));
        {
            let p = ui.painter();
            p.rect_filled(sr, CornerRadius::same(12), t.card);
            p.rect_stroke(sr, CornerRadius::same(12), Stroke::new(1.0_f32, t.line), StrokeKind::Inside);
            let chat = app.chat_connected.load(Ordering::Relaxed);
            let listening = app.listening.load(Ordering::Relaxed);
            let vm = app.vbox.is_running();
            let maint = app.vm_maintenance.load(Ordering::Relaxed);
            let port = crate::overlay::PORT.load(Ordering::Relaxed);
            let cells: [(&str, String, Color32); 6] = [
                ("Chat bot", if chat { if app.chat_paused.load(Ordering::Relaxed) { "Mods only".into() } else if listening { "Listening".into() } else { "Paused".into() } } else if app.active_url.lock().is_empty() { "Stopped".into() } else { "Connecting".into() }, if chat { t.ok } else { t.faint }),
                ("Virtual machine", if maint { "Busy".into() } else if vm { "Running".into() } else { "Stopped".into() }, if maint { t.warn } else if vm { t.ok } else { t.faint }),
                ("Discord", "Off".into(), t.faint),
                ("OBS", "Offline".into(), t.faint),
                ("Overlay server", if port > 0 { format!("Port {}", port) } else { "Starting".into() }, if port > 0 { t.ok } else { t.warn }),
                ("Real PC", "Not connected".into(), t.faint),
            ];
            let cw = sr.width() / 6.0;
            for (i, (k, v, c)) in cells.iter().enumerate() {
                let x = sr.min.x + i as f32 * cw;
                if i > 0 {
                    p.line_segment([pos2(x, sr.min.y + 12.0), pos2(x, sr.max.y - 12.0)], Stroke::new(1.0_f32, t.line));
                }
                p.circle_filled(pos2(x + 26.0, sr.center().y), 3.5, *c);
                p.text(pos2(x + 44.0, sr.min.y + 18.0), Align2::LEFT_CENTER, *k, theme::ui(8.2), t.muted);
                p.text(pos2(x + 44.0, sr.min.y + 35.0), Align2::LEFT_CENTER, v, theme::semi(9.6), t.hi);
            }
        }
        let top = sy + 54.0 + gap;
        let lw = 352.0;
        let left = Rect::from_min_max(pos2(full.min.x, top), pos2(full.min.x + lw, full.max.y));
        let right = Rect::from_min_max(pos2(full.min.x + lw + gap, top), full.max);
        let mut lu = ui.new_child(egui::UiBuilder::new().max_rect(left));
        egui::ScrollArea::vertical().id_salt("dashleft").auto_shrink([false, false]).show(&mut lu, |ui| {
            ui.set_width(lw - 10.0);
            self.dash_left(ui);
        });
        let mut ru = ui.new_child(egui::UiBuilder::new().max_rect(right));
        self.console_card(&mut ru, right);
    }

    fn dash_left(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let app = self.app.clone();
        card(ui, Some("Stream"), Some("YouTube link, @handle or video ID"), None, |ui| {
            let w = ui.available_width();
            input(ui, &mut self.stream_url, "youtube.com/watch?v=...  or  @yourchannel", false, w);
            ui.add_space(4.0);
            let live = app.chat_connected.load(Ordering::Relaxed);
            if button_sized(ui, if live { "Reconnect chat" } else { "Connect chat" }, Tone::Primary, Size::Md, Some("play"), Some(w)).clicked() {
                let url = self.stream_url.trim().to_string();
                {
                    let mut c = app.cfg.lock();
                    c.set("youtube_url", json!(url));
                    c.save();
                }
                *app.active_url.lock() = url;
                app.force_connect.store(true, Ordering::Relaxed);
                app.toast("Connecting to chat...", "info");
            }
            ui.add_space(2.0);
            let (st, c) = if live { ("Connected to YouTube chat", t.ok) } else if app.active_url.lock().is_empty() { ("Not connected", t.faint) } else { ("Connecting...", t.warn) };
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(10.0, 14.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 3.0, c);
                ui.label(egui::RichText::new(st).font(theme::ui(9.0)).color(t.faint));
            });
        });
        card(ui, Some("Machine"), None, None, |ui| {
            let w = ui.available_width();
            let maint = app.vm_maintenance.load(Ordering::Relaxed);
            let up = app.vbox.is_running();
            let vs = app.vm_status_view();
            let (label, col) = if maint {
                (vs["text"].as_str().unwrap_or("Busy").to_string(), t.warn)
            } else if up {
                ("Running".to_string(), t.ok)
            } else {
                ("Stopped".to_string(), t.bad)
            };
            ui.label(egui::RichText::new(label).font(theme::display(14.5)).color(col));
            ui.label(egui::RichText::new("Target VM  /  click to cycle").font(theme::ui(8.4)).color(t.faint));
            ui.add_space(2.0);
            if button_sized(ui, &app.vbox.name(), Tone::Neutral, Size::Md, Some("machine"), Some(w)).clicked() {
                if self.vms.is_empty() {
                    self.refresh_lists();
                }
                if !self.vms.is_empty() {
                    let cur = app.vbox.name();
                    let i = self.vms.iter().position(|v| *v == cur).map(|i| (i + 1) % self.vms.len()).unwrap_or(0);
                    let next = self.vms[i].clone();
                    app.vbox.set_name(&next);
                    {
                        let mut c = app.cfg.lock();
                        c.set("vm_name", json!(next));
                        c.save();
                    }
                    self.f.vm_name = next.clone();
                    self.snaps = app.vbox.snapshots();
                    app.toast(&format!("Target VM: {}", next), "info");
                }
            }
            ui.add_space(4.0);
            let bw = ((w - 8.0) / 2.0).floor();
            let items: [(&str, Tone, &str, &str); 8] = [
                ("Start VM", Tone::Go, "play", "startvm"),
                ("Shut down", Tone::Neutral, "power", "shutdown"),
                ("Restart", Tone::Neutral, "refresh", "restartvm"),
                ("Revert", Tone::Danger, "undo", "revert"),
                ("Pause", Tone::Neutral, "pause", "pause"),
                ("Resume", Tone::Neutral, "play", "resume"),
                ("Snapshot", Tone::Neutral, "camera", "makesnapshot"),
                ("Rebuild COM", Tone::Neutral, "wrench", "rebuild"),
            ];
            for row in items.chunks(2) {
                ui.horizontal(|ui| {
                    for (l, tone, ic, a) in row {
                        if button_sized(ui, l, *tone, Size::Sm, Some(ic), Some(bw)).clicked() {
                            match *a {
                                "pause" | "resume" => {
                                    let vb = app.vbox.clone();
                                    let verb = a.to_string();
                                    std::thread::spawn(move || {
                                        let n = vb.name();
                                        let _ = vb.run(&["controlvm", &n, &verb], 15);
                                    });
                                }
                                "rebuild" => {
                                    app.vbox.force_refresh();
                                    app.toast("COM session will be rebuilt on the next command", "info");
                                }
                                other => self.act(other, ""),
                            }
                        }
                    }
                });
            }
        });
        card(ui, Some("Chat control"), None, None, |ui| {
            let w = ui.available_width();
            let bw = ((w - 8.0) / 2.0).floor();
            let locked = app.chat_paused.load(Ordering::Relaxed);
            let low = app.cfg.lock().bool("low_power", false);
            let items = [(if locked { "Open chat" } else { "Toggle chat" }, "chat"), (if low { "Low power: on" } else { "Low power" }, "leaf"), ("Export messages", "download"), ("Minimize", "minimize")];
            for row in items.chunks(2) {
                ui.horizontal(|ui| {
                    for (l, ic) in row {
                        if button_sized(ui, l, Tone::Neutral, Size::Sm, Some(ic), Some(bw)).clicked() {
                            match *ic {
                                "chat" => {
                                    app.chat_paused.store(!locked, Ordering::Relaxed);
                                    app.log("[system]", &format!("chat {}.", if locked { "unpaused" } else { "paused" }), "sysmsg");
                                }
                                "leaf" => {
                                    app.cfg.lock().set("low_power", json!(!low));
                                    app.save_settings();
                                }
                                "download" => self.export_messages(),
                                _ => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                            }
                        }
                    }
                });
            }
        });
    }

    fn export_messages(&self) {
        let src = crate::config::allmsglogs_path();
        let dst = crate::config::file(&format!("all_messages_{}.txt", chrono::Local::now().format("%Y%m%d-%H%M%S")));
        let mut out = String::new();
        if let Ok(txt) = std::fs::read_to_string(&src) {
            for l in txt.lines() {
                if let Ok(v) = serde_json::from_str::<Value>(l) {
                    out.push_str(&format!("[{}] {}: {}\n", v["time"].as_str().unwrap_or(""), v["username"].as_str().unwrap_or(""), v["message"].as_str().unwrap_or("")));
                }
            }
        }
        if std::fs::write(&dst, out).is_ok() {
            self.app.toast(&format!("Saved {}", dst.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()), "ok");
        } else {
            self.app.toast("Couldn't write the export file", "bad");
        }
    }

    fn console_card(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let t = t();
        let p = ui.painter().clone();
        let hov = ui.rect_contains_pointer(rect);
        p.rect_filled(rect, CornerRadius::same(12), t.card);
        p.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0_f32, if hov { mix(t.line, t.accent, 0.62) } else { t.line }), StrokeKind::Inside);
        let head = Rect::from_min_size(rect.min + vec2(18.0, 10.0), vec2(rect.width() - 36.0, 40.0));
        let mut hu = ui.new_child(egui::UiBuilder::new().max_rect(head).layout(egui::Layout::left_to_right(egui::Align::Center)));
        hu.label(egui::RichText::new("Console").font(theme::display(12.5)).color(t.hi));
        hu.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if button(ui, "Clear", Tone::Ghost, Size::Sm, Some("trash")).clicked() {
                self.console_cleared = crate::log::CONSOLE.lock().len();
            }
            segmented(ui, &[("all", "All"), ("chat", "Chat"), ("system", "System"), ("errors", "Errors")], &mut self.console_filter);
        });
        p.line_segment([pos2(rect.min.x, rect.min.y + 60.0), pos2(rect.max.x, rect.min.y + 60.0)], Stroke::new(1.0_f32, t.line));
        let body = Rect::from_min_max(pos2(rect.min.x + 18.0, rect.min.y + 70.0), pos2(rect.max.x - 12.0, rect.max.y - 66.0));
        let mut bu = ui.new_child(egui::UiBuilder::new().max_rect(body));
        let lines: Vec<crate::log::ConsoleLine> = {
            let g = crate::log::CONSOLE.lock();
            let skip = self.console_cleared.min(g.len());
            g.iter().skip(skip).cloned().collect()
        };
        let flt = self.console_filter.clone();
        egui::ScrollArea::vertical().id_salt("console").stick_to_bottom(true).auto_shrink([false, false]).show(&mut bu, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let mut any = false;
            for l in lines.iter().rev().take(600).collect::<Vec<_>>().into_iter().rev() {
                let lvl = l.level.to_uppercase();
                let low = l.text.to_lowercase();
                let is_err = lvl == "ERROR" || low.contains("[error");
                let is_chat = lvl == "CHAT";
                let keep = match flt.as_str() {
                    "chat" => is_chat,
                    "system" => !is_chat && !is_err,
                    "errors" => is_err,
                    _ => true,
                };
                if !keep {
                    continue;
                }
                any = true;
                let c = if is_err { t.bad } else if low.contains("[warn") { t.warn } else if is_chat { t.text } else { t.muted };
                ui.add(egui::Label::new(egui::RichText::new(&l.text).font(if is_err { theme::mono_bold(8.8) } else { theme::mono(8.8) }).color(c)).wrap());
            }
            if !any {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| ui.label(egui::RichText::new("Nothing here yet").font(theme::ui(9.4)).color(t.faint)));
            }
        });
        p.line_segment([pos2(rect.min.x, rect.max.y - 58.0), pos2(rect.max.x, rect.max.y - 58.0)], Stroke::new(1.0_f32, t.line));
        let cr = Rect::from_min_max(pos2(rect.min.x + 14.0, rect.max.y - 50.0), pos2(rect.max.x - 14.0, rect.max.y - 10.0));
        let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(cr).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let w = cr.width() - 98.0;
        let resp = input(&mut cu, &mut self.cmd, "!type hello        Up / Down for history", true, w);
        if self.focus_cmd {
            resp.request_focus();
            self.focus_cmd = false;
        }
        let (enter, up, down) = cu.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
        if resp.has_focus() && !self.cmd_hist.is_empty() && (up || down) {
            let len = self.cmd_hist.len();
            let i = match (self.hist_idx, up) {
                (None, true) => len - 1,
                (Some(i), true) => i.saturating_sub(1),
                (Some(i), false) => (i + 1).min(len - 1),
                (None, false) => len - 1,
            };
            self.hist_idx = Some(i);
            self.cmd = self.cmd_hist[i].clone();
        }
        let run = button(&mut cu, "Run", Tone::Primary, Size::Md, Some("send")).clicked() || (resp.lost_focus() && enter);
        if run && !self.cmd.trim().is_empty() {
            let c = std::mem::take(&mut self.cmd);
            if self.cmd_hist.last() != Some(&c) {
                self.cmd_hist.push(c.clone());
            }
            self.hist_idx = None;
            self.app.manual_cmd(&c);
            resp.request_focus();
        }
    }

    fn vm_config(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let app = self.app.clone();
        card(ui, Some("Virtual machine"), Some("Which backend drives the guest, and which VM and snapshot chat controls."), None, |ui| {
            form_row(ui, "Backend", 166.0, |ui| {
                ui.label(egui::RichText::new("VIRTUALBOX").font(theme::mono_bold(13.0)).color(t.ok));
                ui.add_space(14.0);
                button(ui, "Use VirtualBox", Tone::Info, Size::Sm, None);
                if button(ui, "Switch to VMware", Tone::Violet, Size::Sm, None).clicked() {
                    app.toast("VMware arrives in a later Rust stage - keep using the Python version for it.", "warn");
                }
            });
            form_row(ui, "VBoxManage path", 166.0, |ui| {
                let w = ui.available_width();
                input(ui, &mut self.f.vm_path, "VBoxManage", true, w);
            });
            form_row(ui, "Target VM", 166.0, |ui| {
                let w = ui.available_width();
                let cw = (w * 0.62).floor();
                let sel = if self.f.vm_name.is_empty() { "(pick a VM)".to_string() } else { self.f.vm_name.clone() };
                let shown = if self.vms.is_empty() && !self.vm_err.is_empty() { format!("(no VMs - {})", crate::util::truncate_chars(&self.vm_err, 40)) } else { sel };
                egui::ComboBox::from_id_salt("vmpick").selected_text(egui::RichText::new(shown).font(theme::ui(9.8))).width(cw).height(320.0).show_ui(ui, |ui| {
                    for v in self.vms.clone() {
                        ui.selectable_value(&mut self.f.vm_name, v.clone(), v);
                    }
                });
                if button_sized(ui, "Refresh", Tone::Neutral, Size::Sm, Some("refresh"), Some((w - cw - 10.0).max(80.0))).clicked() {
                    app.vbox.set_cmd(self.f.vm_path.trim());
                    self.refresh_lists();
                }
            });
            form_row(ui, "Target snapshot", 166.0, |ui| {
                let w = ui.available_width();
                let cw = (w * 0.48).floor();
                let cur = app.st.lock().current_snapshot.clone();
                let mut pick = cur.clone();
                egui::ComboBox::from_id_salt("snappick").selected_text(egui::RichText::new(if cur.is_empty() { "(current state)".into() } else { cur.clone() }).font(theme::ui(9.8))).width(cw).show_ui(ui, |ui| {
                    for s in self.snaps.clone() {
                        ui.selectable_value(&mut pick, s.clone(), s);
                    }
                });
                if pick != cur {
                    app.save_snapshot_name(&pick);
                    app.toast(&format!("Revert target: {}", pick), "ok");
                }
                if button_sized(ui, "Refresh", Tone::Neutral, Size::Sm, Some("refresh"), Some((w - cw - 10.0).max(80.0))).clicked() {
                    self.snaps = app.vbox.snapshots();
                }
            });
            hint(ui, "Chat's !revert goes back to this snapshot.", 174.0);
            ui.add_space(8.0);
            if button(ui, "Save VM configuration", Tone::Primary, Size::Md, Some("check")).clicked() {
                {
                    let mut c = app.cfg.lock();
                    c.set("vm_name", json!(self.f.vm_name.trim()));
                    c.set("vbox_path", json!(self.f.vm_path.trim()));
                    c.save();
                }
                app.vbox.set_name(self.f.vm_name.trim());
                app.vbox.set_cmd(self.f.vm_path.trim());
                self.snaps = app.vbox.snapshots();
                app.toast("VM configuration saved", "ok");
            }
        });
        card(ui, Some("Input"), Some("How keystrokes and mouse moves reach the guest."), None, |ui| {
            let com = !app.vbox.cli_input();
            form_row(ui, "Mode", 166.0, |ui| {
                pill(ui, if com { "COM keyboard + mouse" } else { "VBoxManage keyboard" }, Some(if com { t.ok } else { t.warn }));
            });
            hint(ui, if cfg!(windows) { "On Windows the Rust build talks to VirtualBox's COM interface, the same way pywin32 did. If that can't open, it falls back to the VBoxManage keyboard." } else { "Outside Windows only the VBoxManage keyboard is available, so mouse commands are off." }, 174.0);
        });
    }

    fn commands(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let app = self.app.clone();
        let full = ui.max_rect();
        let lw = 380.0;
        let left = Rect::from_min_max(full.min, pos2(full.min.x + lw, full.max.y));
        let right = Rect::from_min_max(pos2(full.min.x + lw + 16.0, full.min.y), full.max);
        let mut lu = ui.new_child(egui::UiBuilder::new().max_rect(left));
        card(&mut lu, Some("Built-in commands"), Some("What viewers can type"), None, |ui| {
            let lines: Vec<(String, Color32)> = BUILTIN_HELP.lines().map(|l| (l.to_string(), if l.starts_with('!') { t.hi } else { t.muted })).collect();
            mono_block(ui, &lines, left.height() - 110.0, false, "builtin");
        });
        let mut ru = ui.new_child(egui::UiBuilder::new().max_rect(right));
        card(&mut ru, Some("Custom command builder"), Some("Chain built-in commands with '|' to make your own"), None, |ui| {
            form_row(ui, "Trigger", 110.0, |ui| {
                let w = ui.available_width();
                input(ui, &mut self.f.mac_trigger, "!hack", true, w);
            });
            form_row(ui, "Action chain", 110.0, |ui| {
                let w = ui.available_width();
                input(ui, &mut self.f.mac_actions, "!combo win+r | !wait 1 | !send notepad", true, w);
            });
            ui.horizontal(|ui| {
                if button(ui, "Save command", Tone::Go, Size::Md, Some("check")).clicked() {
                    let pfx = app.prefix();
                    let mut trig = self.f.mac_trigger.trim().to_lowercase();
                    if !trig.is_empty() && !trig.starts_with(&pfx) {
                        trig = format!("{}{}", pfx, trig);
                    }
                    let body = self.f.mac_actions.trim().to_string();
                    if trig.len() > pfx.len() && !body.is_empty() {
                        {
                            let mut c = app.cfg.lock();
                            let mut m = c.get("custom_commands").and_then(|v| v.as_object().cloned()).unwrap_or_default();
                            m.insert(trig.clone(), json!(body));
                            c.set("custom_commands", Value::Object(m));
                            c.save();
                        }
                        app.toast(&format!("Saved {}", trig), "ok");
                        self.f.mac_sel = Some(trig);
                    } else {
                        app.toast("Give the command a trigger and an action chain", "warn");
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if button(ui, "Delete selected", Tone::Danger, Size::Md, Some("trash")).clicked() {
                        if let Some(sel) = self.f.mac_sel.take() {
                            let mut c = app.cfg.lock();
                            let mut m = c.get("custom_commands").and_then(|v| v.as_object().cloned()).unwrap_or_default();
                            m.remove(&sel);
                            c.set("custom_commands", Value::Object(m));
                            c.save();
                        }
                    }
                });
            });
            ui.add_space(6.0);
            let cmds = app.cfg.lock().get("custom_commands").and_then(|v| v.as_object().cloned()).unwrap_or_default();
            let h = ui.available_height() - 6.0;
            egui::Frame::default().fill(t.input).corner_radius(CornerRadius::same(8)).stroke(Stroke::new(1.0_f32, t.line)).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                ui.set_min_height(h.max(120.0));
                ui.set_width(ui.available_width());
                if cmds.is_empty() {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| ui.label(egui::RichText::new("No custom commands yet").font(theme::ui(9.4)).color(t.faint)));
                }
                for (k, v) in &cmds {
                    let body = crate::parser::custom_body(v);
                    let sel = self.f.mac_sel.as_deref() == Some(k.as_str());
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                    if sel || resp.hovered() {
                        ui.painter().rect_filled(r, CornerRadius::same(6), if sel { mix(t.input, t.accent, 0.16) } else { alpha(t.hi, 0.04) });
                    }
                    ui.painter().text(pos2(r.min.x + 10.0, r.center().y), Align2::LEFT_CENTER, k, theme::mono_bold(9.4), if sel { t.accent } else { t.hi });
                    ui.painter().text(pos2(r.min.x + 150.0, r.center().y), Align2::LEFT_CENTER, crate::util::truncate_chars(&body, 70), theme::mono(9.0), t.muted);
                    if resp.clicked() {
                        self.f.mac_sel = Some(k.clone());
                        self.f.mac_trigger = k.clone();
                        self.f.mac_actions = body;
                    }
                }
            });
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        let app = self.app.clone();
        let layouts = {
            let mut v: Vec<String> = crate::keys::KEYS.layouts.keys().cloned().collect();
            v.sort();
            v
        };
        let s = &mut self.f.s;
        card(ui, Some("General"), Some("Chat prefix, keyboard layout and what starts automatically"), None, |ui| {
            form_row(ui, "Command prefix", 186.0, |ui| {
                input_h(ui, &mut s.prefix, "!", true, 90.0, true);
            });
            form_row(ui, "Keyboard layout", 186.0, |ui| {
                egui::ComboBox::from_id_salt("layout").selected_text(egui::RichText::new(&s.layout).font(theme::semi(9.8))).width(240.0).show_ui(ui, |ui| {
                    for l in &layouts {
                        ui.selectable_value(&mut s.layout, l.clone(), l);
                    }
                });
            });
            form_row(ui, "App name", 186.0, |ui| {
                egui::ComboBox::from_id_salt("appname").selected_text(egui::RichText::new(&s.app_name).font(theme::semi(9.8))).width(240.0).show_ui(ui, |ui| {
                    for l in ["YT2VM", "c2vm", "ycpv", "ytpvm"] {
                        ui.selectable_value(&mut s.app_name, l.to_string(), l);
                    }
                });
            });
            divider(ui);
            toggle(ui, &mut s.auto_start, "Auto-start VM on launch");
            toggle(ui, &mut s.enable_chat, "Enable chat listener");
            toggle(ui, &mut s.say_admin, "Require admin for !say");
            toggle(ui, &mut s.starting_scene, "Enable the 'Starting' OBS scene");
            toggle(ui, &mut s.strict_live, "Strict live check (only connect while the stream is live)");
        });
        card(ui, Some("Performance and timings"), Some("How fast input is sent to the VM"), None, |ui| {
            toggle(ui, &mut s.ultra, "Ultra speed mode (zero delay)");
            ui.add_space(4.0);
            for (l, v) in [("Stats update interval (s)", &mut s.stats_int), ("Typing speed (s)", &mut s.typing), ("Key press delay (s)", &mut s.key_delay), ("Mouse click delay (s)", &mut s.mouse_delay)] {
                form_row(ui, l, 186.0, |ui| {
                    input_h(ui, v, "", true, 110.0, true);
                });
            }
        });
        card(
            ui,
            Some("Chat load"),
            Some("With a busy chat each viewer gets a turn in order. A viewer's newest commands replace their oldest waiting ones, and anything that waits too long is skipped. Mods and you always go first."),
            None,
            |ui| {
                for (l, v) in [("Viewer cooldown (s)", &mut s.cooldown), ("Commands waiting per viewer", &mut s.per_user), ("Drop commands older than (s)", &mut s.max_age), ("Songs waiting to download", &mut s.music_max)] {
                    form_row(ui, l, 236.0, |ui| {
                        input_h(ui, v, "", true, 110.0, true);
                    });
                }
            },
        );
        card(ui, Some("Safety and votes"), Some("Rate limits, the protect mode and how many votes a revert or restart needs"), None, |ui| {
            toggle(ui, &mut s.rate_on, "Rate limit viewers (strikes lead to an automatic 5 minute timeout)");
            toggle(ui, &mut s.protect, "Protect the VM (block dangerous commands and long text)");
            toggle(ui, &mut s.allow_shell, "Let viewers use !run / !cmd while protected");
            toggle(ui, &mut s.lan, "Serve overlays on the LAN (restart needed)");
            ui.add_space(4.0);
            for (l, v) in [("Commands per viewer per 10 s", &mut s.rate_limit), ("Max text length", &mut s.max_type), ("Votes needed to revert", &mut s.vote_revert), ("Votes needed to restart", &mut s.vote_restart), ("Vote time (s)", &mut s.vote_time)] {
                form_row(ui, l, 236.0, |ui| {
                    input_h(ui, v, "", true, 110.0, true);
                });
            }
        });
        if button(ui, "Save all settings", Tone::Primary, Size::Lg, Some("check")).clicked() {
            let f = |x: &str, d: f64| crate::util::py_float(x).filter(|v| v.is_finite()).unwrap_or(d);
            let i = |x: &str, d: i64| f(x, d as f64).trunc() as i64;
            {
                let mut c = app.cfg.lock();
                let p = s.prefix.trim();
                c.set("command_prefix", json!(if p.is_empty() || p.chars().count() > 3 || p.chars().any(char::is_whitespace) { "!" } else { p }));
                c.set("keyboard_layout", json!(s.layout));
                c.set("app_name", json!(s.app_name));
                c.set("auto_start", json!(s.auto_start));
                c.set("enable_chat", json!(s.enable_chat));
                c.set("enable_starting_scene", json!(s.starting_scene));
                c.set("strict_live_check", json!(s.strict_live));
                c.set("ultra_speed", json!(s.ultra));
                c.set("stats_interval", json!(i(&s.stats_int, 15).max(5)));
                c.set("typing_speed", json!(f(&s.typing, 0.015).clamp(0.0, 2.0)));
                c.set("key_delay", json!(f(&s.key_delay, 0.015).clamp(0.0, 2.0)));
                c.set("mouse_delay", json!(f(&s.mouse_delay, 0.005).clamp(0.0, 2.0)));
                c.set("viewer_cooldown", json!(f(&s.cooldown, 1.5).max(0.0)));
                c.set("queue_per_user", json!(i(&s.per_user, 2).clamp(1, 20)));
                c.set("queue_max_age", json!(i(&s.max_age, 30).clamp(3, 3600)));
                c.set("music_queue_max", json!(i(&s.music_max, 8).clamp(1, 100)));
                c.set("rate_limit_enabled", json!(s.rate_on));
                c.set("viewer_rate_limit", json!(i(&s.rate_limit, 7).max(1)));
                c.set("protect_vm", json!(s.protect));
                c.set("allow_viewer_shell", json!(s.allow_shell));
                c.set("max_type_len", json!(i(&s.max_type, 200).max(1)));
                c.set("vote_needed_revert", json!(i(&s.vote_revert, 2).clamp(1, 100)));
                c.set("vote_needed_restart", json!(i(&s.vote_restart, 2).clamp(1, 100)));
                c.set("vote_time", json!(i(&s.vote_time, 60).clamp(15, 900)));
                c.set("flask_bind_lan", json!(s.lan));
                c.save();
            }
            app.st.lock().say_admin_only = s.say_admin;
            app.listening.store(s.enable_chat, Ordering::Relaxed);
            app.toast("Settings saved", "ok");
        }
    }

    fn keys(&mut self, ui: &mut egui::Ui) {
        card(ui, Some("Type text"), None, None, |ui| {
            ui.horizontal(|ui| {
                let w = ui.available_width() - 250.0;
                let r = input(ui, &mut self.f.keys_text, "Text to type into the VM", true, w);
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if button(ui, "Type", Tone::Primary, Size::Md, Some("text")).clicked() && !self.f.keys_text.is_empty() {
                    let t = std::mem::take(&mut self.f.keys_text);
                    self.act("!type", &t);
                }
                if (button(ui, "Send (+Enter)", Tone::Go, Size::Md, Some("send")).clicked() || enter) && !self.f.keys_text.is_empty() {
                    let t = std::mem::take(&mut self.f.keys_text);
                    self.act("!send", &t);
                }
            });
        });
        let keys = ["enter", "esc", "tab", "space", "backspace", "delete", "up", "down", "left", "right", "home", "end", "pageup", "pagedown", "insert", "capslock"];
        card(ui, Some("Keys"), None, None, |ui| {
            let items: Vec<(&str, Tone)> = keys.iter().map(|k| (*k, Tone::Neutral)).collect();
            if let Some(i) = grid_buttons(ui, &items, 8) {
                self.act("!key", keys[i]);
            }
        });
        let nums = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
        card(ui, Some("Numbers"), None, None, |ui| {
            let items: Vec<(&str, Tone)> = nums.iter().map(|k| (*k, Tone::Neutral)).collect();
            if let Some(i) = grid_buttons(ui, &items, 10) {
                self.act("!key", nums[i]);
            }
        });
        let fk = ["f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12"];
        card(ui, Some("Function keys"), None, None, |ui| {
            let items: Vec<(&str, Tone)> = fk.iter().map(|k| (*k, Tone::Neutral)).collect();
            if let Some(i) = grid_buttons(ui, &items, 12) {
                self.act("!key", fk[i]);
            }
        });
        let combos = [("Win+R", "win+r"), ("Win+D", "win+d"), ("Win+E", "win+e"), ("Alt+Tab", "alt+tab"), ("Alt+F4", "alt+f4"), ("Ctrl+C", "ctrl+c"), ("Ctrl+V", "ctrl+v"), ("Ctrl+A", "ctrl+a"), ("Ctrl+Z", "ctrl+z"), ("Ctrl+Shift+Esc", "ctrl+shift+esc"), ("Ctrl+Alt+Del", "ctrl+alt+delete"), ("Win", "win")];
        card(ui, Some("Combos"), None, None, |ui| {
            let items: Vec<(&str, Tone)> = combos.iter().map(|(l, _)| (*l, Tone::Violet)).collect();
            if let Some(i) = grid_buttons(ui, &items, 4) {
                let c = combos[i].1;
                if c == "win" {
                    self.act("!key", "win");
                } else {
                    self.act("!combo", c);
                }
            }
        });
    }

    fn mouse(&mut self, ui: &mut egui::Ui) {
        card(ui, Some("Move"), None, None, |ui| {
            let items = [("Move up", Tone::Neutral), ("Move down", Tone::Neutral), ("Move left", Tone::Neutral), ("Move right", Tone::Neutral)];
            if let Some(i) = grid_buttons(ui, &items, 4) {
                self.act("!move", ["up 100", "down 100", "left 100", "right 100"][i]);
            }
        });
        card(ui, Some("Click and scroll"), None, None, |ui| {
            let items = [("Left click", Tone::Info), ("Right click", Tone::Violet), ("Middle click", Tone::Go), ("Double click", Tone::Info), ("Scroll up", Tone::Neutral), ("Scroll down", Tone::Neutral)];
            if let Some(i) = grid_buttons(ui, &items, 3) {
                match i {
                    0 => self.act("!click", ""),
                    1 => self.act("!rclick", ""),
                    2 => self.act("!mclick", ""),
                    3 => self.act("!click", "2"),
                    4 => self.act("!scroll", "3"),
                    _ => self.act("!scroll", "-3"),
                }
            }
        });
        card(ui, Some("Go to a position"), None, None, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("X").font(theme::semi(9.4)).color(t().muted));
                input_h(ui, &mut self.f.mouse_x, "x", true, 80.0, true);
                ui.label(egui::RichText::new("Y").font(theme::semi(9.4)).color(t().muted));
                input_h(ui, &mut self.f.mouse_y, "y", true, 80.0, true);
                if button(ui, "Go", Tone::Primary, Size::Md, Some("send")).clicked() {
                    let a = format!("{} {}", self.f.mouse_x.trim(), self.f.mouse_y.trim());
                    if crate::util::parse_xy(&a, 0, 16384).is_some() {
                        self.act("!abs", &a);
                    } else {
                        self.app.toast("Type a number for X and Y", "warn");
                    }
                }
            });
        });
    }

    fn macros(&mut self, ui: &mut egui::Ui) {
        card(ui, Some("Quick macros"), Some("One-click command sequences. Build your own on the Commands page."), None, |ui| {
            let items = [
                ("Open Run", Tone::Violet),
                ("Open Notepad", Tone::Violet),
                ("Open browser", Tone::Violet),
                ("Minimize all", Tone::Neutral),
                ("Task Manager", Tone::Neutral),
                ("File Explorer", Tone::Neutral),
                ("Select all", Tone::Neutral),
                ("Screenshot", Tone::Go),
            ];
            if let Some(i) = grid_buttons(ui, &items, 4) {
                match i {
                    0 => self.act("!combo", "win+r"),
                    1 => self.chain(&[("!combo", "win+r"), ("!wait", "0.6"), ("!send", "notepad")]),
                    2 => self.chain(&[("!combo", "win+r"), ("!wait", "0.6"), ("!send", "https://youtube.com")]),
                    3 => self.act("!combo", "win+d"),
                    4 => self.act("!combo", "ctrl+shift+esc"),
                    5 => self.act("!combo", "win+e"),
                    6 => self.act("!combo", "ctrl+a"),
                    _ => self.act("!key", "printscreen"),
                }
            }
        });
        let cmds = self.app.cfg.lock().get("custom_commands").and_then(|v| v.as_object().cloned()).unwrap_or_default();
        if !cmds.is_empty() {
            card(ui, Some("Your commands"), Some("Custom commands from the Commands page - click to run one."), None, |ui| {
                let names: Vec<String> = cmds.keys().cloned().collect();
                let items: Vec<(&str, Tone)> = names.iter().map(|k| (k.as_str(), Tone::Info)).collect();
                if let Some(i) = grid_buttons(ui, &items, 4) {
                    self.app.manual_cmd(&names[i]);
                }
            });
        }
    }

    fn quick_type(&mut self, ui: &mut egui::Ui) {
        let app = self.app.clone();
        card(ui, Some("Type a block"), Some("Every line is typed, with Enter between lines."), None, |ui| {
            multiline(ui, &mut self.f.qt_text, "", 7, true);
            ui.add_space(6.0);
            let w = ((ui.available_width() - 8.0) / 2.0).floor();
            ui.horizontal(|ui| {
                let a = button_sized(ui, "Type block", Tone::Primary, Size::Sm, None, Some(w)).clicked();
                let b = button_sized(ui, "Type block + Enter", Tone::Go, Size::Sm, None, Some(w)).clicked();
                if (a || b) && !self.f.qt_text.is_empty() {
                    let lines: Vec<String> = self.f.qt_text.lines().map(|s| s.to_string()).collect();
                    let mut steps: Vec<Action> = Vec::new();
                    for (i, l) in lines.iter().enumerate() {
                        if !l.is_empty() {
                            steps.push(Action::new("!type", l, "[console]"));
                        }
                        if i + 1 < lines.len() || b {
                            steps.push(Action::new("!key", "enter", "[console]"));
                        }
                    }
                    app.trigger_command_chain(steps, true);
                }
            });
        });
        let snippets: Vec<String> = app.cfg.lock().get("snippets").and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
        card(ui, Some("Snippets"), Some("Saved text you type often"), None, |ui| {
            ui.horizontal(|ui| {
                let w = ui.available_width() - 70.0;
                input(ui, &mut self.f.snippet_new, "New snippet", true, w);
                if button(ui, "Save", Tone::Go, Size::Md, Some("plus")).clicked() && !self.f.snippet_new.trim().is_empty() {
                    let mut v = snippets.clone();
                    v.push(std::mem::take(&mut self.f.snippet_new));
                    app.cfg.lock().set("snippets", json!(v));
                    app.save_settings();
                }
            });
            if snippets.is_empty() {
                ui.label(egui::RichText::new("No snippets yet.").font(theme::ui(8.8)).color(t().faint));
            }
            let mut del = None;
            for (i, sn) in snippets.iter().enumerate() {
                ui.horizontal(|ui| {
                    if button(ui, "Type", Tone::Neutral, Size::Sm, Some("text")).clicked() {
                        self.act("!type", sn);
                    }
                    ui.label(egui::RichText::new(crate::util::truncate_chars(sn, 90)).font(theme::mono(9.4)).color(t().hi));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if button(ui, "", Tone::Ghost, Size::Sm, Some("trash")).clicked() {
                            del = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = del {
                let mut v = snippets.clone();
                v.remove(i);
                app.cfg.lock().set("snippets", json!(v));
                app.save_settings();
            }
        });
    }

    fn win_apps(&mut self, ui: &mut egui::Ui) {
        let apps = [
            ("Notepad", "notepad"),
            ("Calculator", "calc"),
            ("Paint", "mspaint"),
            ("Explorer", "explorer"),
            ("Command Prompt", "cmd"),
            ("Task Manager", "taskmgr"),
            ("Control Panel", "control"),
            ("Registry", "regedit"),
            ("WordPad", "write"),
            ("Snipping Tool", "snippingtool"),
            ("Edge", "msedge"),
            ("Chrome", "chrome"),
            ("Settings", "ms-settings:"),
            ("Char Map", "charmap"),
            ("Services", "services.msc"),
            ("Device Mgr", "devmgmt.msc"),
        ];
        card(ui, Some("Windows apps"), Some("Launches through Win+R inside the VM."), None, |ui| {
            let items: Vec<(&str, Tone)> = apps.iter().map(|(l, _)| (*l, Tone::Violet)).collect();
            if let Some(i) = grid_buttons(ui, &items, 4) {
                self.chain(&[("!combo", "win+r"), ("!wait", "0.6"), ("!send", apps[i].1)]);
            }
            ui.add_space(4.0);
            if button(ui, "Open Run dialog", Tone::Neutral, Size::Md, None).clicked() {
                self.act("!combo", "win+r");
            }
        });
    }

    fn snapshots(&mut self, ui: &mut egui::Ui) {
        let app = self.app.clone();
        card(ui, Some("Snapshots of the active VM"), None, None, |ui| {
            ui.horizontal(|ui| {
                let cur = app.st.lock().current_snapshot.clone();
                if self.f.snap_sel.is_empty() {
                    self.f.snap_sel = cur.clone();
                }
                egui::ComboBox::from_id_salt("snapsel").selected_text(egui::RichText::new(if self.f.snap_sel.is_empty() { "(no snapshot)".into() } else if self.f.snap_sel == cur { format!("{}   (revert target)", self.f.snap_sel) } else { self.f.snap_sel.clone() }).font(theme::ui(9.8))).width(300.0).show_ui(ui, |ui| {
                    for s in self.snaps.clone() {
                        ui.selectable_value(&mut self.f.snap_sel, s.clone(), s);
                    }
                });
                if button(ui, "Refresh", Tone::Neutral, Size::Sm, Some("refresh")).clicked() {
                    self.snaps = app.vbox.snapshots();
                }
            });
            ui.add_space(4.0);
            let items = [("Restore selected", Tone::Danger), ("Set as target", Tone::Violet), ("Delete selected", Tone::Neutral)];
            if let Some(i) = grid_buttons(ui, &items, 3) {
                let s = self.f.snap_sel.clone();
                if s.is_empty() {
                    app.toast("Pick a snapshot first", "warn");
                } else {
                    match i {
                        0 => {
                            app.save_snapshot_name(&s);
                            self.act("revert", "");
                        }
                        1 => {
                            app.save_snapshot_name(&s);
                            app.toast(&format!("Revert target: {}", s), "ok");
                        }
                        _ => {
                            let vb = app.vbox.clone();
                            let a2 = app.clone();
                            std::thread::spawn(move || {
                                let n = vb.name();
                                let ok = vb.run(&["snapshot", &n, "delete", &s], 120).map(|o| o.status.success()).unwrap_or(false);
                                a2.toast(&if ok { format!("Deleted snapshot {}", s) } else { format!("Couldn't delete {}", s) }, if ok { "ok" } else { "bad" });
                            });
                        }
                    }
                }
            }
        });
        card(ui, Some("New snapshot"), None, None, |ui| {
            ui.horizontal(|ui| {
                let w = ui.available_width() - 170.0;
                input(ui, &mut self.f.snap_name, "Snapshot name", true, w);
                if button(ui, "Create snapshot", Tone::Go, Size::Md, Some("camera")).clicked() {
                    let n = std::mem::take(&mut self.f.snap_name);
                    self.act("makesnapshot", n.trim());
                }
            });
        });
    }

    fn system(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let app = self.app.clone();
        card(ui, Some("Live internals"), None, None, |ui| {
            let s = (now() - app.start_time) as i64;
            let st = app.queue.stats();
            let rows = [
                ("uptime", format!("{}h {}m {}s", s / 3600, (s % 3600) / 60, s % 60)),
                ("queue size", app.queue.qsize().to_string()),
                ("viewers waiting", app.queue.waiting_viewers().to_string()),
                ("jobs queued", st.jobs.to_string()),
                ("dropped (stale / capped / full)", format!("{} / {} / {}", st.stale, st.capped, st.overflow)),
                ("input mode", if app.vbox.cli_input() { "vboxmanage keyboard".into() } else { "com".into() }),
                ("vm running", if app.vbox.is_running() { "yes".into() } else { "no".into() }),
                ("vm maintenance", if app.vm_maintenance.load(Ordering::Relaxed) { "yes".into() } else { "no".into() }),
                ("commands run / failed", format!("{} / {}", app.total_cmds.load(Ordering::Relaxed), app.failed_cmds.load(Ordering::Relaxed))),
            ];
            for (k, v) in rows {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(300.0, 16.0), Sense::hover());
                    ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, k, theme::mono(9.4), t.ok);
                    ui.label(egui::RichText::new(v).font(theme::mono(9.4)).color(t.ok));
                });
            }
        });
        card(ui, Some("Recovery"), None, None, |ui| {
            let items = [
                ("Rebuild COM", Tone::Info),
                ("Kill VBox tasks", Tone::Danger),
                ("Kill VBox global iface", Tone::Danger),
                ("Close crash dialogs", Tone::Warn),
                ("Force fix VM", Tone::Warn),
                ("Clear command queue", Tone::Neutral),
                ("Release stuck keys", Tone::Neutral),
                ("Restart app", Tone::Violet),
            ];
            if let Some(i) = grid_buttons(ui, &items, 3) {
                let vb = app.vbox.clone();
                match i {
                    0 => {
                        vb.force_refresh();
                        app.toast("COM session will be rebuilt", "info");
                    }
                    1 => {
                        std::thread::spawn(move || vb.kill_tasks());
                    }
                    2 => {
                        std::thread::spawn(move || vb.kill_global());
                    }
                    3 => {
                        let a2 = app.clone();
                        std::thread::spawn(move || {
                            let n = vb.dismiss_crash_dialogs();
                            a2.toast(&format!("Closed {} crash dialog(s)", n), "info");
                        });
                    }
                    4 => self.act("forcefixvm", ""),
                    5 => {
                        app.clear_commands();
                        app.toast("Command queue cleared", "ok");
                    }
                    6 => self.act("!key", "shift"),
                    _ => crate::restart_self(),
                }
            }
        });
    }

    fn overlays(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let app = self.app.clone();
        let port = crate::overlay::PORT.load(Ordering::Relaxed);
        let base = format!("http://localhost:{}", if port > 0 { port } else { crate::config::overlay_port() });
        card(ui, Some("OBS overlays"), Some(&format!("Local server on port {}. Add these as Browser Sources in OBS.", port)), None, |ui| {
            let items = [
                ("Pulse", "/pulse"),
                ("VM Status", "/vmstatus"),
                ("OG Classic", "/ogchat"),
                ("Liquid Glass", "/obsnew"),
                ("Classic Dark", "/oldobsnew"),
                ("Legacy", "/obs"),
                ("Big Stats", "/obs2"),
                ("Live Stats", "/stats"),
                ("Clock", "/clock"),
                ("Ultra Debug", "/ultradebug"),
                ("Debug Chat", "/debugchat"),
                ("Index", "/"),
            ];
            let b: Vec<(&str, Tone)> = items.iter().map(|(l, _)| (*l, Tone::Violet)).collect();
            if let Some(i) = grid_buttons(ui, &b, 4) {
                open_url(&format!("{}{}", base, items[i].1));
            }
        });
        let mut o: serde_json::Map<String, Value> = serde_json::from_value(json!({"theme": "glass", "side": "left", "commands": "show", "fade": "0", "max": 24, "accent": "",
            "avatars": true, "rail": true, "system": true, "hud": true, "stats": false, "time": false, "group": true}))
        .unwrap();
        if let Some(cur) = app.cfg.lock().get("pulse_opts").and_then(|v| v.as_object().cloned()) {
            for (k, v) in cur {
                if o.contains_key(&k) {
                    o.insert(k, v);
                }
            }
        }
        let gs = |o: &serde_json::Map<String, Value>, k: &str| match o.get(k) {
            Some(Value::String(s)) => s.clone(),
            Some(v) => v.to_string(),
            None => String::new(),
        };
        let gb = |o: &serde_json::Map<String, Value>, k: &str| o.get(k).map(|v| v.as_bool().unwrap_or_else(|| v.as_i64().unwrap_or(0) != 0)).unwrap_or(false);
        let url = {
            let d = [("theme", "glass"), ("commands", "show"), ("fade", "0"), ("max", "24"), ("accent", "")];
            let mut q: Vec<String> = Vec::new();
            if gs(&o, "theme") != "glass" {
                q.push(gs(&o, "theme"));
            }
            if gs(&o, "side") == "right" {
                q.push("right".into());
            }
            for (k, dv) in d.iter().skip(1) {
                let v = gs(&o, k);
                if v != *dv {
                    q.push(format!("{}={}", k, v));
                }
            }
            for (k, dv) in [("avatars", true), ("rail", true), ("system", true), ("hud", true), ("stats", false), ("time", false), ("group", true)] {
                if gb(&o, k) != dv {
                    q.push(format!("{}={}", k, if gb(&o, k) { 1 } else { 0 }));
                }
            }
            format!("{}/pulse{}", base, if q.is_empty() { String::new() } else { format!("?{}", q.join("&")) })
        };
        let mut changed = false;
        let url2 = url.clone();
        let mut open_act = |ui: &mut egui::Ui| {
            if button(ui, "Copy link", Tone::Primary, Size::Sm, Some("copy")).clicked() {
                ui.ctx().copy_text(url2.clone());
                app.toast("Pulse link copied", "ok");
            }
            if button(ui, "Open", Tone::Neutral, Size::Sm, Some("eye")).clicked() {
                open_url(&url2);
            }
        };
        card(
            ui,
            Some("Pulse chat"),
            Some("YT2VM's own chat overlay. Every viewer gets a colour and an avatar on a timeline rail, commands show up as chips, and a bar on top shows live votes and the command that is running right now. Pick the look here, then copy the link into an OBS Browser Source (a tall source like 460 x 900 works well). Short links work too: /pulse is Glass, /pulse?paper, /pulse?midnight, /pulse?solid, /pulse?mono, and add &right for avatars on the right."),
            Some(&mut open_act),
            |ui| {
                let segs: [(&str, &str, &[(&str, &str)]); 5] = [
                    ("Look", "theme", &[("glass", "Glass"), ("midnight", "Midnight"), ("solid", "Solid"), ("paper", "Paper"), ("mono", "Mono")]),
                    ("Accent", "accent", &[("", "Teal"), ("9b7bff", "Violet"), ("ff5c7a", "Red"), ("ffc13b", "Gold"), ("4da3ff", "Blue"), ("6ee26a", "Green")]),
                    ("Side", "side", &[("left", "Avatars left"), ("right", "Avatars right")]),
                    ("Commands", "commands", &[("show", "Show as chips"), ("hide", "Hide"), ("only", "Only commands")]),
                    ("Fade out after", "fade", &[("0", "Never"), ("30", "30 s"), ("60", "1 min"), ("120", "2 min")]),
                ];
                for (label, key, opts) in segs {
                    form_row(ui, label, 146.0, |ui| {
                        let mut cur = gs(&o, key);
                        if segmented(ui, opts, &mut cur) {
                            o.insert(key.into(), json!(cur));
                            changed = true;
                        }
                    });
                }
                form_row(ui, "Max messages", 146.0, |ui| {
                    let mut mx = o.get("max").and_then(|v| v.as_i64()).unwrap_or(24);
                    if ui.add(egui::DragValue::new(&mut mx).range(3..=80).speed(0.3)).changed() {
                        o.insert("max".into(), json!(mx));
                        changed = true;
                    }
                });
                form_row(ui, "Show", 146.0, |ui| {
                    for (k, l) in [("avatars", "Avatars"), ("rail", "Timeline rail"), ("system", "System messages")] {
                        let mut v = gb(&o, k);
                        if toggle(ui, &mut v, l).changed() {
                            o.insert(k.into(), json!(v));
                            changed = true;
                        }
                        ui.add_space(8.0);
                    }
                });
                form_row(ui, "", 146.0, |ui| {
                    for (k, l) in [("hud", "Vote + running bar"), ("stats", "Viewers and likes"), ("time", "Time"), ("group", "Group messages")] {
                        let mut v = gb(&o, k);
                        if toggle(ui, &mut v, l).changed() {
                            o.insert(k.into(), json!(v));
                            changed = true;
                        }
                        ui.add_space(8.0);
                    }
                });
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&url).font(theme::mono(9.6)).color(t.accent));
            },
        );
        if changed {
            app.cfg.lock().set("pulse_opts", Value::Object(o));
            app.save_settings();
        }
        card(ui, Some("Chat size"), None, None, |ui| {
            let cur = app.ov.lock().scale;
            let sizes = [(1.0, "Small"), (1.4, "Normal"), (1.8, "Big"), (2.3, "Huge")];
            let best = sizes.iter().min_by(|a, b| (a.0 - cur).abs().partial_cmp(&(b.0 - cur).abs()).unwrap()).map(|x| x.0).unwrap_or(1.4);
            let opts: Vec<(String, &str)> = sizes.iter().map(|(v, l)| (format!("{}", v), *l)).collect();
            let opt_refs: Vec<(&str, &str)> = opts.iter().map(|(a, b)| (a.as_str(), *b)).collect();
            let mut sel = format!("{}", best);
            form_row(ui, "Chat size", 146.0, |ui| {
                if segmented(ui, &opt_refs, &mut sel) {
                    let v: f64 = sel.parse().unwrap_or(1.4);
                    app.ov.lock().scale = v;
                    app.cfg.lock().set("overlay_scale", json!(v));
                    app.save_settings();
                }
            });
            hint(ui, "Changes the text size on every chat overlay live, no OBS refresh needed. Add ?scale=1.6 to one overlay's URL to pin its size.", 154.0);
        });
    }

    fn chat_tools(&mut self, ui: &mut egui::Ui) {
        let app = self.app.clone();
        card(ui, Some("Send to chat and overlays"), None, None, |ui| {
            form_row(ui, "Announce", 96.0, |ui| {
                let w = ui.available_width() - 100.0;
                input(ui, &mut self.f.announce, "Announcement text", false, w);
                if button_sized(ui, "Send", Tone::Primary, Size::Sm, Some("send"), Some(90.0)).clicked() && !self.f.announce.trim().is_empty() {
                    let a = std::mem::take(&mut self.f.announce);
                    app.log("[announcement]", &a, "sysmsg");
                }
            });
            form_row(ui, "Flash", 96.0, |ui| {
                let w = ui.available_width() - 100.0;
                input(ui, &mut self.f.flash, "Flash text", false, w);
                if button_sized(ui, "Flash", Tone::Violet, Size::Sm, Some("sparkle"), Some(90.0)).clicked() && !self.f.flash.trim().is_empty() {
                    let a = std::mem::take(&mut self.f.flash);
                    app.send_flash(&a, "info", 6);
                }
            });
            form_row(ui, "Test message", 96.0, |ui| {
                let w = ui.available_width() - 100.0;
                input(ui, &mut self.f.test_msg, "!type hello   (runs as the console)", true, w);
                if button_sized(ui, "Inject", Tone::Go, Size::Sm, Some("play"), Some(90.0)).clicked() && !self.f.test_msg.trim().is_empty() {
                    let a = std::mem::take(&mut self.f.test_msg);
                    app.manual_cmd(&a);
                }
            });
        });
        card(ui, Some("Chat history"), None, None, |ui| {
            let locked = app.chat_paused.load(Ordering::Relaxed);
            let items = [("Clear chat history", Tone::Danger), ("Export all messages", Tone::Violet), (if locked { "Open chat" } else { "Pause chat" }, Tone::Warn)];
            if let Some(i) = grid_buttons(ui, &items, 3) {
                match i {
                    0 => {
                        app.clear_history();
                        app.toast("Chat history cleared", "ok");
                    }
                    1 => self.export_messages(),
                    _ => {
                        app.chat_paused.store(!locked, Ordering::Relaxed);
                        app.log("[system]", &format!("chat {}.", if locked { "unpaused" } else { "paused" }), "sysmsg");
                    }
                }
            }
        });
    }

    fn moderation(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let app = self.app.clone();
        card(ui, Some("Moderate a viewer"), None, None, |ui| {
            form_row(ui, "User", 50.0, |ui| {
                let w = ui.available_width();
                input(ui, &mut self.f.mod_user, "@username", true, w);
            });
            ui.add_space(4.0);
            let locked = app.chat_paused.load(Ordering::Relaxed);
            let items = [("Blacklist", Tone::Danger), ("Un-blacklist", Tone::Go), (if locked { "Open chat" } else { "Pause chat" }, Tone::Warn), ("Clear votes", Tone::Neutral)];
            if let Some(i) = grid_buttons(ui, &items, 4) {
                let u = self.f.mod_user.replace('@', "").trim().to_lowercase();
                match i {
                    0 | 1 if u.is_empty() => app.toast("Type a username first", "warn"),
                    0 => {
                        app.handle_mod_command("!ban", &u, "[console]", true);
                    }
                    1 => {
                        app.handle_mod_command("!unban", &u, "[console]", true);
                    }
                    2 => {
                        app.chat_paused.store(!locked, Ordering::Relaxed);
                        app.log("[system]", &format!("chat {}.", if locked { "unpaused" } else { "paused" }), "sysmsg");
                    }
                    _ => {
                        app.votes.lock().clear();
                        app.toast("Votes cleared", "ok");
                    }
                }
            }
        });
        card(ui, Some("Blacklisted users"), None, None, |ui| {
            let (bl, tb): (Vec<String>, Vec<(String, f64)>) = {
                let st = app.st.lock();
                let mut b: Vec<String> = st.blacklisted.iter().cloned().collect();
                b.sort();
                (b, st.timed_bans.iter().map(|(k, v)| (k.clone(), *v)).filter(|(_, v)| *v > now()).collect())
            };
            let mut lines: Vec<(String, Color32)> = bl.iter().map(|u| (format!("{:<32} banned", u), t.bad)).collect();
            for (u, until) in tb {
                lines.push((format!("{:<32} timed out, {}s left", u, (until - now()) as i64), t.warn));
            }
            if lines.is_empty() {
                lines.push(("(nobody)".into(), t.faint));
            }
            mono_block(ui, &lines, 200.0, false, "bl");
        });
    }

    fn load_event_log(&mut self) {
        let t = t();
        let tab = self.f.ev_tab.clone();
        let mut out: Vec<(String, Color32)> = Vec::new();
        let read_arr = |p: std::path::PathBuf| -> Vec<Value> { std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).and_then(|v| v.as_array().cloned()).unwrap_or_default() };
        match tab.as_str() {
            "console" => {
                for l in crate::log::CONSOLE.lock().iter() {
                    out.push((l.text.clone(), if l.level == "ERROR" { t.bad } else { t.muted }));
                }
            }
            "mod" => {
                for e in read_arr(crate::config::modlogs_path()) {
                    out.push((format!("[{}] {}: {}", e["time"].as_str().unwrap_or(""), e["username"].as_str().unwrap_or(""), e["command"].as_str().unwrap_or("")), t.text));
                }
            }
            "votes" => {
                for e in read_arr(crate::config::voteslogs_path()) {
                    let a = e["action"].as_str().unwrap_or("");
                    out.push((format!("[{}] {:<14} {} -> {} ({})", e["time"].as_str().unwrap_or(""), a, e["user"].as_str().unwrap_or(""), e["vote"].as_str().unwrap_or(""), e["progress"].as_str().unwrap_or("")), if a.contains("passed") { t.ok } else { t.text }));
                }
            }
            "music" => {
                for e in read_arr(crate::config::file("musiclog.json")) {
                    out.push((format!("[{}] {} {} {}", e["time"].as_str().unwrap_or(""), e["action"].as_str().unwrap_or(""), e["user"].as_str().unwrap_or(""), e["title"].as_str().unwrap_or("")), t.text));
                }
            }
            _ => {
                if let Ok(s) = std::fs::read_to_string(crate::config::allmsglogs_path()) {
                    for l in s.lines().rev().take(2000).collect::<Vec<_>>().into_iter().rev() {
                        if let Ok(e) = serde_json::from_str::<Value>(l) {
                            out.push((format!("[{}] {}: {}", e["time"].as_str().unwrap_or(""), e["username"].as_str().unwrap_or(""), e["message"].as_str().unwrap_or("")), t.text));
                        }
                    }
                }
            }
        }
        self.f.ev_cache = out;
        self.f.ev_t = now();
        self.f.ev_key = tab;
    }

    fn event_log(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let full = ui.max_rect();
        ui.horizontal(|ui| {
            segmented(ui, &[("console", "Live console"), ("mod", "Mod / owner"), ("votes", "Votes"), ("music", "Music"), ("all", "All messages")], &mut self.f.ev_tab);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut a = self.f.ev_auto;
                if toggle(ui, &mut a, "Auto-refresh").changed() {
                    self.f.ev_auto = a;
                }
            });
        });
        ui.add_space(4.0);
        let mut refresh = false;
        ui.horizontal(|ui| {
            let w = ui.available_width() - 110.0;
            input(ui, &mut self.f.ev_filter, "Filter...", true, w);
            refresh = button(ui, "Refresh", Tone::Neutral, Size::Md, Some("refresh")).clicked();
        });
        if refresh || self.f.ev_key != self.f.ev_tab || (self.f.ev_auto && now() - self.f.ev_t > 2.0) {
            crate::log::jlog_flush();
            self.load_event_log();
        }
        ui.add_space(6.0);
        let flt = self.f.ev_filter.to_lowercase();
        let mut lines: Vec<(String, Color32)> = self.f.ev_cache.iter().filter(|(l, _)| flt.is_empty() || l.to_lowercase().contains(&flt)).cloned().collect();
        if lines.is_empty() {
            lines.push(("(no entries yet)".into(), t.faint));
        }
        let h = full.max.y - ui.cursor().min.y - 24.0;
        mono_block(ui, &lines, h, true, "evlog");
    }

    fn backup(&mut self, ui: &mut egui::Ui) {
        let app = self.app.clone();
        card(ui, Some("Backup and export"), Some("Copies go into a 'backups' folder next to the app."), None, |ui| {
            let items = [("Back up settings", Tone::Go), ("Export logs", Tone::Violet), ("Open app folder", Tone::Neutral)];
            if let Some(i) = grid_buttons(ui, &items, 3) {
                let dir = crate::config::app_dir().join("backups");
                let _ = std::fs::create_dir_all(&dir);
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
                match i {
                    0 => {
                        app.save_settings();
                        let ok = std::fs::copy(crate::config::settings_path(), dir.join(format!("settings-{}.json", stamp))).is_ok();
                        app.toast(if ok { "Settings backed up" } else { "Couldn't back up settings" }, if ok { "ok" } else { "bad" });
                    }
                    1 => {
                        crate::log::jlog_flush();
                        let mut n = 0;
                        for p in [crate::config::logs_path(), crate::config::modlogs_path(), crate::config::voteslogs_path(), crate::config::allmsglogs_path(), crate::config::server_log_path()] {
                            if let Some(name) = p.file_name() {
                                if std::fs::copy(&p, dir.join(format!("{}-{}", stamp, name.to_string_lossy()))).is_ok() {
                                    n += 1;
                                }
                            }
                        }
                        app.toast(&format!("Exported {} log file(s)", n), "ok");
                    }
                    _ => open_url(&crate::config::app_dir().display().to_string()),
                }
            }
        });
    }

    fn appearance(&mut self, ui: &mut egui::Ui) {
        let app = self.app.clone();
        let (cur, acc, size) = {
            let c = app.cfg.lock();
            (c.str("ui_theme", "original"), c.str("accent_color", ""), c.i64("ui_text_size", 0))
        };
        card(ui, Some("Theme"), Some("Changes apply right away and are saved."), None, |ui| {
            let t = t();
            let gap = 10.0;
            let w = ((ui.available_width() - gap * 3.0) / 4.0).floor();
            for row in THEMES.chunks(4) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for d in row {
                        let (r, resp) = ui.allocate_exact_size(vec2(w, 86.0), Sense::click());
                        let sel = d.key == cur;
                        let p = ui.painter();
                        p.rect_filled(r, CornerRadius::same(10), if resp.hovered() { mix(t.card, t.hi, 0.03) } else { t.card });
                        p.rect_stroke(r, CornerRadius::same(10), Stroke::new(if sel { 2.0_f32 } else { 1.0 }, if sel { t.accent } else { t.line }), StrokeKind::Inside);
                        let pv = Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(r.width() - 16.0, 34.0));
                        let dt = d.t;
                        p.rect_filled(pv, CornerRadius::same(6), dt.bg);
                        p.rect_filled(Rect::from_min_size(pv.min, vec2(28.0, pv.height())), CornerRadius { nw: 6, sw: 6, ne: 0, se: 0 }, dt.side);
                        for (k, yy) in [(0, 9.0), (1, 15.0), (2, 21.0)] {
                            p.rect_filled(Rect::from_min_size(pv.min + vec2(7.0, yy), vec2(if k == 0 { 9.0 } else { 13.0 }, 2.0)), CornerRadius::same(1), if k == 0 { dt.accent } else { dt.muted });
                        }
                        let crd = Rect::from_min_size(pv.min + vec2(36.0, 6.0), vec2(pv.width() - 44.0, 22.0));
                        p.rect_filled(crd, CornerRadius::same(4), dt.card);
                        p.rect_filled(Rect::from_min_size(crd.min + vec2(7.0, 6.0), vec2(crd.width() * 0.45, 2.0)), CornerRadius::same(1), dt.hi);
                        p.rect_filled(Rect::from_min_size(crd.min + vec2(7.0, 12.0), vec2(crd.width() * 0.3, 2.0)), CornerRadius::same(1), dt.muted);
                        p.rect_filled(Rect::from_min_size(pos2(crd.max.x - 24.0, crd.min.y + 5.0), vec2(17.0, 11.0)), CornerRadius::same(3), dt.accent);
                        p.text(pos2(r.min.x + 10.0, r.min.y + 56.0), Align2::LEFT_CENTER, d.name, theme::semi(9.0), t.hi);
                        p.text(pos2(r.min.x + 10.0, r.min.y + 72.0), Align2::LEFT_CENTER, crate::util::truncate_chars(d.desc, 34), theme::ui(7.8), t.muted);
                        if sel {
                            let c = pos2(r.max.x - 12.0, r.min.y + 12.0);
                            p.circle_filled(c, 8.0, t.accent);
                            draw_icon(p, "check", Rect::from_center_size(c, vec2(10.0, 10.0)), Color32::from_rgb(0x15, 0x1A, 0x20), 1.8, t.accent);
                        }
                        if resp.clicked() {
                            app.cfg.lock().set("ui_theme", json!(d.key));
                            app.save_settings();
                        }
                    }
                });
                ui.add_space(gap);
            }
        });
        card(ui, Some("Accent"), Some("Used for primary buttons, the active page and focus rings."), None, |ui| {
            let t = t();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (name, col) in ACCENTS {
                    let (r, resp) = ui.allocate_exact_size(vec2(64.0, 58.0), Sense::click());
                    let c = col.map(|x| Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8)).unwrap_or(THEMES.iter().find(|d| d.key == cur).map(|d| d.t.accent).unwrap_or(t.accent));
                    let hex = col.map(|x| format!("#{:06X}", x)).unwrap_or_default();
                    let sel = hex.eq_ignore_ascii_case(&acc) || (col.is_none() && acc.is_empty());
                    let cc = pos2(r.center().x, r.min.y + 18.0);
                    if sel {
                        ui.painter().circle_stroke(cc, 13.0, Stroke::new(2.0_f32, t.hi));
                    }
                    ui.painter().circle_filled(cc, if resp.hovered() { 11.0 } else { 10.0 }, c);
                    if col.is_none() {
                        ui.painter().line_segment([cc + vec2(-6.0, 6.0), cc + vec2(6.0, -6.0)], Stroke::new(1.5_f32, Color32::WHITE));
                    }
                    ui.painter().text(pos2(r.center().x, r.min.y + 44.0), Align2::CENTER_CENTER, *name, if sel { theme::semi(7.6) } else { theme::ui(7.6) }, if sel { t.hi } else { t.muted });
                    if resp.clicked() {
                        app.cfg.lock().set("accent_color", json!(hex));
                        app.save_settings();
                    }
                }
            });
        });
        card(ui, Some("Text size"), None, None, |ui| {
            let mut sel = size.to_string();
            form_row(ui, "Text size", 110.0, |ui| {
                if segmented(ui, &[("-1", "Compact"), ("0", "Normal"), ("1", "Large"), ("2", "Larger")], &mut sel) {
                    app.cfg.lock().set("ui_text_size", json!(sel.parse::<i64>().unwrap_or(0)));
                    app.save_settings();
                }
            });
        });
    }

    fn extra(&mut self, ui: &mut egui::Ui) {
        card(ui, Some("Multi-streaming"), Some("Launch more copies of the app. Each one serves its overlays on the next port (5001, 5002, 5003...)."), None, |ui| {
            if *crate::config::INSTANCE_ID == 1 {
                let labels: Vec<String> = (0..5).map(|i| format!("Spawn multi-stream {}  (port {})", i + 1, 5001 + i)).collect();
                let items: Vec<(&str, Tone)> = labels.iter().map(|l| (l.as_str(), Tone::Violet)).collect();
                if let Some(i) = grid_buttons(ui, &items, 2) {
                    let arg = if i == 0 { "--multistream".to_string() } else { format!("--multistream{}", i + 1) };
                    if let Ok(exe) = std::env::current_exe() {
                        let ok = std::process::Command::new(exe).arg(&arg).spawn().is_ok();
                        self.app.toast(if ok { "Started another copy" } else { "Couldn't start another copy" }, if ok { "ok" } else { "bad" });
                    }
                }
            } else {
                pill(ui, &format!("ACTIVE - instance {}", *crate::config::INSTANCE_ID), Some(t().violet));
            }
        });
    }

    fn help(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let full = ui.max_rect();
        ui.horizontal(|ui| {
            let w = ui.available_width() - 330.0;
            input(ui, &mut self.f.help_filter, "Filter commands...", true, w);
            if button(ui, "What's new", Tone::Go, Size::Md, Some("spark")).clicked() {
                self.app.toast("Rust edition 0.1.0: stage 1 of the port, plus the full Studio UI.", "info");
            }
            if button(ui, "Open user guide", Tone::Primary, Size::Md, Some("book")).clicked() {
                open_url("https://github.com/reallyiron/YT2VM#readme");
            }
        });
        ui.add_space(8.0);
        let flt = self.f.help_filter.trim().to_lowercase();
        let mut lines: Vec<(String, Color32)> = Vec::new();
        let mut cur = "";
        for (role, cmd, desc) in HELP_LINES {
            let line = format!("{}   -   {}", cmd, desc);
            if !flt.is_empty() && !line.to_lowercase().contains(&flt) && !role.to_lowercase().contains(&flt) {
                continue;
            }
            if *role != cur {
                if !cur.is_empty() {
                    lines.push((String::new(), t.text));
                }
                lines.push((role.to_string(), t.accent));
                cur = role;
            }
            lines.push((format!("  {:<42}{}", cmd, desc), t.hi));
        }
        let h = full.max.y - ui.cursor().min.y - 24.0;
        mono_block(ui, &lines, h, false, "help");
    }

    fn diagnostics(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let app = self.app.clone();
        let mut run = self.f.diag.is_empty();
        ui.horizontal(|ui| {
            if button(ui, "Run checks", Tone::Go, Size::Md, Some("check")).clicked() {
                run = true;
            }
            if button(ui, "Copy report", Tone::Neutral, Size::Md, Some("copy")).clicked() {
                let txt: String = self.f.diag.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>().join("\n");
                ui.ctx().copy_text(txt);
                app.toast("Report copied", "ok");
            }
            if button(ui, "Open output log", Tone::Neutral, Size::Md, Some("eventlog")).clicked() {
                open_url(&crate::config::file(&format!("output_log{}.txt", crate::config::suffix())).display().to_string());
            }
        });
        ui.add_space(8.0);
        if run {
            let mut d: Vec<(String, Color32)> = Vec::new();
            let okc = |b: bool| if b { t.ok } else { t.bad };
            let (path, how) = crate::vm::resolve_vbox_path(&app.vbox.cmd());
            d.push((format!("YT2VM {} (Rust)   instance {}   {}", crate::config::VERSION, *crate::config::INSTANCE_ID, std::env::consts::OS), t.hi));
            d.push((format!("app folder        {}", crate::config::app_dir().display()), t.text));
            d.push((format!("settings          {}", crate::config::settings_path().display()), t.text));
            d.push((format!("VBoxManage        {} ({})", path, how), okc(how != "not found")));
            d.push((format!("target VM         {}", app.vbox.name()), t.text));
            d.push((format!("VM running        {}", app.vbox.is_running()), okc(app.vbox.is_running())));
            d.push((format!("input             {}", if app.vbox.cli_input() { "VBoxManage keyboard (no mouse)" } else { "COM keyboard + mouse" }), if app.vbox.cli_input() { t.warn } else { t.ok }));
            d.push((format!("overlay server    port {}", crate::overlay::PORT.load(Ordering::Relaxed)), okc(crate::overlay::PORT.load(Ordering::Relaxed) > 0)));
            d.push((format!("youtube chat      {}", if app.chat_connected.load(Ordering::Relaxed) { "connected" } else { "not connected" }), okc(app.chat_connected.load(Ordering::Relaxed))));
            d.push((String::new(), t.text));
            d.push(("Rust port status".into(), t.accent));
            for (done, what) in crate::PORT_STATUS {
                d.push((format!("  [{}] {}", if *done { "done" } else { "next" }, what), if *done { t.ok } else { t.faint }));
            }
            self.f.diag = d;
            self.f.diag_t = now();
        }
        let lines = self.f.diag.clone();
        card(ui, Some("Report"), Some(&format!("Last run {}s ago", (now() - self.f.diag_t) as i64)), None, |ui| {
            for (l, c) in &lines {
                ui.add(egui::Label::new(egui::RichText::new(l).font(theme::mono(9.4)).color(*c)).wrap());
            }
        });
    }
}
