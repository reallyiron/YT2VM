use crate::app::App;
use crate::queue::Action;
use crate::util::now;
use egui::{Align, Color32, CornerRadius, FontId, Layout, Margin, RichText, Stroke, Vec2};
use serde_json::json;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

const BG: Color32 = Color32::from_rgb(0x0d, 0x10, 0x16);
const PANEL: Color32 = Color32::from_rgb(0x13, 0x17, 0x20);
const CARD: Color32 = Color32::from_rgb(0x19, 0x1e, 0x2a);
const CARD_HI: Color32 = Color32::from_rgb(0x21, 0x28, 0x37);
const LINE: Color32 = Color32::from_rgb(0x2a, 0x31, 0x40);
const TEXT: Color32 = Color32::from_rgb(0xe6, 0xea, 0xf2);
const DIM: Color32 = Color32::from_rgb(0x8a, 0x94, 0xa8);
const ACC: Color32 = Color32::from_rgb(0x4d, 0xa3, 0xff);
const OK: Color32 = Color32::from_rgb(0x22, 0xc5, 0x5e);
const WARN: Color32 = Color32::from_rgb(0xf5, 0x9e, 0x0b);
const BAD: Color32 = Color32::from_rgb(0xff, 0x4d, 0x5e);

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Dashboard,
    Chat,
    Console,
    Vm,
    Settings,
    Overlays,
    Port,
}

struct Draft {
    youtube_url: String,
    vm_name: String,
    vbox_path: String,
    prefix: String,
    layout: String,
    cooldown: String,
    rate_limit: String,
    vote_revert: String,
    vote_restart: String,
    vote_time: String,
    typing_speed: String,
    key_delay: String,
    max_type_len: String,
    protect_vm: bool,
    allow_shell: bool,
    rate_on: bool,
    strict_live: bool,
    auto_start: bool,
    starting_scene: bool,
    enable_chat: bool,
    ultra: bool,
    lan: bool,
}

impl Draft {
    fn load(app: &App) -> Draft {
        let c = app.cfg.lock();
        Draft {
            youtube_url: c.str("youtube_url", ""),
            vm_name: c.str("vm_name", ""),
            vbox_path: c.str("vbox_path", "VBoxManage"),
            prefix: c.str("command_prefix", "!"),
            layout: c.str("keyboard_layout", "US"),
            cooldown: num(c.f64("viewer_cooldown", 1.5)),
            rate_limit: c.i64("viewer_rate_limit", 7).to_string(),
            vote_revert: c.i64("vote_needed_revert", 2).to_string(),
            vote_restart: c.i64("vote_needed_restart", 2).to_string(),
            vote_time: c.i64("vote_time", 60).to_string(),
            typing_speed: num(c.f64("typing_speed", 0.015)),
            key_delay: num(c.f64("key_delay", 0.015)),
            max_type_len: c.i64("max_type_len", 200).to_string(),
            protect_vm: c.bool("protect_vm", false),
            allow_shell: c.bool("allow_viewer_shell", false),
            rate_on: c.bool("rate_limit_enabled", true),
            strict_live: c.bool("strict_live_check", true),
            auto_start: c.bool("auto_start", false),
            starting_scene: c.bool("enable_starting_scene", true),
            enable_chat: c.bool("enable_chat", true),
            ultra: c.bool("ultra_speed", false),
            lan: c.bool("flask_bind_lan", false),
        }
    }
}

fn num(v: f64) -> String {
    let s = format!("{}", v);
    s
}

pub struct Ui {
    app: Arc<App>,
    page: Page,
    cmd: String,
    draft: Draft,
    vms: Vec<String>,
    snaps: Vec<String>,
    vm_err: String,
    saved_t: f64,
    last_refresh: f64,
    chat_follow: bool,
}

impl Ui {
    fn new(app: Arc<App>) -> Ui {
        let draft = Draft::load(&app);
        Ui { app, page: Page::Dashboard, cmd: String::new(), draft, vms: vec![], snaps: vec![], vm_err: String::new(), saved_t: 0.0, last_refresh: 0.0, chat_follow: true }
    }

