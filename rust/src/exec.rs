use crate::app::App;
use crate::keys::scancode;
use crate::log::{console_log, plog, plog_throttled};
use crate::util::{now, parse_xy, safe_int, truncate_chars, wait_seconds_default};
use rand::Rng;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const MAINT: &[&str] = &["startvm", "revert", "restartvm", "shutdown", "changevm", "fixvm", "forcefixvm", "makesnapshot", "remake2"];
pub const RUN_BOX_MAX: usize = 240;

pub fn maint_messages(base: &str) -> (String, String, String) {
    let t = match base {
        "revert" => ("Reverting!", "Reverted Successfully!", "Revert Failed :("),
        "restartvm" => ("Restarting VM...", "Restarted VM!", "Restart Failed :("),
        "startvm" => ("Starting VM...", "Started VM!", "Start VM Failed :("),
        "shutdown" => ("Shutting Down VM...", "VM Shut Down!", "Shutdown Failed :("),
        "changevm" => ("Switching VM...", "Switched VM!", "Switch VM Failed :("),
        "fixvm" => ("Fixing VM...", "Fixed VM!", "Fix VM Failed :("),
        "forcefixvm" => ("Force Fixing VM...", "Fixed VM!", "Force Fix Failed :("),
        "makesnapshot" => ("Taking Snapshot...", "Snapshot Saved!", "Snapshot Failed :("),
        "remake2" => ("Rebuilding Snapshot...", "Snapshot Rebuilt!", "Rebuild Failed :("),
        _ => return (format!("Running {}...", base), format!("{} Done!", base), format!("{} Failed :(", base)),
    };
    (t.0.to_string(), t.1.to_string(), t.2.to_string())
}

pub fn maint_who(user: &str) -> String {
    let u = user.trim();
    if u == "vote_passed" {
        return "vote passed".into();
    }
    if u == "[watchdog]" {
        return "auto recovery".into();
    }
    if u.is_empty() || u.starts_with('[') {
        return String::new();
    }
    let u = u.strip_prefix("dc_").unwrap_or(u);
    format!("by {}", u.trim_start_matches('@'))
}

impl App {
    fn delay(&self, key: &str, d: f64) -> f64 {
        let v = self.cfg.lock().f64(key, d);
        if v.is_nan() {
            d
        } else {
            v.clamp(0.0, 2.0)
        }
    }

