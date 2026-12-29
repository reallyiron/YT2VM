use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::Duration;

const OUT_MAX: u64 = 8 * 1024 * 1024;

pub static VERBOSE: AtomicBool = AtomicBool::new(false);
pub static PRINT: AtomicBool = AtomicBool::new(true);

struct Out {
    tx: SyncSender<String>,
}

static OUT: Lazy<Out> = Lazy::new(|| {
    let (tx, rx) = sync_channel::<String>(20000);
    std::thread::Builder::new().name("log-writer".into()).spawn(move || out_pump(rx)).ok();
    Out { tx }
});

fn out_path() -> std::path::PathBuf {
    crate::config::file(&format!("output_log{}.txt", crate::config::suffix()))
}

fn out_pump(rx: Receiver<String>) {
    while let Ok(first) = rx.recv() {
        let mut batch = vec![first];
        while batch.len() < 1000 {
            match rx.try_recv() {
                Ok(l) => batch.push(l),
                Err(_) => break,
            }
        }
        let blob = batch.join("\n") + "\n";
        if PRINT.load(Ordering::Relaxed) {
            let so = std::io::stdout();
            let mut h = so.lock();
            let _ = h.write_all(blob.as_bytes());
            let _ = h.flush();
        }
        let p = out_path();
        if let Ok(md) = std::fs::metadata(&p) {
            if md.len() > OUT_MAX {
                let old = p.with_extension("old.txt");
                let _ = std::fs::remove_file(&old);
                let _ = std::fs::rename(&p, &old);
            }
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
            let _ = f.write_all(blob.as_bytes());
        }
    }
}

fn thread_name() -> String {
    std::thread::current().name().unwrap_or("thread").chars().take(18).collect()
}

pub fn plog(tag: &str, msg: &str) {
    let now = chrono::Local::now();
    let stamp = now.format("%H:%M:%S%.3f").to_string();
    let head = format!("[{}] [{:<18}] [{:<10}] ", stamp, thread_name(), tag.chars().take(10).collect::<String>());
    let pad = format!("\n{}", " ".repeat(head.len()));
    let mut lines = msg.lines();
    let first = lines.next().unwrap_or("");
    let mut out = format!("{}{}", head, first);
    for l in lines {
        out.push_str(&pad);
        out.push_str(l);
    }
    let _ = OUT.tx.try_send(out);
}

pub fn plog_v(tag: &str, msg: &str) {
    if VERBOSE.load(Ordering::Relaxed) {
        plog(tag, msg);
    }
}

static THROTTLE: Lazy<Mutex<HashMap<String, (f64, String)>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn plog_throttled(key: &str, tag: &str, msg: &str, every: f64, on_change: bool) {
    let now = crate::util::now();
    let mut g = THROTTLE.lock();
    let e = g.entry(key.to_string()).or_insert((0.0, String::new()));
    if now - e.0 >= every || (on_change && e.1 != msg) {
        e.0 = now;
        e.1 = msg.to_string();
        drop(g);
        plog(tag, msg);
    }
}

#[derive(Clone, Debug)]
pub struct ConsoleLine {
    pub level: String,
    pub text: String,
}

pub static CONSOLE: Lazy<Mutex<VecDeque<ConsoleLine>>> = Lazy::new(|| Mutex::new(VecDeque::with_capacity(2000)));

pub fn push_console(level: &str, text: String) {
    let mut g = CONSOLE.lock();
    g.push_back(ConsoleLine { level: level.to_string(), text });
    while g.len() > 2000 {
        g.pop_front();
    }
}

pub fn console_log(level: &str, msg: &str) {
    let now = chrono::Local::now();
    let ts = now.format("%H:%M:%S");
    let line = format!("[{}] [{}] {}", ts, level.to_lowercase(), msg.to_lowercase());
    plog(&level.to_uppercase(), msg);
    push_console(level, line);
    let p = crate::config::server_log_path();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let _ = writeln!(f, "[{} {}] [{}] {}", now.format("%Y-%m-%d"), ts, level.to_lowercase(), msg.to_lowercase());
    }
}

static JLOG: Lazy<Mutex<HashMap<std::path::PathBuf, Vec<Value>>>> = Lazy::new(|| {
    std::thread::Builder::new()
        .name("json-log-writer".into())
        .spawn(|| loop {
            std::thread::sleep(Duration::from_secs(2));
            jlog_flush();
        })
        .ok();
    Mutex::new(HashMap::new())
});

pub fn jlog_flush() {
    let work: HashMap<std::path::PathBuf, Vec<Value>> = std::mem::take(&mut *JLOG.lock());
    for (fp, entries) in work {
        let mut logs: Vec<Value> = std::fs::read_to_string(&fp)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| if let Value::Array(a) = v { Some(a) } else { None })
            .unwrap_or_default();
        logs.extend(entries);
        if logs.len() > 1000 {
            logs.drain(..logs.len() - 1000);
        }
        let text = crate::config::to_json_4(&Value::Array(logs));
        let tmp = fp.with_extension("json.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &fp);
        }
    }
}

fn jlog_add(fp: std::path::PathBuf, entry: Value) {
    let mut g = JLOG.lock();
    let l = g.entry(fp).or_default();
    l.push(entry);
    if l.len() > 2000 {
        l.drain(..l.len() - 1000);
    }
}

fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn append_to_json_log(fp: std::path::PathBuf, user: &str, command: &str) {
    jlog_add(fp, json!({"time": stamp(), "username": user, "command": command}));
}

pub fn log_vote_action(action: &str, user: &str, vote: &str, target: i64, current: i64) {
    let progress = if current != 0 { format!("{}/{}", current, target) } else { target.to_string() };
    jlog_add(crate::config::voteslogs_path(), json!({"time": stamp(), "action": action.to_lowercase(), "user": user, "vote": vote, "progress": progress}));
}

pub fn append_to_all_msgs_log(user: &str, msg: &str) {
    let e = json!({"time": stamp(), "username": user, "message": msg});
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(crate::config::allmsglogs_path()) {
        let _ = writeln!(f, "{}", e);
    }
}