    fn refresh_vm_lists(&mut self) {
        self.last_refresh = now();
        match crate::vm::list_vms(&self.app.vbox.cmd()) {
            Ok(v) => {
                self.vms = v;
                self.vm_err.clear();
            }
            Err(e) => {
                self.vms.clear();
                self.vm_err = e;
            }
        }
        self.snaps = self.app.vbox.snapshots();
    }

    fn save_draft(&mut self) {
        let d = &self.draft;
        let f = |s: &str, dflt: f64| crate::util::py_float(s).filter(|v| v.is_finite()).unwrap_or(dflt);
        let i = |s: &str, dflt: i64| s.trim().parse::<i64>().unwrap_or(dflt);
        let old_url;
        {
            let mut c = self.app.cfg.lock();
            old_url = c.str("youtube_url", "");
            c.set("youtube_url", json!(d.youtube_url.trim()));
            c.set("vm_name", json!(d.vm_name.trim()));
            c.set("vbox_path", json!(d.vbox_path.trim()));
            let p = d.prefix.trim();
            c.set("command_prefix", json!(if p.is_empty() || p.chars().count() > 3 || p.chars().any(char::is_whitespace) { "!" } else { p }));
            c.set("keyboard_layout", json!(d.layout));
            c.set("viewer_cooldown", json!(f(&d.cooldown, 1.5).max(0.0)));
            c.set("viewer_rate_limit", json!(i(&d.rate_limit, 7).max(1)));
            c.set("vote_needed_revert", json!(i(&d.vote_revert, 2).clamp(1, 100)));
            c.set("vote_needed_restart", json!(i(&d.vote_restart, 2).clamp(1, 100)));
            c.set("vote_time", json!(i(&d.vote_time, 60).clamp(15, 900)));
            c.set("typing_speed", json!(f(&d.typing_speed, 0.015).clamp(0.0, 2.0)));
            c.set("key_delay", json!(f(&d.key_delay, 0.015).clamp(0.0, 2.0)));
            c.set("max_type_len", json!(i(&d.max_type_len, 200).max(1)));
            c.set("protect_vm", json!(d.protect_vm));
            c.set("allow_viewer_shell", json!(d.allow_shell));
            c.set("rate_limit_enabled", json!(d.rate_on));
            c.set("strict_live_check", json!(d.strict_live));
            c.set("auto_start", json!(d.auto_start));
            c.set("enable_starting_scene", json!(d.starting_scene));
            c.set("enable_chat", json!(d.enable_chat));
            c.set("ultra_speed", json!(d.ultra));
            c.set("flask_bind_lan", json!(d.lan));
            c.save();
        }
        self.app.vbox.set_name(self.draft.vm_name.trim());
        self.app.vbox.set_cmd(self.draft.vbox_path.trim());
        self.app.listening.store(self.draft.enable_chat, Ordering::Relaxed);
        let url = self.draft.youtube_url.trim().to_string();
        if url != old_url {
            *self.app.active_url.lock() = url;
            self.app.force_connect.store(true, Ordering::Relaxed);
        }
        self.saved_t = now();
        self.app.toast("Settings saved", "ok");
    }
}

fn card<R>(ui: &mut egui::Ui, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::default().fill(CARD).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(14)).show(ui, f).inner
}

fn title(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).size(20.0).strong().color(TEXT));
}

fn sub(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).size(12.5).color(DIM));
}

fn pill(ui: &mut egui::Ui, text: &str, col: Color32) {
    egui::Frame::default()
        .fill(col.gamma_multiply(0.16))
        .stroke(Stroke::new(1.0_f32, col.gamma_multiply(0.55)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 3.5, col);
                ui.label(RichText::new(text).size(12.0).color(TEXT));
            });
        });
}

fn action_btn(ui: &mut egui::Ui, text: &str, col: Color32) -> bool {
    let b = egui::Button::new(RichText::new(text).size(13.0).color(TEXT)).fill(col.gamma_multiply(0.22)).stroke(Stroke::new(1.0_f32, col.gamma_multiply(0.7))).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(118.0, 34.0));
    ui.add(b).clicked()
}

