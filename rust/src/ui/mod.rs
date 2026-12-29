mod icons;
mod pages;
pub mod theme;
mod widgets;

use crate::app::App;
use crate::util::now;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Margin, Rect, Sense, Stroke, StrokeKind};
use icons::{draw_icon, page_icon, paint_logo};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use theme::{alpha, mix, t};
use widgets::*;

pub const GROUPS: &[(&str, &str, &str, &[&str])] = &[
    ("MAIN", "Main", "main", &["Dashboard", "VM Config", "Commands", "AI", "Settings", "Updates"]),
    ("CONTROL", "Control", "control", &["Keys", "Mouse", "Macros", "Quick Type", "Win Apps"]),
    ("MACHINE", "Machine", "machine", &["VMS", "Snapshots", "ChangeVM", "Command Power", "OS Voting", "Real PC", "System"]),
    ("STREAM", "Stream", "stream", &["OBS", "Discord", "Overlays", "Media", "Music Queue", "Chat Tools", "Moderation"]),
    ("TOOLS", "Tools", "tools", &["Plugins", "Plugin Market", "Plugin Docs", "Automation", "Event Log", "Replay", "Backup", "Appearance", "Extra Things", "Help", "Diagnostics"]),
];

pub fn blurb(page: &str) -> &'static str {
    match page {
        "Dashboard" => "Live overview of chat, the machine and the stream.",
        "VM Config" => "Pick the backend, the target VM and the snapshot chat reverts to.",
        "Commands" => "Built-in chat commands and your own macros.",
        "AI" => "Let a vision AI watch the VM and play it with chat commands, learning as it goes.",
        "Settings" => "Prefix, layout, timings and how much load chat is allowed to put on the VM.",
        "Keys" => "Send keys, text and combos straight into the VM.",
        "Mouse" => "Move, click and scroll inside the VM.",
        "Macros" => "One-click command sequences.",
        "Quick Type" => "Type whole blocks into the VM and keep reusable snippets.",
        "Win Apps" => "Launch Windows apps inside the VM through Win+R.",
        "VMS" => "Switch between VirtualBox and VMware and set up VNC input.",
        "Snapshots" => "Create, restore and delete snapshots for the active VM.",
        "OS Voting" => "Let chat vote on which OS runs next.",
        "Real PC" => "Route chat input to a physical machine through the Pico.",
        "System" => "Live internals and the recovery buttons.",
        "Updates" => "How often YT2VM looks for a new version on GitHub, and what it does when it finds one.",
        "OBS" => "Scenes, media playback, the relay and overlay flashes.",
        "Overlays" => "Browser sources for OBS, served from this app.",
        "Media" => "Music queue controls and VM volume.",
        "Music Queue" => "What is playing and what is up next.",
        "Chat Tools" => "Announcements, flashes and test messages.",
        "Moderation" => "Blacklist viewers and manage votes.",
        "Discord" => "Run the same chat-plays commands from a Discord server, alongside or instead of YouTube.",
        "Automation" => "Commands that run on a timer.",
        "Event Log" => "Mod actions, votes, music and the raw chat log.",
        "Replay" => "Re-play recorded chat to the overlays with the original timing.",
        "Backup" => "Export logs and back up your configuration.",
        "Appearance" => "Theme, accent colour and text size.",
        "Extra Things" => "Run extra instances for multi-streaming.",
        "Help" => "Every chat command and who can use it.",
        "Diagnostics" => "Dependency, backend and recovery checks in one report.",
        "Plugins" => "Enable, reload and configure installed plugins.",
        "Plugin Market" => "Browse and install plugins from the market.",
        "Plugin Docs" => "How to use, write and release plugins - built into the app.",
        "ChangeVM" => "Which VMs !changevm can switch to, and the snapshot each one reverts to.",
        "Command Power" => "Who can run the big VM commands, and how often.",
        _ => "",
    }
}

pub fn group_of(page: &str) -> (&'static str, &'static str) {
    for (k, title, _, pages) in GROUPS {
        if pages.contains(&page) {
            return (k, title);
        }
    }
    ("MAIN", "Main")
}

#[derive(Clone)]
struct PalItem {
    title: String,
    hint: String,
    icon: &'static str,
    action: PalAction,
}

#[derive(Clone)]
enum PalAction {
    Page(String),
    Cmd(&'static str, &'static str),
    Fn(&'static str),
}

pub struct Ui {
    pub(crate) app: Arc<App>,
    pub(crate) page: String,
    group_last: HashMap<&'static str, String>,
    palette: bool,
    pal_q: String,
    pal_sel: usize,
    pal_focus: bool,
    pub(crate) chat_hidden: bool,
    pub(crate) chat_follow: bool,
    pub(crate) chat_cleared_at: f64,
    pub(crate) console_filter: String,
    pub(crate) console_cleared: usize,
    pub(crate) stream_url: String,
    pub(crate) cmd: String,
    pub(crate) cmd_hist: Vec<String>,
    pub(crate) hist_idx: Option<usize>,
    pub(crate) focus_cmd: bool,
    pub(crate) f: pages::Forms,
    pub(crate) vms: Vec<String>,
    pub(crate) snaps: Vec<String>,
    pub(crate) vm_err: String,
    pub(crate) last_lists: f64,
    pub(crate) hist_viewers: VecDeque<f32>,
    pub(crate) hist_queue: VecDeque<f32>,
    pub(crate) hist_cpm: VecDeque<f32>,
    cmd_marks: VecDeque<(f64, u64)>,
    last_sample: f64,
    theme_sig: String,
    caret_t: f64,
}

pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).creation_flags(0x0800_0000).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

