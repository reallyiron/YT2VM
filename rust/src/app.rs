use crate::config::Config;
use crate::log::{console_log, plog};
use crate::queue::{Action, FairQueue};
use crate::util::{escape_html, now, remember_avatar, source_label};
use crate::vm::VBox;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Vote {
    pub voters: Vec<String>,
    pub target: i64,
    pub start_time: f64,
    pub expires: f64,
}

#[derive(Default)]
pub struct State {
    pub blacklisted: HashSet<String>,
    pub timed_bans: HashMap<String, f64>,
    pub user_last_cmd: HashMap<String, f64>,
    pub user_cmd_hits: HashMap<String, Vec<f64>>,
    pub user_strikes: HashMap<String, i64>,
    pub typed_buf: HashMap<String, (String, f64)>,
    pub cmd_power_last: HashMap<(String, String), f64>,
    pub warn_seen: HashMap<(String, String), f64>,
    pub disabled_commands: HashSet<String>,
    pub blocked_terms: Vec<String>,
    pub current_snapshot: String,
    pub revert_disabled: bool,
    pub say_admin_only: bool,
    pub changevm_enabled: bool,
    pub help_last: HashMap<String, f64>,
    pub vote_said: HashMap<String, f64>,
    pub vote_full_note: f64,
    pub owners: HashSet<String>,
    pub admins: HashSet<String>,
    pub banned_words: Vec<String>,
}

pub struct History {
    pub items: VecDeque<Value>,
    pub buffer: VecDeque<Value>,
    pub last_id: i64,
}

pub struct Overlay {
    pub status: String,
    pub vote_info: Value,
    pub viewers: String,
    pub likes: String,
    pub chat_visible: bool,
    pub split_mode: bool,
    pub flash: Value,
    pub scale: f64,
}

#[derive(Clone, Default)]
pub struct VmStatus {
    pub n: u64,
    pub text: String,
    pub kind: String,
    pub sub: String,
    pub act: String,
    pub t0: f64,
    pub t: f64,
}

#[derive(Clone, Debug)]
pub struct ChatLine {
    pub user: String,
    pub text: String,
    pub src: String,
    pub is_mod: bool,
    pub is_owner: bool,
    pub t: f64,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub text: String,
    pub kind: String,
    pub t: f64,
}

pub struct App {
    pub cfg: Mutex<Config>,
    pub queue: Arc<FairQueue>,
    pub running: AtomicBool,
    pub chat_paused: AtomicBool,
    pub listening: AtomicBool,
    pub vm_maintenance: AtomicBool,
    pub chat_connected: AtomicBool,
    pub st: Mutex<State>,
    pub votes: Mutex<Vec<(String, Vote)>>,
    pub hist: Mutex<History>,
    pub ov: Mutex<Overlay>,
    pub vmstat: Mutex<VmStatus>,
    pub exec_current: Mutex<String>,
    pub active_url: Mutex<String>,
    pub force_connect: AtomicBool,
    pub listener_gen: AtomicU64,
    pub vbox: VBox,
    pub total_cmds: AtomicU64,
    pub failed_cmds: AtomicU64,
    pub start_time: f64,
    pub chat_pane: Mutex<VecDeque<ChatLine>>,
    pub toasts: Mutex<VecDeque<Toast>>,
    pub maint_lock: Mutex<()>,
    pub last_cmd_ok_t: Mutex<f64>,
}

pub fn clean_name(user: &str) -> String {
    user.replace('@', "").to_lowercase().trim().to_string()
}