fn stat(ui: &mut egui::Ui, label: &str, value: &str, col: Color32) {
    egui::Frame::default().fill(CARD).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_min_width(150.0);
        ui.label(RichText::new(label.to_uppercase()).size(10.5).color(DIM));
        ui.label(RichText::new(value).size(if value.chars().count() > 7 { 16.0 } else { 22.0 }).strong().color(col));
    });
}

fn level_color(level: &str, text: &str) -> Color32 {
    let l = text.to_lowercase();
    if level.eq_ignore_ascii_case("error") || l.contains("[error") {
        BAD
    } else if l.contains("[warn") {
        WARN
    } else if level.eq_ignore_ascii_case("chat") {
        TEXT
    } else {
        DIM
    }
}

impl eframe::App for Ui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(250));
        if !self.app.running.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let app = self.app.clone();
        egui::TopBottomPanel::top("top").exact_height(54.0).frame(egui::Frame::default().fill(PANEL).inner_margin(Margin::symmetric(18, 10)).stroke(Stroke::new(1.0_f32, LINE))).show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(7), ACC);
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "Y", FontId::proportional(16.0), BG);
                ui.add_space(6.0);
                ui.label(RichText::new("YT2VM").size(17.0).strong().color(TEXT));
                ui.label(RichText::new(format!("{}  rust", crate::config::VERSION)).size(12.0).color(DIM));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let q = app.queue.qsize();
                    pill(ui, &format!("queue {}", q), if q > 20 { WARN } else { DIM });
                    if app.chat_paused.load(Ordering::Relaxed) {
                        pill(ui, "locked - mods only", WARN);
                    }
                    let vm_up = app.vbox.is_running();
                    pill(ui, &format!("VM {}", if vm_up { "running" } else { "stopped" }), if vm_up { OK } else { BAD });
                    let chat = app.chat_connected.load(Ordering::Relaxed);
                    pill(ui, if chat { "chat connected" } else { "chat offline" }, if chat { OK } else { DIM });
                });
            });
        });
        egui::SidePanel::left("nav").exact_width(196.0).resizable(false).frame(egui::Frame::default().fill(PANEL).inner_margin(Margin::symmetric(12, 16)).stroke(Stroke::new(1.0_f32, LINE))).show(ctx, |ui| {
            for (p, label) in [
                (Page::Dashboard, "Dashboard"),
                (Page::Chat, "Chat"),
                (Page::Console, "Console"),
                (Page::Vm, "Virtual machine"),
                (Page::Settings, "Settings"),
                (Page::Overlays, "Overlays"),
                (Page::Port, "Rust port status"),
            ] {
                let sel = self.page == p;
                let b = egui::Button::new(RichText::new(label).size(14.0).color(if sel { TEXT } else { DIM }))
                    .fill(if sel { CARD_HI } else { Color32::TRANSPARENT })
                    .stroke(if sel { Stroke::new(1.0_f32, LINE) } else { Stroke::NONE })
                    .corner_radius(CornerRadius::same(8))
                    .min_size(Vec2::new(172.0, 36.0));
                let resp = ui.add(b);
                if sel {
                    let r = resp.rect;
                    ui.painter().rect_filled(egui::Rect::from_min_size(r.min + Vec2::new(0.0, 8.0), Vec2::new(3.0, r.height() - 16.0)), CornerRadius::same(2), ACC);
                }
                if resp.clicked() {
                    self.page = p;
                    if p == Page::Vm && now() - self.last_refresh > 5.0 {
                        self.refresh_vm_lists();
                    }
                }
                ui.add_space(2.0);
            }
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                let port = crate::overlay::PORT.load(Ordering::Relaxed);
                ui.label(RichText::new(format!("overlays on :{}", port)).size(11.0).color(DIM));
                ui.label(RichText::new(format!("uptime {}", app.uptime_str())).size(11.0).color(DIM));
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::default().fill(BG).inner_margin(Margin::same(20))).show(ctx, |ui| match self.page {
            Page::Dashboard => self.dashboard(ui),
            Page::Chat => self.chat(ui),
            Page::Console => self.console(ui),
            Page::Vm => self.vm_page(ui),
            Page::Settings => self.settings(ui),
            Page::Overlays => self.overlays(ui),
            Page::Port => self.port(ui),
        });
        self.toasts(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.running.store(false, Ordering::Relaxed);
    }
}

