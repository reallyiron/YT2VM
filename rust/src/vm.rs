use crate::com::ComInput;
use crate::keys::{break_seq, RELEASE_ALL_MODS};
use crate::log::{console_log, plog, plog_throttled, plog_v};
use crate::util::now;
use parking_lot::Mutex;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub type LogFn = Arc<dyn Fn(&str, &str) + Send + Sync>;

const KNOWN_PATHS: &[&str] = &[
    r"C:\Program Files\Oracle\VirtualBox\VBoxManage.exe",
    r"C:\Program Files (x86)\Oracle\VirtualBox\VBoxManage.exe",
    r"D:\Program Files\Oracle\VirtualBox\VBoxManage.exe",
    r"E:\Program Files\Oracle\VirtualBox\VBoxManage.exe",
    "/Applications/VirtualBox.app/Contents/MacOS/VBoxManage",
    "/usr/bin/VBoxManage",
    "/usr/local/bin/VBoxManage",
    "/opt/VirtualBox/VBoxManage",
];

pub fn which(name: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT").unwrap_or(".EXE;.BAT;.CMD".into()).split(';').map(|s| s.to_string()).collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path) {
        for e in &exts {
            let p = dir.join(format!("{}{}", name, e));
            if p.is_file() {
                return Some(p.to_string_lossy().to_string());
            }
        }
    }
    None
}

pub fn resolve_vbox_path(preferred: &str) -> (String, &'static str) {
    if !preferred.is_empty() && (std::path::Path::new(preferred).exists() || which(preferred).is_some()) {
        return (preferred.to_string(), "configured");
    }
    if let Some(f) = which("VBoxManage").or_else(|| which("vboxmanage")) {
        return (f, "PATH");
    }
    for p in KNOWN_PATHS {
        if std::path::Path::new(p).exists() {
            return (p.to_string(), "known location");
        }
    }
    ("VBoxManage".into(), "not found")
}

fn run_out(cmd: &str, args: &[&str], timeout: Duration) -> Option<Output> {
    let mut c = Command::new(cmd);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let child = c.spawn().ok()?;
    let id = child.id();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    match rx.recv_timeout(timeout) {
        Ok(Ok(o)) => Some(o),
        _ => {
            kill_pid(id);
            None
        }
    }
}