    pub fn run_cmd_worker(&self, cmd: &str, arg: &str, user: &str) {
        let ultra = self.cfg.lock().bool("ultra_speed", false);
        let key_delay = if ultra { 0.0 } else { self.delay("key_delay", 0.015) };
        let type_delay = if ultra { 0.0 } else { self.delay("typing_speed", 0.015) };
        let layout = self.cfg.lock().str("keyboard_layout", "US");
        let mouse_delay = self.cfg.lock().f64("mouse_delay", 0.005);
        let base = cmd.strip_prefix('!').unwrap_or(cmd);
        let vb = &self.vbox;
        let tick = || {};
        let td = type_delay.max(0.006);
        let enter = scancode("enter").unwrap_or(vec![28]);
        let mut arg = arg.to_string();
        match base {
            "type" | "send" => {
                if arg.chars().count() > 4000 {
                    arg = truncate_chars(&arg, 4000);
                    self.log("[system]", "[warn] input truncated to 4000 chars.", "sysmsg");
                }
                vb.type_text(&arg, td, &layout, &tick);
                if base == "send" {
                    std::thread::sleep(Duration::from_secs_f64(key_delay.max(0.05)));
                    vb.tap(&enter);
                }
            }
            "key" => {
                if let Some(s) = scancode(arg.trim().to_lowercase().as_str()) {
                    vb.tap(&s);
                }
            }
            "keydown" => {
                if let Some(s) = scancode(arg.trim().to_lowercase().as_str()) {
                    vb.press(&s);
                }
            }
            "keyup" => {
                if let Some(s) = scancode(arg.trim().to_lowercase().as_str()) {
                    vb.release(&s);
                }
            }
            "combo" => {
                let keys: Vec<String> = arg.replace(' ', "+").split('+').map(|k| k.trim().to_lowercase()).filter(|k| !k.is_empty()).collect();
                let seqs: Vec<Vec<u8>> = keys.iter().filter_map(|k| scancode(k)).collect();
                for s in &seqs {
                    vb.press(s);
                }
                if key_delay > 0.0 {
                    std::thread::sleep(Duration::from_secs_f64(key_delay));
                }
                for s in seqs.iter().rev() {
                    vb.release(s);
                }
            }
            "click" | "lclick" => {
                vb.mouse_click(1, safe_int(&arg, Some(1), Some(1), Some(20)).unwrap_or(1), mouse_delay);
            }
            "rclick" => {
                vb.mouse_click(2, safe_int(&arg, Some(1), Some(1), Some(20)).unwrap_or(1), mouse_delay);
            }
            "mclick" => {
                vb.mouse_click(4, 1, mouse_delay);
            }
            "move" => {
                let p: Vec<&str> = arg.split_whitespace().collect();
                if p.len() == 2 {
                    let d = p[0].to_lowercase();
                    let amt = safe_int(p[1], None, Some(-5000), Some(5000));
                    if ["left", "right", "up", "down"].contains(&d.as_str()) {
                        if let Some(a) = amt {
                            let dx = if d == "left" { -a } else if d == "right" { a } else { 0 };
                            let dy = if d == "up" { -a } else if d == "down" { a } else { 0 };
                            vb.mouse_event(dx, dy, 0, 0);
                        }
                    } else if let Some((x, y)) = parse_xy(&arg, -5000, 5000) {
                        vb.mouse_event(x, y, 0, 0);
                    }
                }
            }
            "abs" => {
                if let Some((x, y)) = parse_xy(&arg, 0, 16384) {
                    vb.mouse_abs(x, y, 0);
                }
            }
            "scroll" => {
                vb.mouse_event(0, 0, safe_int(&arg, Some(-1), Some(-20), Some(20)).unwrap_or(-1), 0);
            }
            "drag" => {
                if let Some((x, y)) = parse_xy(&arg, -5000, 5000) {
                    vb.mouse_drag(x, y);
                }
            }
            "run" if arg.chars().count() > RUN_BOX_MAX => {
                plog("TYPE", &format!("!run is {} chars - the Windows Run box stops at ~259, sending it through a cmd window instead", arg.chars().count()));
                self.run_cmd_worker("cmd", &arg, user);
                return;
            }
            "run" | "cmd" => {
                vb.release_all_mods();
                let lw = scancode("lwin").unwrap_or(vec![224, 91]);
                let rk = scancode("r").unwrap_or(vec![19]);
                let mut s = lw.clone();
                s.extend(&rk);
                s.extend(crate::keys::break_seq(&rk));
                s.extend(crate::keys::break_seq(&lw));
                vb.send_scancodes(&s);
                std::thread::sleep(Duration::from_millis(700));
                if base == "cmd" {
                    vb.type_text("cmd", td, &layout, &tick);
                    vb.tap(&enter);
                    std::thread::sleep(Duration::from_millis(1200));
                }
                vb.type_text(&arg, td, &layout, &tick);
                std::thread::sleep(Duration::from_millis(200));
                vb.tap(&enter);
            }
            "roll" => {
                let n = rand::thread_rng().gen_range(1..=100);
                self.log("[system]", &format!("{} rolled {}!", user, n), "sysmsg");
            }
            "coinflip" => {
                let r = if rand::thread_rng().gen_bool(0.5) { "heads" } else { "tails" };
                self.log("[system]", &format!("{} flipped {}!", user, r), "sysmsg");
            }
            "volumeup" | "volumedown" => {
                let seq = scancode(if base == "volumeup" { "vol_up" } else { "vol_down" }).unwrap_or_default();
                let reps = if !arg.trim().is_empty() && arg.trim().chars().all(|c| c.is_ascii_digit()) { arg.trim().parse::<i64>().unwrap_or(1) } else { 1 };
                for _ in 0..reps.clamp(1, 50) {
                    vb.tap(&seq);
                }
            }
            _ => {}
        }
        *self.last_cmd_ok_t.lock() = now();
    }