impl Ui {
    fn command_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let resp = ui.add(egui::TextEdit::singleline(&mut self.cmd).hint_text(RichText::new("type a command, e.g. !combo win+r | !wait 1 | !send notepad").color(DIM)).desired_width(ui.available_width() - 90.0).font(FontId::monospace(13.0)));
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.add(egui::Button::new(RichText::new("Run").color(TEXT)).fill(ACC.gamma_multiply(0.35)).min_size(Vec2::new(80.0, 26.0))).clicked() || enter) && !self.cmd.trim().is_empty() {
                let c = std::mem::take(&mut self.cmd);
                self.app.manual_cmd(&c);
                resp.request_focus();
            }
        });
    }

    fn vm_banner(&self, ui: &mut egui::Ui) {
        let v = self.app.vm_status_view();
        let kind = v["kind"].as_str().unwrap_or("");
        let age = v["age"].as_f64().unwrap_or(999.0);
        let text = v["text"].as_str().unwrap_or("");
        let show = !text.is_empty() && ((kind == "busy" && age < 900.0) || ((kind == "ok" || kind == "err") && age < 8.0));
        if !show {
            return;
        }
        let col = match kind {
            "ok" => OK,
            "err" => BAD,
            _ => ACC,
        };
        egui::Frame::default().fill(col.gamma_multiply(0.12)).stroke(Stroke::new(1.0_f32, col.gamma_multiply(0.6))).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
            ui.horizontal(|ui| {
                if kind == "busy" {
                    ui.add(egui::Spinner::new().size(18.0).color(col));
                } else {
                    ui.label(RichText::new(if kind == "ok" { "OK" } else { "FAIL" }).strong().color(col));
                }
                ui.label(RichText::new(text).size(16.0).strong().color(TEXT));
                if let Some(s) = v["sub"].as_str().filter(|s| !s.is_empty()) {
                    ui.label(RichText::new(s).color(DIM));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let t = if kind == "busy" { format!("{:.0}s", v["elapsed"].as_f64().unwrap_or(0.0)) } else { format!("took {:.0}s", v["took"].as_f64().unwrap_or(0.0)) };
                    ui.label(RichText::new(t).monospace().color(DIM));
                });
            });
        });
        ui.add_space(10.0);
    }

    fn dashboard(&mut self, ui: &mut egui::Ui) {
        let app = self.app.clone();
        title(ui, "Dashboard");
        sub(ui, &format!("VM {}  ·  snapshot {}", app.vbox.name(), { let s = app.st.lock().current_snapshot.clone(); if s.is_empty() { "(current)".into() } else { s } }));
        ui.add_space(12.0);
        self.vm_banner(ui);
        ui.horizontal_wrapped(|ui| {
            let ov = app.ov.lock();
            let (viewers, likes) = (ov.viewers.clone(), ov.likes.clone());
            drop(ov);
            stat(ui, "Viewers", &viewers, ACC);
            stat(ui, "Likes", &likes, ACC);
            stat(ui, "Commands run", &app.total_cmds.load(Ordering::Relaxed).to_string(), TEXT);
            stat(ui, "Failed", &app.failed_cmds.load(Ordering::Relaxed).to_string(), if app.failed_cmds.load(Ordering::Relaxed) > 0 { WARN } else { TEXT });
            stat(ui, "Queue", &app.queue.qsize().to_string(), TEXT);
            stat(ui, "Input", if app.vbox.cli_input() { "VBoxManage" } else { "COM" }, DIM);
        });
        ui.add_space(14.0);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("VM CONTROL").size(11.0).color(DIM));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (label, act, col) in [("Start VM", "startvm", OK), ("Revert", "revert", ACC), ("Restart", "restartvm", WARN), ("Shut down", "shutdown", BAD), ("Take snapshot", "makesnapshot", DIM)] {
                    if action_btn(ui, label, col) {
                        app.trigger_command(Action::new(act, "", "[console]"));
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let locked = app.chat_paused.load(Ordering::Relaxed);
                if action_btn(ui, if locked { "Unlock chat" } else { "Lock to mods" }, WARN) {
                    app.chat_paused.store(!locked, Ordering::Relaxed);
                    app.log("[system]", &format!("chat {}.", if locked { "unpaused" } else { "paused" }), "sysmsg");
                }
                let listening = app.listening.load(Ordering::Relaxed);
                if action_btn(ui, if listening { "Stop listening" } else { "Listen to chat" }, ACC) {
                    app.listening.store(!listening, Ordering::Relaxed);
                }
                if action_btn(ui, "Reconnect chat", ACC) {
                    app.force_connect.store(true, Ordering::Relaxed);
                }
                if action_btn(ui, "Clear queue", DIM) {
                    app.clear_commands();
                }
            });
        });
        ui.add_space(12.0);
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                ui.set_min_height(120.0);
                ui.label(RichText::new("RUNNING NOW").size(11.0).color(DIM));
                let cur = app.exec_current.lock().clone();
                ui.label(RichText::new(if cur.is_empty() { "idle".into() } else { cur }).monospace().size(14.0).color(TEXT));
                ui.add_space(8.0);
                ui.label(RichText::new("VOTES").size(11.0).color(DIM));
                let v = app.ov.lock().vote_info.clone();
                if let Some(items) = v["items"].as_array().filter(|a| !a.is_empty()) {
                    for it in items {
                        let have = it["have"].as_i64().unwrap_or(0) as f32;
                        let need = it["need"].as_i64().unwrap_or(1).max(1) as f32;
                        ui.label(RichText::new(format!("{}  {}/{}  ·  {}s left", it["type"].as_str().unwrap_or(""), have, need, it["left"])).color(TEXT));
                        ui.add(egui::ProgressBar::new((have / need).min(1.0)).desired_height(6.0).fill(ACC));
                    }
                } else {
                    ui.label(RichText::new("no active votes").color(DIM));
                }
            });
            card(&mut cols[1], |ui| {
                ui.set_min_height(120.0);
                ui.label(RichText::new("LATEST CHAT").size(11.0).color(DIM));
                let lines: Vec<_> = app.chat_pane.lock().iter().rev().take(6).cloned().collect();
                if lines.is_empty() {
                    ui.label(RichText::new("nothing yet").color(DIM));
                }
                for l in lines.iter().rev() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&l.user).strong().color(name_color(&l.user, l.is_owner, l.is_mod)));
                        ui.label(RichText::new(&l.text).color(TEXT));
                    });
                }
            });
        });
        ui.add_space(12.0);
        self.command_bar(ui);
    }

    fn chat(&mut self, ui: &mut egui::Ui) {
        title(ui, "Chat");
        sub(ui, "Everything viewers and the system said, newest at the bottom.");
        ui.add_space(10.0);
        let h = ui.available_height() - 44.0;
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical().stick_to_bottom(self.chat_follow).auto_shrink([false, false]).max_height(h - 28.0).show(ui, |ui| {
                for l in self.app.chat_pane.lock().iter() {
                    ui.horizontal_wrapped(|ui| {
                        let t = chrono::DateTime::from_timestamp(l.t as i64, 0).map(|d| d.with_timezone(&chrono::Local).format("%H:%M").to_string()).unwrap_or_default();
                        ui.label(RichText::new(t).monospace().size(11.0).color(DIM));
                        let staff_src = l.src != "system" && l.src != "console";
                        if l.is_owner && staff_src {
                            badge(ui, "OWNER", Color32::from_rgb(0xff, 0xd7, 0x00));
                        } else if l.is_mod && staff_src {
                            badge(ui, "MOD", Color32::from_rgb(0x5e, 0x84, 0xf1));
                        }
                        ui.label(RichText::new(&l.user).strong().color(name_color(&l.user, l.is_owner, l.is_mod)));
                        ui.label(RichText::new(&l.text).color(TEXT));
                    });
                }
            });
        });
        ui.add_space(8.0);
        self.command_bar(ui);
    }

    fn console(&mut self, ui: &mut egui::Ui) {
        title(ui, "Console");
        sub(ui, "System messages, warnings and errors.");
        ui.add_space(10.0);
        let h = ui.available_height() - 44.0;
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).max_height(h - 28.0).show(ui, |ui| {
                for l in crate::log::CONSOLE.lock().iter() {
                    ui.label(RichText::new(&l.text).monospace().size(12.0).color(level_color(&l.level, &l.text)));
                }
            });
        });
        ui.add_space(8.0);
        self.command_bar(ui);
    }

    fn vm_page(&mut self, ui: &mut egui::Ui) {
        let app = self.app.clone();
        title(ui, "Virtual machine");
        sub(ui, "VirtualBox backend. VMware arrives in a later Rust stage.");
        ui.add_space(12.0);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("vmgrid").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
                ui.label(RichText::new("VM").color(DIM));
                egui::ComboBox::from_id_salt("vmpick").selected_text(&self.draft.vm_name).width(320.0).show_ui(ui, |ui| {
                    for v in self.vms.clone() {
                        ui.selectable_value(&mut self.draft.vm_name, v.clone(), v);
                    }
                });
                ui.end_row();
                ui.label(RichText::new("VBoxManage").color(DIM));
                ui.add(egui::TextEdit::singleline(&mut self.draft.vbox_path).desired_width(420.0));
                ui.end_row();
                ui.label(RichText::new("State").color(DIM));
                ui.label(RichText::new(if app.vbox.is_running() { "running" } else { "stopped" }).color(TEXT));
                ui.end_row();
                ui.label(RichText::new("Input").color(DIM));
                ui.label(RichText::new(if app.vbox.cli_input() { "VBoxManage keyboard (no mouse)" } else { "COM keyboard + mouse" }).color(TEXT));
                ui.end_row();
            });
            if !self.vm_err.is_empty() {
                ui.label(RichText::new(&self.vm_err).color(WARN));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if action_btn(ui, "Refresh", DIM) {
                    self.refresh_vm_lists();
                }
                if action_btn(ui, "Use this VM", ACC) {
                    self.save_draft();
                    self.snaps = app.vbox.snapshots();
                }
            });
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("SNAPSHOTS").size(11.0).color(DIM));
            ui.add_space(4.0);
            let cur = app.st.lock().current_snapshot.clone();
            if self.snaps.is_empty() {
                ui.label(RichText::new("no snapshots found").color(DIM));
            }
            for s in self.snaps.clone() {
                ui.horizontal(|ui| {
                    let is_cur = s == cur;
                    ui.label(RichText::new(&s).color(if is_cur { ACC } else { TEXT }).strong());
                    if is_cur {
                        badge(ui, "REVERT TARGET", ACC);
                    } else if ui.small_button("set as revert target").clicked() {
                        app.save_snapshot_name(&s);
                        app.log("[system]", &format!("switched to snapshot: {}", s), "sysmsg");
                    }
                });
            }
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                title(ui, "Settings");
                sub(ui, "Uses the same settings.json as the Python version.");
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if action_btn(ui, "Reload", DIM) {
                    self.draft = Draft::load(&self.app);
                }
                if action_btn(ui, "Save", OK) {
                    self.save_draft();
                }
                if now() - self.saved_t < 3.0 {
                    ui.label(RichText::new("saved").color(OK));
                }
            });
        });
        ui.add_space(12.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("STREAM").size(11.0).color(DIM));
                egui::Grid::new("s1").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
                    ui.label("YouTube URL");
                    ui.add(egui::TextEdit::singleline(&mut self.draft.youtube_url).hint_text(RichText::new("https://www.youtube.com/@channel or watch?v=...").color(DIM)).desired_width(460.0));
                    ui.end_row();
                    ui.label("Command prefix");
                    ui.add(egui::TextEdit::singleline(&mut self.draft.prefix).desired_width(60.0));
                    ui.end_row();
                    ui.label("Keyboard layout");
                    egui::ComboBox::from_id_salt("layout").selected_text(&self.draft.layout).show_ui(ui, |ui| {
                        let mut names: Vec<String> = crate::keys::KEYS.layouts.keys().cloned().collect();
                        names.sort();
                        for n in names {
                            ui.selectable_value(&mut self.draft.layout, n.clone(), n);
                        }
                    });
                    ui.end_row();
                });
                ui.checkbox(&mut self.draft.enable_chat, "Listen to chat");
                ui.checkbox(&mut self.draft.strict_live, "Wait until the stream is live before connecting");
                ui.checkbox(&mut self.draft.lan, "Serve overlays on the LAN (restart needed)");
            });
            ui.add_space(10.0);
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("VIEWERS").size(11.0).color(DIM));
                egui::Grid::new("s2").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
                    for (l, v) in [
                        ("Cooldown (s)", &mut self.draft.cooldown),
                        ("Rate limit (per 10s)", &mut self.draft.rate_limit),
                        ("Max text length", &mut self.draft.max_type_len),
                        ("Votes for revert", &mut self.draft.vote_revert),
                        ("Votes for restart", &mut self.draft.vote_restart),
                        ("Vote time (s)", &mut self.draft.vote_time),
                    ] {
                        ui.label(l);
                        ui.add(egui::TextEdit::singleline(v).desired_width(90.0));
                        ui.end_row();
                    }
                });
                ui.checkbox(&mut self.draft.rate_on, "Rate limit viewers");
                ui.checkbox(&mut self.draft.protect_vm, "Protect the VM (block dangerous commands)");
                ui.checkbox(&mut self.draft.allow_shell, "Let viewers use !run / !cmd while protected");
            });
            ui.add_space(10.0);
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("INPUT + VM").size(11.0).color(DIM));
                egui::Grid::new("s3").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
                    ui.label("Typing delay (s)");
                    ui.add(egui::TextEdit::singleline(&mut self.draft.typing_speed).desired_width(90.0));
                    ui.end_row();
                    ui.label("Key delay (s)");
                    ui.add(egui::TextEdit::singleline(&mut self.draft.key_delay).desired_width(90.0));
                    ui.end_row();
                });
                ui.checkbox(&mut self.draft.ultra, "Ultra speed (no delays)");
                ui.checkbox(&mut self.draft.auto_start, "Start the VM when YT2VM opens");
                ui.checkbox(&mut self.draft.starting_scene, "Use the starting scene while the VM boots");
            });
            ui.add_space(12.0);
        });
    }

    fn overlays(&mut self, ui: &mut egui::Ui) {
        title(ui, "Overlays");
        sub(ui, "Add these as OBS browser sources. Same pages and options as the Python version.");
        ui.add_space(12.0);
        let port = crate::overlay::PORT.load(Ordering::Relaxed);
        let items = [
            ("Pulse", "/pulse", "chat overlay - ?glass ?paper ?midnight ?solid ?mono, &right, &accent=4da3ff"),
            ("VM Status", "/vmstatus", "full-screen Reverting! / Reverted Successfully! banner"),
            ("OG Classic", "/ogchat", "the original chat look"),
            ("Debug chat", "/debugchat", "chat with queue and COM state"),
            ("Stats", "/stats", "uptime, commands, viewers"),
            ("Clock", "/clock", "clock"),
            ("OBS (old)", "/obs", "older overlay"),
        ];
        for (name, path, desc) in items {
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(name).strong().color(TEXT));
                        ui.label(RichText::new(desc).size(12.0).color(DIM));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let url = format!("http://127.0.0.1:{}{}", port, path);
                        if ui.button("Copy URL").clicked() {
                            ui.ctx().copy_text(url.clone());
                            self.app.toast("URL copied", "ok");
                        }
                        ui.hyperlink_to(RichText::new(&url).monospace().color(ACC), &url);
                    });
                });
            });
            ui.add_space(6.0);
        }
    }

    fn port(&mut self, ui: &mut egui::Ui) {
        title(ui, "Rust port status");
        sub(ui, "Stage 1 of the move from Python. Keep streaming on the Python version until this list is all done.");
        ui.add_space(12.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for (done, what) in crate::PORT_STATUS {
                ui.horizontal(|ui| {
                    badge(ui, if *done { "DONE" } else { "NEXT" }, if *done { OK } else { DIM });
                    ui.label(RichText::new(*what).color(if *done { TEXT } else { DIM }));
                });
            }
        });
    }

    fn toasts(&mut self, ctx: &egui::Context) {
        let list: Vec<_> = {
            let mut g = self.app.toasts.lock();
            g.retain(|t| now() - t.t < 5.0);
            g.iter().cloned().collect()
        };
        if list.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::new("toasts")).anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0)).show(ctx, |ui| {
            for t in list {
                let col = match t.kind.as_str() {
                    "ok" => OK,
                    "warn" => WARN,
                    "bad" => BAD,
                    _ => ACC,
                };
                egui::Frame::default().fill(CARD_HI).stroke(Stroke::new(1.0_f32, col.gamma_multiply(0.7))).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_max_width(360.0);
                    ui.label(RichText::new(&t.text).color(TEXT));
                });
                ui.add_space(6.0);
            }
        });
    }
}