impl Ui {
    fn new(app: Arc<App>) -> Ui {
        let (url, hidden) = {
            let c = app.cfg.lock();
            (c.str("youtube_url", ""), c.bool("ui_chat_hidden", false))
        };
        let f = pages::Forms::load(&app);
        Ui {
            app,
            page: "Dashboard".into(),
            group_last: HashMap::new(),
            palette: false,
            pal_q: String::new(),
            pal_sel: 0,
            pal_focus: false,
            chat_hidden: hidden,
            chat_follow: true,
            chat_cleared_at: 0.0,
            console_filter: "all".into(),
            console_cleared: 0,
            stream_url: url,
            cmd: String::new(),
            cmd_hist: Vec::new(),
            hist_idx: None,
            focus_cmd: false,
            f,
            vms: vec![],
            snaps: vec![],
            vm_err: String::new(),
            last_lists: 0.0,
            hist_viewers: VecDeque::new(),
            hist_queue: VecDeque::new(),
            hist_cpm: VecDeque::new(),
            cmd_marks: VecDeque::new(),
            last_sample: 0.0,
            theme_sig: String::new(),
            caret_t: now(),
        }
    }

    pub(crate) fn go(&mut self, page: &str) {
        let (g, _) = group_of(page);
        self.group_last.insert(g, page.to_string());
        self.page = page.to_string();
        if (page == "VM Config" || page == "Snapshots" || page == "Dashboard") && now() - self.last_lists > 8.0 {
            self.refresh_lists();
        }
    }