impl App {
    pub fn new() -> Arc<App> {
        let (vm_default, vbox_path) = crate::vm::discover_defaults();
        let cfg = Config::load(&vm_default, &vbox_path);
        let scale = cfg.f64("overlay_scale", 1.4);
        let scale = if scale.is_finite() { scale.clamp(0.5, 4.0) } else { 1.4 };
        let listening = cfg.bool("enable_chat", true);
        let url = cfg.str("youtube_url", "");
        let vm_name = cfg.str("vm_name", &vm_default);
        let vbox_cmd = cfg.str("vbox_path", &vbox_path);
        let qcfg = Arc::new(Mutex::new(cfg.map.clone()));
        let qcfg2 = qcfg.clone();
        let queue = Arc::new(FairQueue::new(Arc::new(move |k: &str, d: f64| {
            qcfg2.lock().get(k).and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(crate::util::py_float))).unwrap_or(d)
        })));
        let mut st = State { say_admin_only: true, ..Default::default() };
        if let Ok(s) = std::fs::read_to_string(crate::config::snap_path()) {
            st.current_snapshot = s.trim().to_string();
        }
        let app = Arc::new(App {
            cfg: Mutex::new(cfg),
            queue,
            running: AtomicBool::new(true),
            chat_paused: AtomicBool::new(false),
            listening: AtomicBool::new(listening),
            vm_maintenance: AtomicBool::new(false),
            chat_connected: AtomicBool::new(false),
            st: Mutex::new(st),
            votes: Mutex::new(Vec::new()),
            hist: Mutex::new(History { items: VecDeque::new(), buffer: VecDeque::new(), last_id: 0 }),
            ov: Mutex::new(Overlay {
                status: "initializing...".into(),
                vote_info: json!({"active": false, "text": ""}),
                viewers: "0".into(),
                likes: "0".into(),
                chat_visible: true,
                split_mode: false,
                flash: json!({"text": "", "kind": "info", "n": 0, "dur": 6}),
                scale,
            }),
            vmstat: Mutex::new(VmStatus::default()),
            exec_current: Mutex::new(String::new()),
            active_url: Mutex::new(url),
            force_connect: AtomicBool::new(false),
            listener_gen: AtomicU64::new(0),
            vbox: VBox::new(&vbox_cmd, &vm_name),
            total_cmds: AtomicU64::new(0),
            failed_cmds: AtomicU64::new(0),
            start_time: now(),
            chat_pane: Mutex::new(VecDeque::new()),
            toasts: Mutex::new(VecDeque::new()),
            maint_lock: Mutex::new(()),
            last_cmd_ok_t: Mutex::new(now()),
        });
        {
            let app2 = app.clone();
            std::thread::Builder::new()
                .name("cfg-mirror".into())
                .spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    *qcfg.lock() = app2.cfg.lock().map.clone();
                    if !app2.running.load(Ordering::Relaxed) {
                        break;
                    }
                })
                .ok();
        }
        if app.st.lock().current_snapshot.is_empty() {
            if let Some(last) = app.vbox.snapshots().last() {
                app.st.lock().current_snapshot = last.clone();
            }
        }
        app
    }

    pub fn prefix(&self) -> String {
        let p = self.cfg.lock().str("command_prefix", "!");
        if p.is_empty() { "!".into() } else { p }
    }

    pub fn save_settings(&self) {
        self.cfg.lock().save();
    }

    pub fn vote_timeout(&self) -> f64 {
        (self.cfg.lock().i64("vote_time", 60)).clamp(15, 900) as f64
    }

    pub fn is_owner_name(&self, clean: &str, is_owner: bool) -> bool {
        is_owner || self.st.lock().owners.contains(clean) || clean == "reallyiron" || clean == "[console]" || clean == "[system]"
    }

    pub fn add_to_history(&self, user: &str, msg: &str, tag: &str, is_mod: bool, is_owner: bool, src: Option<&str>, avatar: &str) {
        let label = source_label(src);
        let mut name = user.to_string();
        let shown = if !label.is_empty() {
            let n = name.trim_start_matches('@').trim().to_string();
            if !n.is_empty() {
                name = n;
            }
            format!("{} -> {}", label, name)
        } else {
            name.clone()
        };
        let av = if !label.is_empty() { remember_avatar(label, &name, avatar) } else { String::new() };
        let ts = (now() * 10.0).round() / 10.0;
        let mut h = self.hist.lock();
        h.last_id += 1;
        let obj = json!({"u": escape_html(&shown), "m": escape_html(msg), "t": tag, "is_admin": is_mod, "is_owner": is_owner,
                         "src": label, "name": escape_html(&name), "ts": ts, "av": av, "id": h.last_id});
        h.items.push_back(obj.clone());
        while h.items.len() > 50 {
            h.items.pop_front();
        }
        h.buffer.push_back(obj);
        while h.buffer.len() > 200 {
            h.buffer.pop_front();
        }
    }

    pub fn clear_history(&self) {
        self.hist.lock().items.clear();
    }

    pub fn chat_pane_msg(&self, user: &str, text: &str, is_mod: bool, is_owner: bool, src: &str) {
        let mut g = self.chat_pane.lock();
        g.push_back(ChatLine { user: user.to_string(), text: text.to_string(), src: src.to_string(), is_mod, is_owner, t: now() });
        while g.len() > 600 {
            g.pop_front();
        }
    }

    pub fn toast(&self, text: &str, kind: &str) {
        let mut g = self.toasts.lock();
        g.push_back(Toast { text: text.to_string(), kind: kind.to_string(), t: now() });
        while g.len() > 6 {
            g.pop_front();
        }
    }

    pub fn log(&self, user: &str, message: &str, tag: &str) {
        let mut user = user.to_string();
        let (mut is_mod, mut is_owner) = (false, false);
        if user == "[system]" || user.to_lowercase() == "system" || user == "[SYSTEM]" {
            user = "[system]".into();
            is_mod = true;
            is_owner = true;
        }
        if user == "[debug]" {
            crate::log::push_console("CHAT", format!("[{}] [debug] {}", chrono::Local::now().format("%H:%M:%S"), message.to_lowercase()));
            return;
        }
        if user == "[system]" {
            plog("SYS", message);
            let low = message.to_lowercase();
            let kind = if low.contains("[warn] blocked") || low.contains("[ban]") || low.contains("[music]") {
                None
            } else if low.contains("[error") {
                Some("bad")
            } else if low.contains("[warn") {
                Some("warn")
            } else if low.contains("passed") || low.contains("connected to yt chat") {
                Some("ok")
            } else {
                None
            };
            if let Some(k) = kind {
                let re = regex::Regex::new(r"(?i)\[(error|warn|vote|alert|success|started)\]\s*").unwrap();
                let clean = re.replace_all(message, "").trim().to_string();
                let mut c = clean.chars();
                let cap = match c.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                    None => String::new(),
                };
                self.toast(&cap, k);
            }
        } else {
            plog("LOG", &format!("{}: {}", user, message));
        }
        self.add_to_history(&user, message, tag, is_mod, is_owner, None, "");
        if user == "[console]" {
            self.chat_pane_msg("Console", message, true, true, "console");
        } else if user == "[announcement]" {
            self.chat_pane_msg("Announcement", message, true, true, "system");
        } else if user == "[system]" {
            self.chat_pane_msg("System", message, true, true, "system");
        }
    }

    pub fn send_flash(&self, text: &str, kind: &str, dur: i64) {
        {
            let mut o = self.ov.lock();
            let n = o.flash.get("n").and_then(|v| v.as_i64()).unwrap_or(0) + 1;
            o.flash = json!({"text": text, "kind": kind, "dur": dur, "n": n});
        }
        let (host, port) = {
            let c = self.cfg.lock();
            (c.str("relay_host", "127.0.0.1"), c.i64("relay_port", 8080))
        };
        let body = json!({"text": text, "kind": kind, "dur": dur});
        std::thread::spawn(move || {
            let _ = reqwest::blocking::Client::builder()
                .no_proxy()
                .timeout(std::time::Duration::from_secs(3))
                .build()
                .and_then(|c| c.post(format!("http://{}:{}/api/flash", host, port)).json(&body).send());
        });
        self.log("[system]", &format!("flashed: {}", text), "sysmsg");
    }

    pub fn set_vm_status(&self, text: &str, kind: &str, sub: &str, act: &str) {
        let t = now();
        let mut s = self.vmstat.lock();
        if kind == "busy" || s.kind != "busy" || s.act != act {
            s.t0 = t;
        }
        s.n += 1;
        s.text = text.to_string();
        s.kind = kind.to_string();
        s.sub = sub.to_string();
        s.act = act.to_string();
        s.t = t;
    }

    pub fn vm_status_view(&self) -> Value {
        let t = now();
        let s = self.vmstat.lock().clone();
        let r1 = |x: f64| (x * 10.0).round() / 10.0;
        json!({
            "n": s.n, "text": s.text, "kind": s.kind, "sub": s.sub, "act": s.act, "t0": s.t0, "t": s.t,
            "age": r1(t - s.t),
            "elapsed": if s.kind == "busy" { json!(r1(t - s.t0)) } else { Value::Null },
            "took": if s.kind == "ok" || s.kind == "err" { json!(r1(s.t - s.t0)) } else { Value::Null },
        })
    }

    pub fn trigger_command(&self, a: Action) {
        if self.queue.qsize() > 5000 {
            plog("QUEUE", &format!("DROPPED {} - queue over 5000", a.cmd));
            self.log("[system]", "[warn] command dropped: system overloaded", "err");
            return;
        }
        let msg = format!("+ {} {:?} from {}", a.cmd, crate::util::truncate_chars(&a.arg, 60), a.user);
        self.queue.put(a);
        plog("QUEUE", &format!("{}  (queue={})", msg, self.queue.qsize()));
    }

    pub fn trigger_command_chain(&self, chain: Vec<Action>, priority: bool) {
        if self.queue.qsize() > 5000 {
            self.log("[system]", "[warn] macro dropped: system overloaded", "err");
            return;
        }
        let pfx = self.prefix();
        let mut owner: Option<String> = None;
        let mut items = Vec::new();
        for a in chain {
            if owner.is_none() {
                owner = Some(a.user.clone());
            }
            let mut base = a.cmd.to_lowercase();
            if let Some(b) = base.strip_prefix(&pfx) {
                base = b.to_string();
            }
            let base = base.trim_start_matches('!');
            if base == "wait" || base == "w" {
                let w = crate::util::wait_seconds_default(&a.arg);
                items.push(Action::new("__wait__", &format!("{}", w), &a.user));
            } else {
                items.push(a);
            }
        }
        let n = items.len();
        if n == 0 {
            return;
        }
        let owner = owner.unwrap_or_default();
        self.queue.put_job(items, &owner, priority);
        if n > 1 {
            plog("QUEUE", &format!("chain queued: {} step(s) in order from {}{}  (queue={})", n, owner, if priority { " (priority)" } else { "" }, self.queue.qsize()));
        }
    }

    pub fn clear_commands(&self) {
        let n = self.queue.clear();
        plog("QUEUE", &format!("command queue cleared ({} dropped)", n));
    }

    pub fn vote_tick(&self) {
        let t = now();
        let vt = self.vote_timeout();
        let mut expired = Vec::new();
        let info = {
            let mut v = self.votes.lock();
            v.retain(|(k, d)| {
                let end = if d.expires > 0.0 { d.expires } else { d.start_time + vt };
                if t > end {
                    expired.push((k.clone(), d.voters.len(), d.target));
                    plog("VOTE", &format!("vote {} expired", k));
                    false
                } else {
                    true
                }
            });
            if v.is_empty() {
                json!({"active": false, "text": "no active votes"})
            } else {
                let mut parts = Vec::new();
                let mut items = Vec::new();
                for (k, d) in v.iter() {
                    let end = if d.expires > 0.0 { d.expires } else { d.start_time + vt };
                    let left = (end - t).max(0.0) as i64;
                    parts.push(format!("{}: {}/{} ({}s)", k.to_lowercase(), d.voters.len(), d.target, left));
                    items.push(json!({"type": k.to_lowercase(), "have": d.voters.len(), "need": d.target, "left": left}));
                }
                json!({"active": true, "text": format!("[vote] {}", parts.join(" | ")), "items": items})
            }
        };
        self.ov.lock().vote_info = info;
        for (k, n, need) in expired {
            self.vote_say(&format!("vote {} ran out of time ({}/{}).", k.to_lowercase(), n, need), None, 0.0);
        }
    }

    pub fn vote_say(&self, msg: &str, key: Option<&str>, every: f64) {
        if let Some(k) = key {
            let t = now();
            let mut st = self.st.lock();
            if t - st.vote_said.get(k).copied().unwrap_or(0.0) < every {
                return;
            }
            if st.vote_said.len() > 2000 {
                st.vote_said.clear();
            }
            st.vote_said.insert(k.to_string(), t);
        }
        self.log("[system]", &format!("[vote] {}", msg), "sysmsg");
    }

    pub fn vote_need(&self, kind: &str) -> i64 {
        let key = match kind {
            "revert" => "vote_needed_revert",
            "restart" => "vote_needed_restart",
            _ => "",
        };
        self.cfg.lock().i64(key, 2).clamp(1, 100)
    }

    pub fn process_vote(&self, user: &str, vote_type: &str, target: i64, force: bool) {
        if force {
            let was = {
                let mut v = self.votes.lock();
                let pos = v.iter().position(|(k, _)| k == vote_type);
                pos.map(|p| v.remove(p).1)
            };
            plog("VOTE", &format!("{} skipped the {} vote (staff)", user, vote_type));
            crate::log::log_vote_action("vote_forced", user, vote_type, target, was.map(|w| w.voters.len() as i64).unwrap_or(0));
            self.vote_say(&format!("{} skipped the vote: {} runs now.", user, vote_type.to_lowercase()), None, 0.0);
            self.vote_run(vote_type);
            return;
        }
        if self.vm_maintenance.load(Ordering::Relaxed) {
            plog("VOTE", &format!("{} voted {} but votes are paused (vm maintenance)", user, vote_type));
            self.vote_say("the VM is busy right now, votes are paused for a moment.", Some("paused"), 10.0);
            return;
        }
        let vt = self.vote_timeout();
        let t = now();
        let mut msgs = Vec::new();
        let mut passed: Option<String> = None;
        {
            let mut v = self.votes.lock();
            if let Some(pos) = v.iter().position(|(k, _)| k == vote_type) {
                let vote = &mut v[pos].1;
                if target < vote.target {
                    vote.target = target;
                }
                if !vote.voters.iter().any(|x| x == user) {
                    vote.voters.push(user.to_string());
                    let cur = vote.voters.len() as i64;
                    crate::log::log_vote_action("vote_progress", user, vote_type, vote.target, cur);
                    plog("VOTE", &format!("{} -> {} {}/{}", user, vote_type, cur, vote.target));
                    if cur >= vote.target {
                        msgs.push(format!("{} passed ({}/{}), running it now.", vote_type.to_lowercase(), cur, vote.target));
                        crate::log::log_vote_action("vote_passed", user, vote_type, vote.target, cur);
                        passed = Some(vote_type.to_string());
                        v.remove(pos);
                    } else {
                        msgs.push(format!("{}: {}/{} votes.", vote_type.to_lowercase(), cur, vote.target));
                    }
                }
            } else if v.len() < 3 {
                v.push((vote_type.to_string(), Vote { voters: vec![user.to_string()], target, start_time: t, expires: t + vt }));
                crate::log::log_vote_action("vote_started", user, vote_type, target, 1);
                plog("VOTE", &format!("{} started {} vote (needs {})", user, vote_type, target));
                if target <= 1 {
                    passed = Some(vote_type.to_string());
                    v.pop();
                    msgs.push(format!("{} passed, running it now.", vote_type.to_lowercase()));
                } else {
                    msgs.push(format!(
                        "{} started a {} vote: 1/{}. Type {} to join ({}s).",
                        user,
                        vote_type.to_lowercase(),
                        target,
                        vote_type.to_lowercase(),
                        vt as i64
                    ));
                }
            } else {
                plog("VOTE", &format!("{} tried to start {} but 3 votes are already running", user, vote_type));
                let mut st = self.st.lock();
                if t - st.vote_full_note > 10.0 {
                    st.vote_full_note = t;
                    msgs.push("3 votes are already running, wait for one to finish.".into());
                }
            }
        }
        for m in msgs {
            self.vote_say(&m, None, 0.0);
        }
        if let Some(p) = passed {
            self.vote_run(&p);
        }
        self.vote_tick();
    }

    pub fn vote_run(&self, passed: &str) {
        let pfx = self.prefix();
        let clean = passed.strip_prefix(pfx.as_str()).unwrap_or(passed).to_string();
        plog("VOTE", &format!("vote PASSED: {} - executing", clean));
        match clean.as_str() {
            "skipsong" | "stopsong" | "pausesong" | "resumesong" | "votereplay" | "voteshuffle" | "voterandom" | "votedrop" => {
                self.log("[system]", "[warn] music votes need the music player, which is coming in a later Rust stage.", "sysmsg");
            }
            "forcefixvm" => {
                self.clear_commands();
                self.trigger_command(Action::new("forcefixvm", "", "vote_passed"));
            }
            _ => self.trigger_command(Action::new(&clean, "", "vote_passed")),
        }
    }

    pub fn uptime_str(&self) -> String {
        let s = (now() - self.start_time).max(0.0) as i64;
        let (d, r) = (s / 86400, s % 86400);
        let (h, r) = (r / 3600, r % 3600);
        let (m, s) = (r / 60, r % 60);
        if d > 0 {
            format!("{}d {}h {}m {}s", d, h, m, s)
        } else {
            format!("{}h {}m {}s", h, m, s)
        }
    }

    pub fn save_snapshot_name(&self, name: &str) {
        self.st.lock().current_snapshot = name.to_string();
        let _ = std::fs::write(crate::config::snap_path(), name);
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::Relaxed);
        crate::log::jlog_flush();
        console_log("SYSTEM", "yt2vm closing");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}