fn badge(ui: &mut egui::Ui, t: &str, col: Color32) {
    egui::Frame::default().fill(col.gamma_multiply(0.18)).corner_radius(CornerRadius::same(4)).inner_margin(Margin::symmetric(6, 1)).show(ui, |ui| {
        ui.label(RichText::new(t).size(10.0).strong().color(col));
    });
}

fn name_color(name: &str, owner: bool, m: bool) -> Color32 {
    if name == "System" || name == "Announcement" {
        return ACC;
    }
    if name == "Console" {
        return DIM;
    }
    if owner {
        return Color32::from_rgb(0xff, 0xd7, 0x00);
    }
    if m {
        return Color32::from_rgb(0x7f, 0xa6, 0xff);
    }
    let mut h: u32 = 2166136261;
    for b in name.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    let hue = (h % 360) as f32 / 360.0;
    let c = egui::ecolor::Hsva::new(hue, 0.55, 0.95, 1.0);
    Color32::from(c)
}

fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = Color32::from_rgb(0x0a, 0x0c, 0x12);
    v.faint_bg_color = CARD;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.selection.bg_fill = ACC.gamma_multiply(0.5);
    v.hyperlink_color = ACC;
    v.widgets.inactive.bg_fill = CARD_HI;
    v.widgets.inactive.weak_bg_fill = CARD_HI;
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2a, 0x33, 0x46);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0x30, 0x3a, 0x50);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x46, 0x50, 0x66));
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACC.gamma_multiply(0.8));
    v.widgets.inactive.fg_stroke = Stroke::new(1.5_f32, TEXT);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, TEXT);
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, TEXT);
    ctx.set_visuals(v);
    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = Vec2::new(8.0, 6.0);
    s.spacing.button_padding = Vec2::new(10.0, 5.0);
    ctx.set_style(s);
}