    pub(crate) fn refresh_lists(&mut self) {
        self.last_lists = now();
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

    fn sample(&mut self) {
        if now() - self.last_sample < 1.0 {
            return;
        }
        self.last_sample = now();
        let v = self.app.ov.lock().viewers.parse::<f32>().unwrap_or(0.0);
        let q = self.app.queue.qsize() as f32;
        let total = self.app.total_cmds.load(Ordering::Relaxed);
        self.cmd_marks.push_back((now(), total));
        while self.cmd_marks.front().map(|(t0, _)| now() - t0 > 60.0).unwrap_or(false) {
            self.cmd_marks.pop_front();
        }
        let cpm = self.cmd_marks.front().map(|(_, c)| (total - c) as f32).unwrap_or(0.0);
        for (h, x) in [(&mut self.hist_viewers, v), (&mut self.hist_queue, q), (&mut self.hist_cpm, cpm)] {
            h.push_back(x);
            while h.len() > 150 {
                h.pop_front();
            }
        }
    }

    pub(crate) fn cpm(&self) -> f32 {
        self.hist_cpm.back().copied().unwrap_or(0.0)
    }

    fn sync_theme(&mut self, ctx: &egui::Context) {
        let (key, acc, delta) = {
            let c = self.app.cfg.lock();
            (c.str("ui_theme", "original"), c.str("accent_color", ""), c.i64("ui_text_size", 0))
        };
        let sig = format!("{}|{}|{}", key, acc, delta);
        if sig != self.theme_sig {
            self.theme_sig = sig;
            theme::apply(&key, if acc.is_empty() { None } else { Some(&acc) }, delta);
            theme::visuals(ctx);
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (k, tab, l, j, esc, shift) = ctx.input(|i| {
            let c = i.modifiers.command || i.modifiers.ctrl;
            (c && i.key_pressed(egui::Key::K), c && i.key_pressed(egui::Key::Tab), c && i.key_pressed(egui::Key::L), c && i.key_pressed(egui::Key::J), i.key_pressed(egui::Key::Escape), i.modifiers.shift)
        });
        if k {
            self.palette = !self.palette;
            self.pal_q.clear();
            self.pal_sel = 0;
            self.pal_focus = true;
        }
        if esc && self.palette {
            self.palette = false;
        }
        if tab {
            let all: Vec<&str> = GROUPS.iter().flat_map(|g| g.3.iter().copied()).collect();
            let i = all.iter().position(|p| *p == self.page).unwrap_or(0);
            let n = all.len();
            let next = if shift { (i + n - 1) % n } else { (i + 1) % n };
            self.go(all[next]);
        }
        if l {
            self.go("Dashboard");
            self.focus_cmd = true;
        }
        if j {
            self.set_chat_hidden(!self.chat_hidden);
        }
    }

    pub(crate) fn set_chat_hidden(&mut self, v: bool) {
        self.chat_hidden = v;
        self.app.cfg.lock().set("ui_chat_hidden", serde_json::json!(v));
        self.app.save_settings();
    }

    fn rail(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let full = ui.max_rect();
        let p = ui.painter().clone();
        p.rect_filled(full, CornerRadius::ZERO, t.side);
        p.line_segment([pos2(full.max.x - 0.5, full.min.y), pos2(full.max.x - 0.5, full.max.y)], Stroke::new(1.0_f32, t.line));
        let logo = Rect::from_min_size(pos2(full.center().x - 20.0, full.min.y + 12.0), vec2(40.0, 40.0));
        let blink = ((now() - self.caret_t) * 1.1).sin() * 0.5 + 0.5;
        paint_logo(&p, logo, if blink > 0.25 { 1.0 } else { 0.25 });
        let lr = ui.interact(logo, ui.id().with("logo"), Sense::click());
        if lr.clicked() {
            self.go("Dashboard");
        }
        let (cur_g, _) = group_of(&self.page);
        let mut y = full.min.y + 72.0;
        for (key, title, icon, pages) in GROUPS {
            let r = Rect::from_min_size(pos2(full.center().x - 20.0, y), vec2(40.0, 40.0));
            let resp = ui.interact(r, ui.id().with(("rail", *key)), Sense::click());
            let sel = cur_g == *key;
            let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
            if sel {
                p.rect_filled(r, CornerRadius::same(10), mix(t.side, t.accent, 0.2));
                p.rect_filled(Rect::from_min_size(pos2(full.min.x, r.min.y + 9.0), vec2(3.0, 22.0)), CornerRadius::same(2), t.accent);
            } else if hov > 0.0 {
                p.rect_filled(r, CornerRadius::same(10), alpha(t.hi, 0.05 * hov));
            }
            let col = if sel { t.accent } else { mix(t.muted, t.hi, hov * 0.6) };
            draw_icon(&p, icon, r.shrink(10.5), col, 1.6, if sel { mix(t.side, t.accent, 0.2) } else { t.side });
            if resp.clicked() {
                let target = self.group_last.get(key).cloned().unwrap_or_else(|| pages[0].to_string());
                self.go(&target);
            }
            resp.on_hover_text_at_pointer(format!("{}  ·  {} pages", title, pages.len()));
            y += 48.0;
        }
        let mut yb = full.max.y - 56.0;
        for (icon, tip) in [("help", "Help"), (if t.dark { "sun" } else { "moon" }, "Light / dark")] {
            let r = Rect::from_min_size(pos2(full.center().x - 18.0, yb), vec2(36.0, 36.0));
            let resp = ui.interact(r, ui.id().with(("railb", icon)), Sense::click());
            if resp.hovered() {
                p.rect_filled(r, CornerRadius::same(9), alpha(t.hi, 0.06));
            }
            draw_icon(&p, icon, r.shrink(9.0), if resp.hovered() { t.hi } else { t.muted }, 1.6, t.side);
            if resp.clicked() {
                if icon == "help" {
                    self.go("Help");
                } else {
                    let cur = self.app.cfg.lock().str("ui_theme", "original");
                    let next = match cur.as_str() {
                        "original" => "light",
                        "light" => "original",
                        "daylight" => "better",
                        _ if t.dark => "light",
                        _ => "original",
                    };
                    self.app.cfg.lock().set("ui_theme", serde_json::json!(next));
                    self.app.save_settings();
                }
            }
            resp.on_hover_text_at_pointer(tip);
            yb -= 44.0;
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let full = ui.max_rect();
        let p = ui.painter().clone();
        p.rect_filled(full, CornerRadius::ZERO, t.side);
        p.line_segment([pos2(full.max.x - 0.5, full.min.y), pos2(full.max.x - 0.5, full.max.y)], Stroke::new(1.0_f32, t.line));
        let x = full.min.x + 14.0;
        let w = full.width() - 28.0;
        let name = self.app.cfg.lock().str("app_name", "YT2VM");
        p.text(pos2(x + 8.0, full.min.y + 22.0), Align2::LEFT_TOP, &name, theme::display(16.5), t.hi);
        p.text(pos2(x + 8.0, full.min.y + 50.0), Align2::LEFT_TOP, format!("Control desk  {}", crate::config::VERSION), theme::ui(8.4), t.muted);
        let sr = Rect::from_min_size(pos2(x, full.min.y + 79.0), vec2(w, 38.0));
        let sresp = ui.interact(sr, ui.id().with("search"), Sense::click());
        p.rect_filled(sr, CornerRadius::same(9), t.input);
        p.rect_stroke(sr, CornerRadius::same(9), Stroke::new(1.0_f32, if sresp.hovered() { mix(t.line, t.accent, 0.5) } else { t.line }), StrokeKind::Inside);
        draw_icon(&p, "search", Rect::from_min_size(pos2(sr.min.x + 12.0, sr.center().y - 7.0), vec2(14.0, 14.0)), t.muted, 1.5, t.input);
        p.text(pos2(sr.min.x + 35.0, sr.center().y), Align2::LEFT_CENTER, "Search or jump to...", theme::ui(9.6), t.muted);
        let kr = Rect::from_min_size(pos2(sr.max.x - 54.0, sr.center().y - 10.0), vec2(46.0, 20.0));
        p.rect_filled(kr, CornerRadius::same(5), t.raised);
        p.text(kr.center(), Align2::CENTER_CENTER, "Ctrl K", theme::mono(8.0), t.muted);
        if sresp.clicked() {
            self.palette = true;
            self.pal_q.clear();
            self.pal_sel = 0;
            self.pal_focus = true;
        }
        let (gk, gt) = group_of(&self.page);
        let pages = GROUPS.iter().find(|g| g.0 == gk).map(|g| g.3).unwrap_or(&[]);
        let gy = full.min.y + 134.0;
        p.text(pos2(x + 8.0, gy + 11.0), Align2::LEFT_CENTER, gt, theme::semi(11.6), t.hi);
        p.text(pos2(sr.max.x - 6.0, gy + 11.0), Align2::RIGHT_CENTER, format!("{} pages", pages.len()), theme::ui(8.2), t.faint);
        let mut y = gy + 30.0;
        for pg in pages {
            let r = Rect::from_min_size(pos2(x - 2.0, y), vec2(w + 4.0, 34.0));
            let resp = ui.interact(r, ui.id().with(("nav", *pg)), Sense::click());
            let sel = self.page == *pg;
            let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.1);
            if sel {
                p.rect_filled(r, CornerRadius::same(8), mix(t.side, t.accent, if t.dark { 0.16 } else { 0.14 }));
                p.rect_filled(Rect::from_min_size(pos2(r.min.x, r.min.y + 8.0), vec2(3.0, 18.0)), CornerRadius::same(2), t.accent);
            } else if hov > 0.0 {
                p.rect_filled(r, CornerRadius::same(8), alpha(t.hi, 0.045 * hov));
            }
            let icol = if sel { t.accent } else { mix(t.muted, t.hi, hov * 0.5) };
            draw_icon(&p, page_icon(pg), Rect::from_min_size(pos2(r.min.x + 12.0, r.center().y - 8.0), vec2(16.0, 16.0)), icol, 1.45, t.side);
            p.text(pos2(r.min.x + 38.0, r.center().y), Align2::LEFT_CENTER, *pg, if sel { theme::semi(10.0) } else { theme::ui(10.0) }, if sel { t.hi } else { mix(t.text, t.hi, hov * 0.6) });
            if resp.clicked() {
                self.go(pg);
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            y += 37.0;
        }
        let er = Rect::from_min_size(pos2(x, full.max.y - 92.0), vec2(w, 80.0));
        p.rect_filled(er, CornerRadius::same(10), t.card);
        p.rect_stroke(er, CornerRadius::same(10), Stroke::new(1.0_f32, t.line), StrokeKind::Inside);
        let cur = self.app.exec_current.lock().clone();
        let busy = !cur.is_empty();
        let maint = self.app.vm_maintenance.load(Ordering::Relaxed);
        let dcol = if maint { t.warn } else if busy { t.ok } else { t.faint };
        p.circle_filled(pos2(er.min.x + 16.0, er.min.y + 19.0), 3.0, dcol);
        p.text(pos2(er.min.x + 27.0, er.min.y + 19.0), Align2::LEFT_CENTER, if maint { "VM maintenance" } else if busy { "Executing" } else { "Executor idle" }, theme::semi(8.4), t.hi);
        let line = if busy { crate::util::truncate_chars(&cur, 26) } else { "Nothing running".into() };
        p.text(pos2(er.min.x + 12.0, er.min.y + 38.0), Align2::LEFT_CENTER, line, theme::mono(8.6), if busy { t.text } else { t.faint });
        let q = self.app.queue.qsize();
        let bar = Rect::from_min_size(pos2(er.min.x + 12.0, er.min.y + 52.0), vec2(er.width() - 24.0, 3.0));
        p.rect_filled(bar, CornerRadius::same(2), t.raised);
        let fill = if busy { ((now() * 1.6).sin() as f32 * 0.5 + 0.5) * 0.6 + 0.2 } else { (q as f32 / 20.0).min(1.0) };
        if fill > 0.0 {
            p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * fill, 3.0)), CornerRadius::same(2), if busy { t.accent } else { t.info });
        }
        p.text(pos2(er.min.x + 12.0, er.min.y + 66.0), Align2::LEFT_CENTER, format!("Queue {}", q), theme::ui(8.2), t.faint);
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let full = ui.max_rect();
        let p = ui.painter().clone();
        p.line_segment([pos2(full.min.x, full.max.y - 0.5), pos2(full.max.x, full.max.y - 0.5)], Stroke::new(1.0_f32, t.line));
        let (gk, _) = group_of(&self.page);
        let x = full.min.x + 32.0;
        p.text(pos2(x, full.min.y + 16.0), Align2::LEFT_TOP, gk, theme::bold(7.6), t.accent);
        p.text(pos2(x, full.min.y + 30.0), Align2::LEFT_TOP, &self.page, theme::display(19.5), t.hi);
        p.text(pos2(x, full.min.y + 69.0), Align2::LEFT_TOP, blurb(&self.page), theme::ui(9.6), t.text);
        let rect = Rect::from_min_max(pos2(full.min.x + 360.0, full.min.y + 24.0), pos2(full.max.x - 26.0, full.min.y + 56.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::right_to_left(egui::Align::Center)));
        child.spacing_mut().item_spacing.x = 8.0;
        let ov = self.app.ov.lock();
        let viewers = ov.viewers.clone();
        drop(ov);
        pill(&mut child, &format!("{} viewers", viewers), None);
        pill(&mut child, &format!("Queue {}", self.app.queue.qsize()), None);
        pill(&mut child, "OBS offline", Some(t.faint));
        let up = self.app.vbox.is_running();
        let maint = self.app.vm_maintenance.load(Ordering::Relaxed);
        pill(&mut child, if maint { "VM busy" } else if up { "VM running" } else { "VM stopped" }, Some(if maint { t.warn } else if up { t.ok } else { t.faint }));
        let live = self.app.chat_connected.load(Ordering::Relaxed);
        pill(&mut child, if live { "ON AIR" } else { "OFF AIR" }, Some(if live { t.bad } else { t.faint }));
        if self.app.chat_paused.load(Ordering::Relaxed) {
            pill(&mut child, "Mods only", Some(t.warn));
        }
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let full = ui.max_rect();
        let p = ui.painter().clone();
        p.rect_filled(full, CornerRadius::ZERO, t.side);
        p.line_segment([pos2(full.min.x, full.min.y + 0.5), pos2(full.max.x, full.min.y + 0.5)], Stroke::new(1.0_f32, t.line));
        let cy = full.center().y;
        let mut x = full.min.x + 16.0;
        let left = format!("VirtualBox  /  {}", self.app.vbox.name());
        let g = p.layout_no_wrap(left, theme::semi(8.2), t.text);
        let gw = g.size().x;
        p.galley(pos2(x, cy - g.size().y / 2.0), g, t.text);
        x += gw + 18.0;
        for (k, v) in [("Ctrl K", "palette"), ("Ctrl Tab", "next page"), ("Ctrl L", "console"), ("Ctrl J", "chat")] {
            let g1 = p.layout_no_wrap(k.into(), theme::semi(8.0), t.muted);
            let w1 = g1.size().x;
            p.galley(pos2(x, cy - g1.size().y / 2.0), g1, t.muted);
            let g2 = p.layout_no_wrap(v.into(), theme::ui(8.0), t.faint);
            let w2 = g2.size().x;
            p.galley(pos2(x + w1 + 5.0, cy - g2.size().y / 2.0), g2, t.faint);
            x += w1 + w2 + 20.0;
        }
        let hide = if self.chat_hidden { "Show chat" } else { "Hide chat" };
        let hg = p.layout_no_wrap(hide.into(), theme::bold(8.4), Color32::PLACEHOLDER);
        let hr = Rect::from_min_size(pos2(full.max.x - 16.0 - hg.size().x, cy - 9.0), vec2(hg.size().x, 18.0));
        let hresp = ui.interact(hr, ui.id().with("hidechat"), Sense::click());
        p.galley(pos2(hr.min.x, cy - hg.size().y / 2.0), hg, if hresp.hovered() { mix(t.accent, t.hi, 0.3) } else { t.accent });
        if hresp.clicked() {
            self.set_chat_hidden(!self.chat_hidden);
        }
        let s = (now() - self.app.start_time) as i64;
        p.text(pos2(hr.min.x - 26.0, cy), Align2::RIGHT_CENTER, format!("Up {}h {:02}m", s / 3600, (s % 3600) / 60), theme::semi(8.2), t.text);
    }