fn kill_pid(pid: u32) {
    if cfg!(windows) {
        let _ = run_quiet("taskkill", &["/F", "/T", "/PID", &pid.to_string()], Duration::from_secs(10));
    } else {
        let _ = Command::new("kill").args(["-9", &pid.to_string()]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

fn run_quiet(cmd: &str, args: &[&str], timeout: Duration) -> Option<Output> {
    let mut c = Command::new(cmd);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let child = c.spawn().ok()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    rx.recv_timeout(timeout).ok().and_then(|r| r.ok())
}

pub fn out_text(o: &Output) -> (String, String) {
    (String::from_utf8_lossy(&o.stdout).to_string(), String::from_utf8_lossy(&o.stderr).to_string())
}

pub fn is_vbox_lock_error(txt: &str) -> bool {
    let t = txt.to_lowercase();
    [
        "is already locked", "already locked by a session", "vbox_e_invalid_object_state", "0x80bb0007", "locked for a session", "session is locked",
        "the machine is not mutable", "vbox_e_object_in_use", "0x80bb000c", "a session for the machine", "cannot lock", "e_accessdenied while ", "already has a lock",
    ]
    .iter()
    .any(|m| t.contains(m))
}

pub fn list_vms(path: &str) -> Result<Vec<String>, String> {
    let (p, how) = resolve_vbox_path(path);
    if how == "not found" {
        return Err("VBoxManage not found. Install VirtualBox, or set the path on the VM Config page.".into());
    }
    let o = run_out(&p, &["list", "vms"], Duration::from_secs(20)).ok_or("VBoxManage timed out (VBoxSVC may be starting or hung).")?;
    let (so, se) = out_text(&o);
    if !o.status.success() {
        let e = se.trim().to_string();
        return Err(if e.is_empty() { format!("VBoxManage exited {}", o.status.code().unwrap_or(-1)) } else { e });
    }
    Ok(so.lines().filter_map(|l| l.split('"').nth(1)).filter(|n| !n.is_empty()).map(|s| s.to_string()).collect())
}

pub fn discover_defaults() -> (String, String) {
    let (p, _) = resolve_vbox_path("");
    let has_vm = std::fs::read_to_string(crate::config::settings_path())
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .map(|v| v.get("vm_name").and_then(|x| x.as_str()).map(|s| !s.is_empty()).unwrap_or(false))
        .unwrap_or(false);
    let backend_vmw = std::fs::read_to_string(crate::config::settings_path())
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("backend").and_then(|x| x.as_str()).map(|s| s.to_lowercase() == "vmware"))
        .unwrap_or(false);
    let mut vm = "Windows10ChatVm".to_string();
    if !has_vm && !backend_vmw {
        if let Ok(vms) = list_vms(&p) {
            let id = *crate::config::INSTANCE_ID as usize;
            if vms.len() >= id {
                vm = vms[id - 1].clone();
            } else if let Some(f) = vms.first() {
                vm = f.clone();
            }
        }
    }
    (vm, p)
}

struct Inner {
    cmd: Mutex<String>,
    vm: Mutex<String>,
    run_cache: Mutex<Option<(f64, bool)>>,
    log: Mutex<Option<LogFn>>,
    lock_err: AtomicBool,
    cli_input: AtomicBool,
    refresh: AtomicBool,
    mpos: Mutex<Option<(i64, i64)>>,
    screen: Mutex<Option<(f64, (i64, i64))>>,
    warn_t: Mutex<f64>,
    com_fails: Mutex<u32>,
}

#[derive(Clone)]
pub struct VBox {
    i: Arc<Inner>,
}

thread_local! {
    static COM: std::cell::RefCell<Option<ComInput>> = const { std::cell::RefCell::new(None) };
}

impl VBox {
    pub fn new(cmd: &str, vm: &str) -> VBox {
        let (resolved, _) = resolve_vbox_path(cmd);
        VBox {
            i: Arc::new(Inner {
                cmd: Mutex::new(resolved),
                vm: Mutex::new(vm.to_string()),
                run_cache: Mutex::new(None),
                log: Mutex::new(None),
                lock_err: AtomicBool::new(false),
                cli_input: AtomicBool::new(!cfg!(windows)),
                refresh: AtomicBool::new(false),
                mpos: Mutex::new(None),
                screen: Mutex::new(None),
                warn_t: Mutex::new(0.0),
                com_fails: Mutex::new(0),
            }),
        }
    }

    pub fn set_logger(&self, f: LogFn) {
        *self.i.log.lock() = Some(f);
    }

    fn log(&self, msg: &str, tag: &str) {
        let f = self.i.log.lock().clone();
        match f {
            Some(f) => f(msg, tag),
            None => plog("SYS", msg),
        }
    }

    pub fn name(&self) -> String {
        self.i.vm.lock().clone()
    }
    pub fn set_name(&self, n: &str) {
        *self.i.vm.lock() = n.to_string();
        *self.i.run_cache.lock() = None;
    }
    pub fn cmd(&self) -> String {
        self.i.cmd.lock().clone()
    }
    pub fn set_cmd(&self, c: &str) {
        *self.i.cmd.lock() = resolve_vbox_path(c).0;
    }
    pub fn installed(&self) -> bool {
        resolve_vbox_path(&self.cmd()).1 != "not found"
    }
    pub fn cli_input(&self) -> bool {
        self.i.cli_input.load(Ordering::Relaxed)
    }
    pub fn set_cli_input(&self, v: bool) {
        self.i.cli_input.store(v, Ordering::Relaxed)
    }
    pub fn lock_error(&self) -> bool {
        self.i.lock_err.load(Ordering::Relaxed)
    }
    pub fn clear_lock_error(&self) {
        self.i.lock_err.store(false, Ordering::Relaxed)
    }
    pub fn force_refresh(&self) {
        self.i.refresh.store(true, Ordering::Relaxed)
    }

    pub fn run(&self, args: &[&str], timeout_s: u64) -> Option<Output> {
        if !self.installed() {
            plog_throttled("vbox-missing", "VBOX", "VBoxManage not installed - VirtualBox commands are disabled", 300.0, false);
            return None;
        }
        let desc = crate::util::truncate_chars(&args.join(" "), 140);
        let t0 = Instant::now();
        let r = run_out(&self.cmd(), args, Duration::from_secs(timeout_s));
        let el = t0.elapsed().as_secs_f64();
        match &r {
            None => plog("VBOX", &format!("VBoxManage {} gave no result after {:.1}s (timeout {}s or not runnable)", desc, el, timeout_s)),
            Some(o) => {
                let (so, se) = out_text(o);
                if el > 5.0 {
                    plog("VBOX", &format!("SLOW VBoxManage {} took {:.1}s rc={}", desc, el, o.status.code().unwrap_or(-1)));
                } else if !o.status.success() {
                    plog("VBOX", &format!("VBoxManage {} rc={} {:.0}ms err={:?}", desc, o.status.code().unwrap_or(-1), el * 1000.0, crate::util::truncate_chars(se.trim(), 160)));
                } else {
                    plog_v("VBOX", &format!("VBoxManage {} ok {:.0}ms", desc, el * 1000.0));
                }
                self.i.lock_err.store(is_vbox_lock_error(&se) || is_vbox_lock_error(&so), Ordering::Relaxed);
            }
        }
        r
    }

    pub fn snapshots(&self) -> Vec<String> {
        let vm = self.name();
        if vm.is_empty() || !self.installed() {
            return vec![];
        }
        let Some(o) = run_out(&self.cmd(), &["snapshot", &vm, "list"], Duration::from_secs(20)) else { return vec![] };
        if !o.status.success() {
            return vec![];
        }
        let (so, _) = out_text(&o);
        so.lines()
            .filter(|l| l.contains("Name:") && l.contains("(UUID:"))
            .filter_map(|l| l.split("Name:").nth(1).and_then(|r| r.split("(UUID:").next()).map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect()
    }

    pub fn is_running(&self) -> bool {
        if let Some((t, r)) = *self.i.run_cache.lock() {
            if now() - t < 3.0 {
                return r;
            }
        }
        self.is_running_blocking()
    }

    pub fn is_running_blocking(&self) -> bool {
        let prev = *self.i.run_cache.lock();
        let vm = self.name();
        let t0 = Instant::now();
        let r = match run_out(&self.cmd(), &["list", "runningvms"], Duration::from_secs(4)) {
            Some(o) => String::from_utf8_lossy(&o.stdout).contains(&format!("\"{}\"", vm)),
            None => {
                plog_throttled("vmstate", "VM", "VBoxManage list runningvms timed out (4s) - VBoxSVC busy or hung", 20.0, true);
                return prev.map(|p| p.1).unwrap_or(false);
            }
        };
        *self.i.run_cache.lock() = Some((now(), r));
        let el = t0.elapsed().as_secs_f64();
        if prev.map(|p| p.1) != Some(r) {
            plog("VM", &format!("vm '{}' state -> {} (checked in {:.0}ms via virtualbox)", vm, if r { "RUNNING" } else { "STOPPED" }, el * 1000.0));
        }
        r
    }

    pub fn state(&self) -> String {
        let vm = self.name();
        if let Some(o) = run_out(&self.cmd(), &["showvminfo", &vm, "--machinereadable"], Duration::from_secs(5)) {
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                if let Some(v) = line.strip_prefix("VMState=") {
                    return v.trim().trim_matches('"').to_lowercase();
                }
            }
        }
        "unknown".into()
    }

    fn invalidate(&self) {
        *self.i.run_cache.lock() = None;
    }

    pub fn start_safely(&self, starting_scene: bool) -> bool {
        let vm = self.name();
        if starting_scene {
            crate::obs::set_scene(&crate::config::scene("starting"));
        }
        self.log(&format!("[debug] executing startvm for {}...", vm), "sysmsg");
        let mut success = false;
        for _ in 0..5 {
            self.invalidate();
            if self.is_running_blocking() {
                success = true;
                break;
            }
            let res = run_out(&self.cmd(), &["startvm", &vm, "--type", "gui"], Duration::from_secs(60));
            let Some(res) = res else {
                self.log("[warn] startvm command timed out. killing + retrying...", "sysmsg");
                self.kill_tasks();
                continue;
            };
            let (_, se) = out_text(&res);
            let err = se.trim().to_string();
            let el = err.to_lowercase();
            if el.contains("vboxhardening") || el.contains("supr3hardened") {
                self.log("[error] virtualbox hardening error! reboot pc.", "err");
                console_log("ERROR", &format!("hardening error: {}", err));
                break;
            }
            let mut confirmed = false;
            for _ in 0..40 {
                self.invalidate();
                if self.is_running_blocking() {
                    confirmed = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            if confirmed {
                std::thread::sleep(Duration::from_millis(1500));
                self.invalidate();
                if self.is_running_blocking() {
                    success = true;
                    self.log("[debug] vm confirmed running.", "sysmsg");
                    break;
                }
                self.log("[warn] vm started then vanished. cleaning up + retry...", "sysmsg");
            } else {
                self.log(&format!("[warn] startvm reported code {} but vm never appeared. retrying... {}", res.status.code().unwrap_or(-1), crate::util::truncate_chars(&err, 100)), "sysmsg");
            }
            self.kill_tasks();
            let _ = run_out(&self.cmd(), &["discardstate", &vm], Duration::from_secs(15));
            std::thread::sleep(Duration::from_secs(1));
        }
        if !success {
            self.log("[error] vm failed to start after all retries! escalating.", "err");
            crate::obs::set_scene(&crate::config::scene("serverdown"));
        }
        success
    }

    fn vbox_pids(&self) -> Vec<String> {
        let vm = self.name();
        if !cfg!(windows) {
            return run_quiet("pgrep", &["-f", &format!("VirtualBoxVM.*{}", vm)], Duration::from_secs(10))
                .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_digit())).collect())
                .unwrap_or_default();
        }
        let target = vm.to_lowercase();
        let mut pids = Vec::new();
        if let Some(o) = run_quiet(
            "powershell",
            &["-NoProfile", "-Command", "Get-CimInstance Win32_Process -Filter \"Name='VirtualBoxVM.exe'\" | Select-Object ProcessId,CommandLine | Format-List"],
            Duration::from_secs(12),
        ) {
            let (mut cur_pid, mut cur_cmd): (Option<String>, String) = (None, String::new());
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                let ls = line.trim();
                if ls.to_lowercase().starts_with("processid") {
                    if let Some(p) = &cur_pid {
                        if !target.is_empty() && cur_cmd.to_lowercase().contains(&target) {
                            pids.push(p.clone());
                        }
                    }
                    cur_pid = Some(ls.split_once(':').map(|x| x.1).unwrap_or("").chars().filter(|c| c.is_ascii_digit()).collect());
                    cur_cmd.clear();
                } else if ls.to_lowercase().starts_with("commandline") {
                    cur_cmd = ls.split_once(':').map(|x| x.1.to_string()).unwrap_or_default();
                } else if !cur_cmd.is_empty() && !ls.is_empty() {
                    cur_cmd.push(' ');
                    cur_cmd.push_str(ls);
                }
            }
            if let Some(p) = cur_pid {
                if !target.is_empty() && cur_cmd.to_lowercase().contains(&target) {
                    pids.push(p);
                }
            }
        }
        pids.into_iter().filter(|p| !p.is_empty()).collect()
    }

    pub fn teardown_com(&self) {
        COM.with(|c| {
            if let Some(mut s) = c.borrow_mut().take() {
                s.close();
            }
        });
    }

    pub fn kill_tasks(&self) {
        let vm = self.name();
        let mut killed = 0;
        let _ = self.run(&["controlvm", &vm, "poweroff"], 12);
        if cfg!(windows) {
            self.dismiss_crash_dialogs();
            for pid in self.vbox_pids() {
                if run_quiet("taskkill", &["/F", "/T", "/PID", &pid], Duration::from_secs(12)).is_some() {
                    killed += 1;
                }
            }
            if killed == 0 {
                let _ = run_quiet("taskkill", &["/F", "/T", "/FI", &format!("WINDOWTITLE eq *{}*", vm), "/IM", "VirtualBoxVM.exe"], Duration::from_secs(12));
                self.invalidate();
                if self.is_running_blocking() {
                    let _ = self.run(&["startvm", &vm, "--type", "emergencystop"], 15);
                    self.invalidate();
                    if self.is_running_blocking() && self.vbox_pids().is_empty() && run_quiet("taskkill", &["/F", "/T", "/IM", "VirtualBoxVM.exe"], Duration::from_secs(12)).is_some() {
                        killed += 1;
                    }
                }
            }
        } else {
            for sig in ["-TERM", "-KILL"] {
                if run_quiet("pkill", &[sig, "-f", &format!("VirtualBoxVM.*{}", vm)], Duration::from_secs(10)).is_some() {
                    killed += 1;
                }
                std::thread::sleep(Duration::from_millis(400));
                self.invalidate();
                if !self.is_running_blocking() {
                    break;
                }
            }
        }
        if killed > 0 {
            console_log("SYSTEM", &format!("[anti-stuck] killed {} VirtualBoxVM process(es) for {}", killed, vm));
        }
        self.teardown_com();
        if self.state() == "aborted" {
            let _ = self.run(&["discardstate", &vm], 20);
        }
        self.invalidate();
        std::thread::sleep(Duration::from_millis(1500));
    }

    pub fn kill_global(&self) {
        let mut killed = 0;
        self.teardown_com();
        let procs: &[&str] = if cfg!(windows) { &["VBoxSVC.exe", "VBoxSDS.exe"] } else { &["VBoxSVC", "VBoxXPCOMIPCD", "VBoxSDS"] };
        for p in procs {
            let ok = if cfg!(windows) {
                run_quiet("taskkill", &["/F", "/T", "/IM", p], Duration::from_secs(15)).map(|o| o.status.success()).unwrap_or(false)
            } else {
                run_quiet("pkill", &["-KILL", "-f", p], Duration::from_secs(10)).is_some()
            };
            if ok {
                killed += 1;
            }
        }
        self.force_refresh();
        std::thread::sleep(Duration::from_millis(2500));
        console_log("SYSTEM", &format!("[anti-stuck] killed virtualbox global interface ({} process group(s))", killed));
        self.log("[warn] virtualbox global interface restarted.", "sysmsg");
    }

    pub fn dismiss_crash_dialogs(&self) -> usize {
        crate::winutil::dismiss_crash_dialogs()
    }

    fn cli_put_scancodes(&self, seq: &[u8]) {
        if seq.is_empty() {
            return;
        }
        let vm = self.name();
        let hex: Vec<String> = seq.iter().map(|b| format!("{:02x}", b)).collect();
        let mut args: Vec<&str> = vec!["controlvm", &vm, "keyboardputscancode"];
        args.extend(hex.iter().map(|s| s.as_str()));
        let _ = run_out(&self.cmd(), &args, Duration::from_secs(6));
    }

    fn cli_put_string(&self, text: &str) -> usize {
        let chars: Vec<char> = text.chars().take(4000).collect();
        let vm = self.name();
        let mut done = 0;
        for chunk in chars.chunks(100) {
            let s: String = chunk.iter().collect();
            let to = 8.0 + chunk.len() as f64 * 0.15;
            match run_out(&self.cmd(), &["controlvm", &vm, "keyboardputstring", &s], Duration::from_secs_f64(to)) {
                None => {
                    plog("TYPE", &format!("keyboardputstring chunk timed out after {:.0}s - {} chars left", to, chars.len() - done));
                    return done;
                }
                Some(o) if !o.status.success() => {
                    plog("TYPE", &format!("keyboardputstring rc={}: {}", o.status.code().unwrap_or(-1), crate::util::truncate_chars(String::from_utf8_lossy(&o.stderr).trim(), 160)));
                    return done;
                }
                Some(_) => done += chunk.len(),
            }
        }
        done
    }

    pub fn ensure_com(&self) -> bool {
        if self.cli_input() {
            return true;
        }
        let refresh = self.i.refresh.swap(false, Ordering::Relaxed);
        let have = COM.with(|c| c.borrow().is_some());
        if have && !refresh {
            return true;
        }
        self.teardown_com();
        match ComInput::connect(&self.name()) {
            Ok(s) => {
                COM.with(|c| *c.borrow_mut() = Some(s));
                *self.i.com_fails.lock() = 0;
                plog("COM", "native COM connected (keyboard+mouse live)");
                true
            }
            Err(e) => {
                let mut f = self.i.com_fails.lock();
                *f += 1;
                plog_throttled("com-err", "COM", &format!("native com connect failed: {}", e), 10.0, true);
                if *f >= 3 {
                    *f = 0;
                    drop(f);
                    self.set_cli_input(true);
                    console_log("SYSTEM", "couldn't open VirtualBox's COM interface - switching to the VBoxManage CLI keyboard (mouse needs COM).");
                    self.log("[warn] switched to CLI keyboard - mouse commands need VirtualBox's COM interface.", "err");
                    return true;
                }
                false
            }
        }
    }

    pub fn send_scancodes(&self, seq: &[u8]) {
        if seq.is_empty() {
            return;
        }
        if self.cli_input() {
            self.cli_put_scancodes(seq);
            return;
        }
        let res = COM.with(|c| -> Option<Result<(), String>> {
            let mut b = c.borrow_mut();
            let s = b.as_mut()?;
            let mut chunk_size = 12usize;
            let mut i = 0;
            while i < seq.len() {
                let mut chunk: Vec<u8> = seq[i..(i + chunk_size).min(seq.len())].to_vec();
                let mut sent = false;
                for attempt in 0..14 {
                    match s.put_scancodes(&chunk) {
                        Ok(()) => {
                            sent = true;
                            break;
                        }
                        Err(e) => {
                            let cl = e.to_lowercase();
                            if cl.contains("verr_pdm_no_queue_items") || cl.contains("no_queue") || cl.contains("could not send all scan codes") || cl.contains("-2135228411") {
                                std::thread::sleep(Duration::from_secs_f64(0.04 + attempt as f64 * 0.03));
                                if attempt >= 6 && chunk_size > 4 {
                                    chunk_size = 4;
                                    chunk.truncate(4);
                                }
                                continue;
                            }
                            return Some(Err(e));
                        }
                    }
                }
                if !sent {
                    plog_throttled("kbq", "TYPE", "vm keyboard buffer is saturated - slowing typing down", 10.0, false);
                    break;
                }
                i += chunk.len();
                if seq.len() > chunk_size {
                    std::thread::sleep(Duration::from_millis(12));
                }
            }
            Some(Ok(()))
        });
        match res {
            None => self.cli_put_scancodes(seq),
            Some(Ok(())) => {}
            Some(Err(e)) => {
                plog("COM", &format!("keyboard COM error: {} - falling back to the CLI for this command", e));
                self.force_refresh();
                self.cli_put_scancodes(seq);
            }
        }
    }

    pub fn press(&self, seq: &[u8]) {
        self.send_scancodes(seq);
    }
    pub fn release(&self, seq: &[u8]) {
        self.send_scancodes(&break_seq(seq));
    }
    pub fn tap(&self, seq: &[u8]) {
        self.press(seq);
        self.release(seq);
    }
    pub fn release_all_mods(&self) {
        self.send_scancodes(RELEASE_ALL_MODS);
    }

    pub fn type_text(&self, text: &str, td: f64, layout: &str, tick: &dyn Fn()) {
        if text.is_empty() {
            return;
        }
        let mut start = 0;
        if self.cli_input() {
            start = self.cli_put_string(text);
            if start >= text.chars().count() {
                return;
            }
            if start > 0 {
                plog("TYPE", &format!("falling back to scancodes for the last {} chars", text.chars().count() - start));
            }
        }
        self.release_all_mods();
        for (i, ch) in text.chars().skip(start).enumerate() {
            self.send_scancodes(&crate::keys::type_char_seq(&ch.to_string(), layout));
            std::thread::sleep(Duration::from_secs_f64(td));
            if i % 40 == 0 {
                tick();
            }
        }
        self.release_all_mods();
        if text.chars().count() > 60 {
            plog("TYPE", &format!("typed {} chars", text.chars().count()));
        }
    }

    fn mouse_unavailable(&self, why: &str) {
        let mut t = self.i.warn_t.lock();
        if now() - *t < 60.0 {
            return;
        }
        *t = now();
        drop(t);
        let hint = if cfg!(windows) { "VirtualBox's COM interface couldn't be opened" } else { "on Linux/macOS the Rust build drives the keyboard through VBoxManage only" };
        self.log(&format!("[warn] mouse commands can't reach the VM ({}). Keyboard still works - {}.", crate::util::truncate_chars(why, 120), hint), "err");
        console_log("ERROR", &format!("mouse unavailable: {}", why));
    }

    fn screen(&self) -> (i64, i64) {
        if let Some((t, s)) = *self.i.screen.lock() {
            if now() - t < 10.0 {
                return s;
            }
        }
        let got = self.video_mode();
        let prev = self.i.screen.lock().map(|x| x.1);
        let size = got.filter(|(w, h)| (100..=16384).contains(w) && (100..=16384).contains(h)).or(prev).unwrap_or((1024, 768));
        *self.i.screen.lock() = Some((now(), size));
        size
    }

    pub fn video_mode(&self) -> Option<(i64, i64)> {
        let vm = self.name();
        let o = run_out(&self.cmd(), &["showvminfo", &vm, "--machinereadable"], Duration::from_secs(5))?;
        for line in String::from_utf8_lossy(&o.stdout).lines() {
            if let Some(v) = line.strip_prefix("VideoMode=") {
                let v = v.trim().trim_start_matches('"');
                let mut it = v.split(|c: char| c == ',' || c == '"');
                let w = it.next()?.trim().parse::<i64>().ok()?;
                let h = it.next()?.trim().parse::<i64>().ok()?;
                return Some((w, h));
            }
        }
        None
    }

    fn mouse_pos(&self) -> (i64, i64) {
        let (w, h) = self.screen();
        let p = self.i.mpos.lock().unwrap_or((w / 2, h / 2));
        (p.0.clamp(0, w - 1), p.1.clamp(0, h - 1))
    }

    fn mouse_send(&self, absolute: bool, a: i64, b: i64, dz: i64, buttons: i64) -> Result<bool, String> {
        for attempt in 0..2 {
            let r = COM.with(|c| c.borrow_mut().as_mut().map(|s| if absolute { s.mouse_abs(a, b, dz, buttons) } else { s.mouse_rel(a, b, dz, buttons) }));
            match r {
                None => {
                    if attempt == 0 && !self.cli_input() {
                        self.force_refresh();
                        if self.ensure_com() && !self.cli_input() {
                            continue;
                        }
                    }
                    self.mouse_unavailable(if self.cli_input() { "no mouse connection to the VM (keyboard-only fallback is active)" } else { "no mouse connection to the VM" });
                    return Ok(false);
                }
                Some(Ok(())) => return Ok(true),
                Some(Err(e)) => {
                    if attempt == 0 && !absolute && (e.to_lowercase().contains("mouse") || e.to_lowercase().contains("0x80bb")) {
                        return Err(e);
                    }
                    if attempt == 0 {
                        self.force_refresh();
                        if self.ensure_com() {
                            continue;
                        }
                    }
                    self.mouse_unavailable(&e);
                    return Ok(false);
                }
            }
        }
        Ok(false)
    }

    fn caps(&self) -> (Option<bool>, Option<bool>) {
        COM.with(|c| c.borrow_mut().as_mut().map(|s| s.mouse_caps()).unwrap_or((None, None)))
    }

    pub fn mouse_event(&self, dx: i64, dy: i64, dz: i64, buttons: i64) -> bool {
        let (ab, _rel) = self.caps();
        let go_abs = |me: &VBox| {
            let (x, y) = me.mouse_pos();
            let (w, h) = me.screen();
            let (nx, ny) = ((x + dx).clamp(0, w - 1), (y + dy).clamp(0, h - 1));
            *me.i.mpos.lock() = Some((nx, ny));
            me.mouse_send(true, nx + 1, ny + 1, dz, buttons).unwrap_or(false)
        };
        if ab == Some(true) {
            return go_abs(self);
        }
        match self.mouse_send(false, dx, dy, dz, buttons) {
            Err(_) => go_abs(self),
            Ok(ok) => {
                if ok {
                    let (x, y) = self.mouse_pos();
                    *self.i.mpos.lock() = Some((x + dx, y + dy));
                }
                ok
            }
        }
    }

    pub fn mouse_abs(&self, x: i64, y: i64, buttons: i64) -> bool {
        let (w, h) = self.screen();
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        let (ab, rel) = self.caps();
        let ok = if ab == Some(false) && rel == Some(true) {
            match self.mouse_send(false, -w * 2, -h * 2, 0, 0) {
                Err(_) => self.mouse_send(true, x + 1, y + 1, 0, buttons).unwrap_or(false),
                Ok(_) => match self.mouse_send(false, x, y, 0, buttons) {
                    Err(_) => self.mouse_send(true, x + 1, y + 1, 0, buttons).unwrap_or(false),
                    Ok(v) => v,
                },
            }
        } else {
            self.mouse_send(true, x + 1, y + 1, 0, buttons).unwrap_or(false)
        };
        if ok {
            *self.i.mpos.lock() = Some((x, y));
        }
        ok
    }

    pub fn mouse_click(&self, buttons: i64, count: i64, mouse_delay: f64) -> bool {
        let count = count.clamp(1, 20);
        for i in 0..count {
            if !self.mouse_event(0, 0, 0, buttons) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(30));
            self.mouse_event(0, 0, 0, 0);
            if i + 1 < count {
                std::thread::sleep(Duration::from_secs_f64(mouse_delay.clamp(0.0, 2.0).max(0.05)));
            }
        }
        true
    }

    pub fn mouse_drag(&self, dx: i64, dy: i64) -> bool {
        if !self.mouse_event(0, 0, 0, 1) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
        let steps = 10;
        let (mut done_x, mut done_y) = (0, 0);
        for i in 1..=steps {
            let (tx, ty) = ((dx * i).div_euclid(steps), (dy * i).div_euclid(steps));
            self.mouse_event(tx - done_x, ty - done_y, 0, 1);
            done_x = tx;
            done_y = ty;
            std::thread::sleep(Duration::from_millis(15));
        }
        self.mouse_event(0, 0, 0, 0);
        true
    }
}