    pub fn executor_loop(self: Arc<Self>) {
        while self.running.load(Ordering::Relaxed) {
            let Some(a) = self.queue.get(Duration::from_millis(500)) else { continue };
            let (cmd, arg, user) = (a.cmd.clone(), a.arg.clone(), a.user.clone());
            if cmd == "__wait__" {
                let w = wait_seconds_default(&arg);
                *self.exec_current.lock() = format!("wait {}s", crate::util::fmt_g(w));
                let end = Instant::now() + Duration::from_secs_f64(w);
                while Instant::now() < end && self.running.load(Ordering::Relaxed) {
                    std::thread::sleep((end - Instant::now()).min(Duration::from_millis(200)));
                }
                self.exec_current.lock().clear();
                continue;
            }
            *self.exec_current.lock() = format!("{} {}", cmd, truncate_chars(&arg, 40));
            let started = Instant::now();
            plog("EXEC", &format!("> {} {:?} from {}  (left in queue={})", cmd, truncate_chars(&arg, 60), user, self.queue.qsize()));
            let pfx = self.prefix();
            let mut base = cmd.to_lowercase();
            if let Some(b) = base.strip_prefix(&pfx) {
                base = b.to_string();
            }
            let base = base.trim_start_matches('!').to_string();
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if MAINT.contains(&base.as_str()) {
                    plog("EXEC", &format!("maintenance action {} starting", base));
                    self.do_vm_maintenance(&base, &arg, &user);
                    plog("EXEC", &format!("maintenance action {} finished in {:.1}s", base, started.elapsed().as_secs_f64()));
                    return;
                }
                if self.vm_maintenance.load(Ordering::Relaxed) {
                    plog("EXEC", &format!("skipped {} - vm maintenance in progress", cmd));
                    return;
                }
                if !self.vbox.is_running() {
                    plog_throttled("exec-novm", "EXEC", &format!("skipping commands - vm is not running (last: {})", cmd), 15.0, false);
                    return;
                }
                if !self.vbox.ensure_com() {
                    plog("EXEC", &format!("skipped {} - no COM session to the vm (will retry session)", cmd));
                    std::thread::sleep(Duration::from_millis(200));
                    return;
                }
                self.run_cmd_worker(&cmd, &arg, &user);
                let el = started.elapsed().as_secs_f64();
                plog("EXEC", &format!("< {} done in {:.0}ms{}{}", cmd, el * 1000.0, if self.vbox.cli_input() { " (cli)" } else { "" }, if el > 5.0 { "  (SLOW)" } else { "" }));
            }));
            if let Err(e) = res {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "panic".into());
                self.failed_cmds.fetch_add(1, Ordering::Relaxed);
                console_log("ERROR", &format!("executor error in '{} {}': {}", cmd, truncate_chars(&arg, 40), msg));
                self.vbox.force_refresh();
                std::thread::sleep(Duration::from_millis(500));
            }
            self.exec_current.lock().clear();
        }
        self.vbox.teardown_com();
    }

    pub fn do_vm_maintenance(&self, action: &str, arg: &str, user: &str) -> bool {
        let pfx = self.prefix();
        let mut act = action.to_lowercase();
        if let Some(b) = act.strip_prefix(&pfx) {
            act = b.to_string();
        }
        let act = act.trim_start_matches('!').to_string();
        let (start_msg, done_msg, fail_msg) = maint_messages(&act);
        let sub = maint_who(user);
        self.set_vm_status(&start_msg, "busy", &sub, &act);
        let ok = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.do_vm_maintenance_run(&act, arg, user))) {
            Ok(v) => v,
            Err(_) => {
                self.log("[system]", &format!("[error] {} crashed", act), "err");
                false
            }
        };
        self.set_vm_status(if ok { &done_msg } else { &fail_msg }, if ok { "ok" } else { "err" }, &sub, &act);
        plog("VM", &format!("{} {} ({})", act, if ok { "succeeded" } else { "FAILED" }, if sub.is_empty() { user } else { &sub }));
        ok
    }

    fn do_vm_maintenance_run(&self, act: &str, arg: &str, user: &str) -> bool {
        if act == "changevm" {
            self.log("[system]", "[warn] !changevm isn't in the Rust build yet - it arrives in a later stage.", "sysmsg");
            return false;
        }
        self.vbox.clear_lock_error();
        let mut ok = self.maint_inner(act, arg, user);
        let state = self.vbox.state();
        if self.vbox.lock_error() || (!ok && (state == "aborted" || state == "unknown")) || state == "aborted" {
            self.log("[system]", "[warn] VM session is LOCKED - killing all VirtualBox processes and retrying...", "sysmsg");
            self.vbox.kill_tasks();
            self.vbox.kill_global();
            self.vbox.dismiss_crash_dialogs();
            std::thread::sleep(Duration::from_secs(2));
            let st = self.vbox.state();
            if st == "aborted" || st == "saved" {
                let vm = self.vbox.name();
                let _ = self.vbox.run(&["discardstate", &vm], 20);
            }
            self.vbox.clear_lock_error();
            self.log("[system]", &format!("retrying '{}' after unlock...", act), "sysmsg");
            ok = self.maint_inner(act, arg, user);
        }
        ok
    }

    fn maint_inner(&self, action: &str, arg: &str, _user: &str) -> bool {
        let _g = self.maint_lock.lock();
        self.vm_maintenance.store(true, Ordering::Relaxed);
        self.votes.lock().clear();
        self.clear_commands();
        self.vbox.teardown_com();
        let vm = self.vbox.name();
        let starting_scene = self.cfg.lock().bool("enable_starting_scene", true);
        let vb = &self.vbox;
        let restore_cmd = |cur: &str| -> bool {
            let r = if cur.is_empty() { vb.run(&["snapshot", &vm, "restorecurrent"], 45) } else { vb.run(&["snapshot", &vm, "restore", cur], 45) };
            r.map(|o| o.status.success()).unwrap_or(false)
        };
        let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match action {
            "startvm" => vb.start_safely(starting_scene),
            "restartvm" | "fixvm" | "forcefixvm" => {
                self.log("[system]", &format!("[debug] {} for {}...", action, vm), "sysmsg");
                if starting_scene {
                    crate::obs::set_scene(&crate::config::scene("starting"));
                }
                vb.kill_tasks();
                let _ = vb.run(&["controlvm", &vm, "poweroff"], 20);
                std::thread::sleep(Duration::from_secs(2));
                vb.start_safely(starting_scene)
            }
            "shutdown" => {
                self.log("[system]", &format!("[debug] shutting down {}...", vm), "sysmsg");
                let _ = vb.run(&["controlvm", &vm, "acpipowerbutton"], 15);
                std::thread::sleep(Duration::from_secs(8));
                if vb.is_running_blocking() {
                    let _ = vb.run(&["controlvm", &vm, "poweroff"], 20);
                    std::thread::sleep(Duration::from_secs(2));
                }
                !vb.is_running_blocking()
            }
            "revert" => {
                let cur = self.st.lock().current_snapshot.clone();
                self.log("[system]", &format!("[debug] reverting {} to snapshot {}...", vm, cur), "sysmsg");
                crate::obs::set_scene(&crate::config::scene("revert"));
                vb.kill_tasks();
                if vb.is_running_blocking() {
                    let _ = vb.run(&["controlvm", &vm, "poweroff"], 20);
                    std::thread::sleep(Duration::from_secs(2));
                }
                let mut restored = false;
                for _ in 0..3 {
                    if restore_cmd(&cur) {
                        restored = true;
                        break;
                    }
                    self.log("[system]", "[warn] snapshot restore failed, retrying...", "sysmsg");
                    vb.kill_tasks();
                    std::thread::sleep(Duration::from_secs(2));
                }
                if !restored {
                    self.log("[system]", "[error] the snapshot couldn't be restored 3 times - starting the VM as it is.", "err");
                }
                vb.start_safely(starting_scene) && restored
            }
            "makesnapshot" => {
                let name = if arg.trim().is_empty() { format!("chatsnap_{}", now() as i64) } else { arg.trim().to_string() };
                let ok = vb.run(&["snapshot", &vm, "take", &name], 45).map(|o| o.status.success()).unwrap_or(false);
                if ok {
                    self.save_snapshot_name(&name);
                    self.log("[system]", &format!("[debug] snapshot '{}' created.", name), "sysmsg");
                } else {
                    self.log("[system]", &format!("[error] snapshot '{}' failed.", name), "err");
                }
                ok
            }
            "remake2" => {
                let cur = self.st.lock().current_snapshot.clone();
                crate::obs::set_scene(&crate::config::scene("revert"));
                vb.kill_tasks();
                if vb.is_running_blocking() {
                    let _ = vb.run(&["controlvm", &vm, "poweroff"], 20);
                    std::thread::sleep(Duration::from_secs(2));
                }
                let restored = if cur.is_empty() { true } else { restore_cmd(&cur) };
                vb.start_safely(starting_scene) && restored
            }
            other => {
                self.log("[system]", &format!("[warn] unknown maintenance action: {}", other), "sysmsg");
                false
            }
        }))
        .unwrap_or_else(|_| {
            self.log("[system]", &format!("[error] maintenance {} failed", action), "err");
            false
        });
        if action != "shutdown" && action != "makesnapshot" {
            if ok && vb.is_running_blocking() {
                crate::obs::set_scene(&crate::config::scene("main"));
            } else {
                self.log("[system]", &format!("[error] {} did not leave a running vm! error scene set.", action), "err");
                crate::obs::set_scene(&crate::config::scene("serverdown"));
            }
        }
        self.vm_maintenance.store(false, Ordering::Relaxed);
        ok
    }
}