    fn chat_pane(&mut self, ui: &mut egui::Ui) {
        let t = t();
        let full = ui.max_rect();
        let p = ui.painter().clone();
        p.rect_filled(full, CornerRadius::ZERO, t.panel);
        p.line_segment([pos2(full.min.x + 0.5, full.min.y), pos2(full.min.x + 0.5, full.max.y)], Stroke::new(1.0_f32, t.line));
        let lines: Vec<crate::app::ChatLine> = self.app.chat_pane.lock().iter().filter(|l| l.t > self.chat_cleared_at).cloned().collect();
        let viewers: usize = lines.iter().filter(|l| l.src == "youtube" || l.src == "discord").count();
        p.text(pos2(full.min.x + 18.0, full.min.y + 20.0), Align2::LEFT_TOP, "Live chat", theme::display(13.0), t.hi);
        p.text(pos2(full.min.x + 18.0, full.min.y + 46.0), Align2::LEFT_TOP, if viewers == 0 { "No messages yet".to_string() } else { format!("{} messages", viewers) }, theme::ui(8.6), t.muted);
        let live = self.app.chat_connected.load(Ordering::Relaxed);
        let st = if live { "live" } else { "offline" };
        let sg = p.layout_no_wrap(st.into(), theme::semi(7.8), t.muted);
        let sr = Rect::from_min_size(pos2(full.max.x - 30.0 - sg.size().x, full.min.y + 21.0), vec2(sg.size().x + 22.0, 20.0));
        p.rect_stroke(sr, CornerRadius::same(10), Stroke::new(1.0_f32, t.line), StrokeKind::Inside);
        p.circle_filled(pos2(sr.min.x + 9.0, sr.center().y), 2.6, if live { t.ok } else { t.faint });
        p.galley(pos2(sr.min.x + 15.0, sr.center().y - sg.size().y / 2.0), sg, t.muted);
        p.line_segment([pos2(full.min.x, full.min.y + 72.0), pos2(full.max.x, full.min.y + 72.0)], Stroke::new(1.0_f32, t.line));
        let body = Rect::from_min_max(pos2(full.min.x + 1.0, full.min.y + 73.0), pos2(full.max.x, full.max.y - 56.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(vec2(12.0, 8.0))));
        if lines.is_empty() {
            empty_state(&mut child, "chat", "Waiting for chat", "Viewer messages show up here as soon as the chat bot is connected.", body.height() - 20.0);
        } else {
            egui::ScrollArea::vertical().id_salt("chatpane").stick_to_bottom(self.chat_follow).auto_shrink([false, false]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let mut prev: Option<String> = None;
                for l in lines.iter().skip(lines.len().saturating_sub(300)) {
                    let sys = l.src == "system" || l.src == "console";
                    if sys {
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (r, _) = ui.allocate_exact_size(vec2(6.0, 14.0), Sense::hover());
                            let low = l.text.to_lowercase();
                            let c = if low.contains("[error") { t.bad } else if low.contains("[warn") || low.contains("[ban]") { t.warn } else if low.contains("[vote]") { t.violet } else { t.accent };
                            ui.painter().circle_filled(r.center(), 2.5, c);
                            ui.label(egui::RichText::new(&l.user).font(theme::semi(8.4)).color(c));
                            ui.add(egui::Label::new(egui::RichText::new(&l.text).font(theme::ui(8.8)).color(t.muted)).wrap());
                        });
                        prev = None;
                        continue;
                    }
                    let same = prev.as_deref() == Some(l.user.as_str());
                    if !same {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let (r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                            let nc = if l.is_owner { Color32::from_rgb(0xFF, 0xD7, 0x00) } else { theme::name_color(&l.user) };
                            ui.painter().circle_filled(r.center(), 13.0, mix(t.panel, nc, 0.28));
                            ui.painter().circle_stroke(r.center(), 13.0, Stroke::new(1.0_f32, mix(t.panel, nc, 0.6)));
                            let ini: String = l.user.trim_start_matches(['@', '_']).chars().take(2).collect::<String>().to_uppercase();
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, ini, theme::bold(7.6), mix(nc, Color32::WHITE, 0.2));
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    ui.label(egui::RichText::new(&l.user).font(theme::semi(9.2)).color(nc));
                                    if l.is_owner {
                                        badge(ui, "OWNER", Color32::from_rgb(0xFF, 0xD7, 0x00));
                                    } else if l.is_mod {
                                        badge(ui, "MOD", t.info);
                                    }
                                    badge(ui, if l.src == "discord" { "DC" } else { "YT" }, if l.src == "discord" { Color32::from_rgb(0x8C, 0x94, 0xFF) } else { Color32::from_rgb(0xFF, 0x5C, 0x5C) });
                                    let ts = chrono::DateTime::from_timestamp(l.t as i64, 0).map(|d| d.with_timezone(&chrono::Local).format("%H:%M").to_string()).unwrap_or_default();
                                    ui.label(egui::RichText::new(ts).font(theme::ui(7.8)).color(t.faint));
                                });
                                msg_text(ui, &l.text);
                            });
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.add_space(34.0);
                            msg_text(ui, &l.text);
                        });
                    }
                    prev = Some(l.user.clone());
                }
            });
        }
        let fr = Rect::from_min_max(pos2(full.min.x + 14.0, full.max.y - 50.0), pos2(full.max.x - 14.0, full.max.y - 10.0));
        let mut fu = ui.new_child(egui::UiBuilder::new().max_rect(fr).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let mut follow = self.chat_follow;
        if toggle(&mut fu, &mut follow, "Follow new messages").changed() {
            self.chat_follow = follow;
        }
        fu.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if button(ui, "Clear", Tone::Neutral, Size::Sm, None).clicked() {
                self.chat_cleared_at = now();
            }
        });
    }

    fn toasts(&mut self, ctx: &egui::Context, area: Rect) {
        let t = t();
        let list: Vec<crate::app::Toast> = {
            let mut g = self.app.toasts.lock();
            g.retain(|x| now() - x.t < 6.0);
            g.iter().cloned().collect()
        };
        if list.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::new("toasts")).order(egui::Order::Foreground).fixed_pos(pos2(area.max.x - 378.0, area.min.y + 10.0)).show(ctx, |ui| {
            for x in list.iter().rev().take(4) {
                let (label, col) = match x.kind.as_str() {
                    "ok" => ("Done", t.ok),
                    "bad" => ("Error", t.bad),
                    "warn" => ("Warning", t.warn),
                    _ => ("Info", t.info),
                };
                let age = ((now() - x.t) / 6.0) as f32;
                let slide = ((now() - x.t) as f32 / 0.22).min(1.0);
                let (rect, resp) = ui.allocate_exact_size(vec2(360.0, 70.0), Sense::click());
                let rect = rect.translate(vec2((1.0 - slide) * 30.0, 0.0));
                let p = ui.painter();
                p.rect_filled(rect.translate(vec2(0.0, 6.0)).expand(2.0), CornerRadius::same(12), alpha(Color32::BLACK, 0.25 * slide));
                p.rect_filled(rect, CornerRadius::same(10), mix(t.raised, t.card, 0.4));
                p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, mix(t.line, col, 0.5)), StrokeKind::Inside);
                p.rect_filled(Rect::from_min_size(rect.min, vec2(3.0, rect.height())), CornerRadius { nw: 10, sw: 10, ne: 0, se: 0 }, col);
                p.text(pos2(rect.min.x + 18.0, rect.min.y + 16.0), Align2::LEFT_CENTER, label, theme::bold(7.8), col);
                let g = p.layout(x.text.clone(), theme::semi(9.4), t.hi, 320.0);
                p.galley(pos2(rect.min.x + 18.0, rect.min.y + 30.0), g, t.hi);
                let bw = (rect.width() - 6.0) * (1.0 - age).max(0.0);
                p.rect_filled(Rect::from_min_size(pos2(rect.min.x + 3.0, rect.max.y - 2.5), vec2(bw, 2.5)), CornerRadius::same(1), col);
                if resp.clicked() {
                    let tt = x.t;
                    self.app.toasts.lock().retain(|y| y.t != tt);
                }
                ui.add_space(8.0);
            }
        });
    }

    fn pal_items(&self) -> Vec<PalItem> {
        let mut v = Vec::new();
        for (_, gt, _, pages) in GROUPS {
            for pg in *pages {
                v.push(PalItem { title: pg.to_string(), hint: format!("Page  /  {}", gt), icon: page_icon(pg), action: PalAction::Page(pg.to_string()) });
            }
        }
        for (title, hint, icon, a) in [
            ("Start VM", "Machine", "play", PalAction::Cmd("startvm", "")),
            ("Shut down VM", "Machine", "power", PalAction::Cmd("shutdown", "")),
            ("Restart VM", "Machine", "refresh", PalAction::Cmd("restartvm", "")),
            ("Revert to snapshot", "Machine", "undo", PalAction::Cmd("revert", "")),
            ("Take a quick snapshot", "Machine", "camera", PalAction::Cmd("makesnapshot", "")),
            ("Lock commands to mods", "Chat", "lock", PalAction::Fn("lock")),
            ("Open commands to everyone", "Chat", "chat", PalAction::Fn("unlock")),
            ("Reconnect chat", "Chat", "refresh", PalAction::Fn("reconnect")),
            ("Clear command queue", "Machine", "trash", PalAction::Fn("purge")),
            ("Toggle the chat panel", "View", "chat", PalAction::Fn("chatpanel")),
            ("Light / dark", "View", "sun", PalAction::Fn("theme")),
        ] {
            v.push(PalItem { title: title.into(), hint: hint.into(), icon, action: a });
        }
        let q = self.pal_q.trim().to_lowercase();
        if q.is_empty() {
            return v;
        }
        v.into_iter().filter(|i| i.title.to_lowercase().contains(&q) || i.hint.to_lowercase().contains(&q)).collect()
    }

    fn run_pal(&mut self, it: PalItem) {
        self.palette = false;
        match it.action {
            PalAction::Page(p) => self.go(&p),
            PalAction::Cmd(c, a) => self.app.trigger_command(crate::queue::Action::new(c, a, "[console]")),
            PalAction::Fn(f) => match f {
                "lock" => {
                    self.app.chat_paused.store(true, Ordering::Relaxed);
                    self.app.log("[system]", "commands locked - mods only.", "sysmsg");
                }
                "unlock" => {
                    self.app.chat_paused.store(false, Ordering::Relaxed);
                    self.app.log("[system]", "commands open to everyone again.", "sysmsg");
                }
                "reconnect" => self.app.force_connect.store(true, Ordering::Relaxed),
                "purge" => self.app.clear_commands(),
                "chatpanel" => self.set_chat_hidden(!self.chat_hidden),
                "theme" => {
                    let dark = t().dark;
                    self.app.cfg.lock().set("ui_theme", serde_json::json!(if dark { "light" } else { "original" }));
                    self.app.save_settings();
                }
                _ => {}
            },
        }
    }

    fn palette_ui(&mut self, ctx: &egui::Context) {
        if !self.palette {
            return;
        }
        let t = t();
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("pal_dim")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(r, CornerRadius::ZERO, alpha(Color32::BLACK, 0.45));
            if resp.clicked() {
                self.palette = false;
            }
        });
        let items = self.pal_items();
        let (up, down, enter) = ctx.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::Enter)));
        if down {
            self.pal_sel = (self.pal_sel + 1).min(items.len().saturating_sub(1));
        }
        if up {
            self.pal_sel = self.pal_sel.saturating_sub(1);
        }
        if enter {
            if let Some(it) = items.get(self.pal_sel).cloned() {
                self.run_pal(it);
                return;
            }
        }
        let w = 580.0;
        let mut run: Option<PalItem> = None;
        egui::Area::new(egui::Id::new("pal")).order(egui::Order::Tooltip).fixed_pos(pos2(screen.center().x - w / 2.0, screen.min.y + 110.0)).show(ctx, |ui| {
            egui::Frame::default().fill(t.panel).stroke(Stroke::new(1.0_f32, t.line)).corner_radius(CornerRadius::same(14)).inner_margin(Margin::same(12)).shadow(egui::epaint::Shadow { offset: [0, 16], blur: 40, spread: 0, color: alpha(Color32::BLACK, 0.5) }).show(ui, |ui| {
                ui.set_width(w - 24.0);
                let before = self.pal_q.clone();
                let r = input(ui, &mut self.pal_q, "Type a page or an action...", false, w - 24.0);
                if self.pal_focus {
                    r.request_focus();
                    self.pal_focus = false;
                }
                if self.pal_q != before {
                    self.pal_sel = 0;
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                    for (i, it) in items.iter().enumerate() {
                        let (rect, resp) = ui.allocate_exact_size(vec2(w - 24.0, 38.0), Sense::click());
                        let sel = i == self.pal_sel;
                        if sel || resp.hovered() {
                            ui.painter().rect_filled(rect, CornerRadius::same(8), if sel { mix(t.panel, t.accent, 0.14) } else { alpha(t.hi, 0.04) });
                        }
                        draw_icon(ui.painter(), it.icon, Rect::from_min_size(pos2(rect.min.x + 12.0, rect.center().y - 8.0), vec2(16.0, 16.0)), if sel { t.accent } else { t.muted }, 1.45, t.panel);
                        ui.painter().text(pos2(rect.min.x + 40.0, rect.center().y), Align2::LEFT_CENTER, &it.title, theme::semi(9.8), t.hi);
                        ui.painter().text(pos2(rect.max.x - 12.0, rect.center().y), Align2::RIGHT_CENTER, &it.hint, theme::ui(8.4), t.faint);
                        if sel && (up || down) {
                            resp.scroll_to_me(None);
                        }
                        if resp.clicked() {
                            run = Some(it.clone());
                        }
                    }
                    if items.is_empty() {
                        ui.label(egui::RichText::new("Nothing matches").font(theme::ui(9.4)).color(t.muted));
                    }
                });
            });
        });
        if let Some(it) = run {
            self.run_pal(it);
        }
    }
}