pub fn run(app: Arc<App>) {
    let size = std::env::var("YT2VM_WINDOW").ok().and_then(|s| {
        let (w, h) = s.split_once('x')?;
        Some([w.parse().ok()?, h.parse().ok()?])
    });
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(size.unwrap_or([1280.0, 800.0])).with_min_inner_size([1000.0, 640.0]).with_title(format!("YT2VM {} (Rust)", crate::config::VERSION)),
        ..Default::default()
    };
    let page = std::env::var("YT2VM_PAGE").ok();
    let app2 = app.clone();
    let r = eframe::run_native(
        "YT2VM",
        opts,
        Box::new(move |cc| {
            style(&cc.egui_ctx);
            let mut u = Ui::new(app2.clone());
            if let Some(p) = page {
                u.page = match p.as_str() {
                    "chat" => Page::Chat,
                    "console" => Page::Console,
                    "vm" => Page::Vm,
                    "settings" => Page::Settings,
                    "overlays" => Page::Overlays,
                    "port" => Page::Port,
                    _ => Page::Dashboard,
                };
                if u.page == Page::Vm {
                    u.refresh_vm_lists();
                }
            }
            Ok(Box::new(u))
        }),
    );
    if let Err(e) = r {
        crate::log::plog("UI", &format!("window failed: {} - running headless", e));
        while app.running.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(300));
        }
    }
}