pub fn msg_text(ui: &mut egui::Ui, text: &str) {
    let t = t();
    let pfx = "!";
    if text.trim_start().starts_with(pfx) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for seg in text.split('|') {
                let s = seg.trim();
                if s.is_empty() {
                    continue;
                }
                let (c, rest) = match s.find(char::is_whitespace) {
                    Some(i) => (&s[..i], s[i..].trim()),
                    None => (s, ""),
                };
                egui::Frame::default().fill(mix(t.panel, t.accent, 0.14)).corner_radius(CornerRadius::same(5)).inner_margin(Margin::symmetric(6, 2)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(egui::RichText::new(c).font(theme::mono_bold(8.6)).color(t.accent));
                        if !rest.is_empty() {
                            ui.label(egui::RichText::new(crate::util::truncate_chars(rest, 60)).font(theme::mono(8.6)).color(t.hi));
                        }
                    });
                });
            }
        });
    } else {
        ui.add(egui::Label::new(egui::RichText::new(text).font(theme::ui(9.4)).color(t.text)).wrap());
    }
}

impl eframe::App for Ui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(200));
        if !self.app.running.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.sync_theme(ctx);
        self.sample();
        if !self.palette {
            self.shortcuts(ctx);
        } else if ctx.input(|i| i.key_pressed(egui::Key::Escape) || ((i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::K))) {
            self.palette = false;
        }
        let t = t();
        egui::TopBottomPanel::bottom("status").exact_height(30.0).frame(egui::Frame::NONE).show(ctx, |ui| self.status_bar(ui));
        egui::SidePanel::left("rail").exact_width(64.0).resizable(false).frame(egui::Frame::NONE).show(ctx, |ui| self.rail(ui));
        egui::SidePanel::left("side").exact_width(232.0).resizable(false).frame(egui::Frame::NONE).show(ctx, |ui| self.sidebar(ui));
        if !self.chat_hidden {
            egui::SidePanel::right("chat").exact_width(330.0).resizable(false).frame(egui::Frame::NONE).show(ctx, |ui| self.chat_pane(ui));
        }
        let mut content_rect = Rect::NOTHING;
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t.bg)).show(ctx, |ui| {
            let full = ui.max_rect();
            content_rect = full;
            let hr = Rect::from_min_size(full.min, vec2(full.width(), 96.0));
            let mut hu = ui.new_child(egui::UiBuilder::new().max_rect(hr));
            self.header(&mut hu);
            let body = Rect::from_min_max(pos2(full.min.x, full.min.y + 97.0), full.max);
            let mut bu = ui.new_child(egui::UiBuilder::new().max_rect(body));
            let page = self.page.clone();
            let fixed = page == "Dashboard" || page == "Commands" || page == "Help" || page == "Event Log";
            if fixed {
                let mut inner = bu.new_child(egui::UiBuilder::new().max_rect(body.shrink2(vec2(24.0, 20.0))));
                self.page_ui(&mut inner, &page);
            } else {
                egui::ScrollArea::vertical().id_salt(("page", page.clone())).auto_shrink([false, false]).show(&mut bu, |ui| {
                    egui::Frame::NONE.inner_margin(Margin { left: 28, right: 28, top: 22, bottom: 24 }).show(ui, |ui| {
                        ui.set_width(body.width() - 56.0);
                        self.page_ui(ui, &page);
                    });
                });
            }
        });
        self.toasts(ctx, content_rect);
        self.palette_ui(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.running.store(false, Ordering::Relaxed);
    }
}

pub fn run(app: Arc<App>) {
    let size = std::env::var("YT2VM_WINDOW").ok().and_then(|s| {
        let (w, h) = s.split_once('x')?;
        Some([w.parse().ok()?, h.parse().ok()?])
    });
    let icon = {
        let n = 64usize;
        let mut img = vec![0u8; n * n * 4];
        for y in 0..n {
            for x in 0..n {
                let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
                let r = 0.22;
                let dx = (fx - 0.5).abs() - (0.5 - r);
                let dy = (fy - 0.5).abs() - (0.5 - r);
                let inside = dx.max(0.0).hypot(dy.max(0.0)) <= r;
                let i = (y * n + x) * 4;
                if inside {
                    let bub = (0.18..0.82).contains(&fx) && (0.23..0.66).contains(&fy);
                    let c: [u8; 3] = if bub { [0xF5, 0xA5, 0x3A] } else { [0x1C, 0x22, 0x2A] };
                    img[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
        egui::IconData { rgba: img, width: n as u32, height: n as u32 }
    };
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size.unwrap_or([1520.0, 900.0]))
            .with_min_inner_size([1100.0, 640.0])
            .with_title(format!("YT2VM {} (Rust)", crate::config::VERSION))
            .with_icon(Arc::new(icon)),
        ..Default::default()
    };
    let page = std::env::var("YT2VM_PAGE").ok();
    let app2 = app.clone();
    let r = eframe::run_native(
        "YT2VM",
        opts,
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            theme::visuals(&cc.egui_ctx);
            let mut u = Ui::new(app2.clone());
            if let Some(p) = page {
                let all: Vec<&str> = GROUPS.iter().flat_map(|g| g.3.iter().copied()).collect();
                if let Some(found) = all.iter().find(|x| x.to_lowercase().replace(' ', "") == p.to_lowercase().replace(['_', ' '], "")) {
                    u.go(found);
                }
                if std::env::var("YT2VM_PALETTE").is_ok() {
                    u.palette = true;
                    u.pal_focus = true;
                }
            }
            u.refresh_lists();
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
