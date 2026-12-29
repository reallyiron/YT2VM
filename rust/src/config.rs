use crate::log::plog;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn app_dir() -> PathBuf {
    if let Ok(d) = std::env::var("YT2VM_HOME") {
        let p = PathBuf::from(d);
        if p.is_dir() {
            return p;
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .filter(|d| d.is_dir())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

pub static INSTANCE_ID: Lazy<u32> = Lazy::new(|| {
    let mut id = 1u32;
    for a in std::env::args() {
        if a == "--multistream" {
            id = 2;
        } else if let Some(rest) = a.strip_prefix("--multistream") {
            if let Ok(n) = rest.parse::<u32>() {
                id = n + 1;
            }
        }
    }
    id
});

pub fn is_multistream() -> bool {
    *INSTANCE_ID > 1
}

pub fn suffix() -> String {
    let id = *INSTANCE_ID;
    if id > 2 {
        format!("_multi{}", id - 1)
    } else if id == 2 {
        "_multi".to_string()
    } else {
        String::new()
    }
}

pub fn overlay_port() -> u16 {
    std::env::var("YT2VM_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(5000 + *INSTANCE_ID as u16 - 1)
}

pub fn file(name: &str) -> PathBuf {
    app_dir().join(name)
}

pub fn settings_path() -> PathBuf {
    file(&format!("settings{}.json", suffix()))
}
pub fn snap_path() -> PathBuf {
    file(&format!("snapshot{}.txt", suffix()))
}
pub fn logs_path() -> PathBuf {
    file(&format!("logs{}.json", suffix()))
}
pub fn modlogs_path() -> PathBuf {
    file(&format!("modlogsandownerlogs{}.json", suffix()))
}
pub fn allmsglogs_path() -> PathBuf {
    file(&format!("allmsglogs{}.json", suffix()))
}
pub fn voteslogs_path() -> PathBuf {
    file(&format!("voteslogs{}.json", suffix()))
}
pub fn stats_path() -> PathBuf {
    file(&format!("stats{}.json", suffix()))
}
pub fn server_log_path() -> PathBuf {
    file(&format!("server_log{}.txt", suffix()))
}

pub fn scene(base: &str) -> String {
    if is_multistream() {
        format!("{}2", base)
    } else {
        base.to_string()
    }
}

pub fn defaults(default_vm: &str, vbox_path: &str) -> Map<String, Value> {
    let v = json!({
        "youtube_url": "", "vm_name": default_vm, "vbox_path": vbox_path, "auto_start": false,
        "enable_chat": true, "strict_live_check": true, "keyboard_layout": "US", "command_prefix": "!",
        "stats_interval": 15, "typing_speed": 0.015, "key_delay": 0.015, "mouse_delay": 0.005,
        "enable_starting_scene": true, "app_name": "YT2VM", "ultra_speed": false, "osvoting_enabled": false, "ui_theme": "original",
        "auto_recover": true, "low_power": false, "snippets": [], "sound_sources": [], "backend": "virtualbox", "allow_viewer_shell": false,
        "protect_vm": false, "rate_limit_enabled": true, "use_customtkinter": false, "use_ttkbootstrap": true, "viewer_cooldown": 1.5,
        "viewer_rate_limit": 7, "max_type_len": 200, "flask_bind_lan": false, "vmx_path": "", "vnc_keymap": "us", "vmware_settle": 1.0,
        "vnc_host": "127.0.0.1", "auto_kill_vnc": true, "altgr_mode": "alt_r",
        "custom_commands": {},
        "b64_filter": true, "discord_enabled": false, "discord_mode": "crossplay",
        "discord_guild_id": "", "discord_channel_id": "", "discord_log_channel_id": "",
        "discord_owner_ids": "", "discord_screens": true, "discord_log_all": true,
        "plugins_enabled": {}, "plugin_settings": {}, "plugin_market_autoload": true, "plugin_owner_keys": {}, "update_mode": "auto", "update_every": "1h",
        "changevm_whitelist": [], "changevm_snapshots": {}, "command_power": {},
        "sendfile_enabled": true, "guest_user": "", "sendfile_dir": "", "sendfile_max_mb": 50,
        "osvote_cmd": "changevm", "osvote_style": "cmd", "osvote_needed": 3, "osvote_time": 90, "osvote_cooldown": 300, "changevm_aliases": {},
        "vote_needed_revert": 2, "vote_needed_restart": 2, "vote_time": 60,
        "ui_text_size": 0, "music_queue_max": 8, "relay_port": 8080, "relay_host": "127.0.0.1", "overlay_scale": 1.4,
        "viewer_chain_max_wait": 10, "viewer_chain_max_steps": 12,
        "ai_enabled": false, "ai": {}, "ai_profiles": {}, "obs_scene_guard": true, "vm_programs": {},
        "enc_strikes": 3, "enc_ban_minutes": 60
    });
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

pub fn to_json_4(v: &Value) -> String {
    use serde::Serialize;
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    if v.serialize(&mut ser).is_err() {
        return String::new();
    }
    String::from_utf8(buf).unwrap_or_default()
}

pub fn sanitize(cfg: &mut Map<String, Value>, base: &Map<String, Value>) -> Vec<String> {
    let mut fixed = Vec::new();
    for (k, dv) in base {
        let Some(v) = cfg.get(k).cloned() else { continue };
        let repl: Option<Value> = match dv {
            Value::Bool(_) => {
                if v.is_boolean() {
                    None
                } else {
                    Some(match &v {
                        Value::Number(n) => Value::Bool(n.to_string().trim() == "1"),
                        Value::String(s) => Value::Bool(["1", "true", "yes", "on"].contains(&s.trim().to_lowercase().as_str())),
                        _ => dv.clone(),
                    })
                }
            }
            Value::Number(dn) => {
                if let Value::Number(_) = v {
                    None
                } else {
                    let txt = match &v {
                        Value::String(s) => s.trim().to_string(),
                        _ => String::new(),
                    };
                    let parsed = crate::util::py_float(&txt).filter(|f| f.is_finite());
                    Some(match parsed {
                        Some(f) if dn.is_f64() => json!(f),
                        Some(f) => json!(f.trunc() as i64),
                        None => dv.clone(),
                    })
                }
            }
            Value::String(_) => match &v {
                Value::String(_) => None,
                Value::Null | Value::Object(_) | Value::Array(_) => Some(dv.clone()),
                Value::Bool(b) => Some(Value::String(if *b { "True".into() } else { "False".into() })),
                Value::Number(n) => Some(Value::String(n.to_string())),
            },
            Value::Array(_) => if v.is_array() { None } else { Some(dv.clone()) },
            Value::Object(_) => if v.is_object() { None } else { Some(dv.clone()) },
            Value::Null => None,
        };
        if let Some(r) = repl {
            cfg.insert(k.clone(), r);
            fixed.push(k.clone());
        }
    }
    if !fixed.is_empty() {
        plog("SETTINGS", &format!("repaired settings with the wrong type: {}", fixed.join(", ")));
    }
    fixed
}

pub struct Config {
    pub map: Map<String, Value>,
    pub note: Option<String>,
    bak_t: f64,
}

static SAVE_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

impl Config {
    pub fn load(default_vm: &str, vbox_path: &str) -> Config {
        let mut cfg = defaults(default_vm, vbox_path);
        let base = cfg.clone();
        let mut note = None;
        let sp = settings_path();
        if sp.exists() {
            let mut loaded: Option<Map<String, Value>> = None;
            let bak = PathBuf::from(format!("{}.bak", sp.display()));
            for path in [sp.clone(), bak] {
                if !path.exists() {
                    continue;
                }
                let res = std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).map_err(|e| e.to_string()))
                    .and_then(|v| match v {
                        Value::Object(m) => Ok(m),
                        _ => Err("settings file doesn't hold a JSON object".to_string()),
                    });
                match res {
                    Ok(m) => {
                        if path != sp {
                            plog("SETTINGS", "settings file was damaged - loaded the backup");
                            note = Some("Your settings file was damaged, so the last good copy was loaded.".to_string());
                        }
                        loaded = Some(m);
                        break;
                    }
                    Err(e) => {
                        plog("SETTINGS", &format!("couldn't read {}: {}", path.display(), e));
                        if path == sp {
                            let keep = format!("{}.damaged-{}", sp.display(), chrono::Local::now().format("%Y%m%d-%H%M%S"));
                            if std::fs::copy(&sp, &keep).is_ok() {
                                plog("SETTINGS", &format!("kept the damaged file as {}", keep));
                            }
                        }
                    }
                }
            }
            match loaded {
                Some(m) => {
                    for (k, v) in m {
                        cfg.insert(k, v);
                    }
                    sanitize(&mut cfg, &base);
                    let pfx = cfg.get("command_prefix").and_then(|v| v.as_str()).unwrap_or("!").to_string();
                    if pfx.trim().is_empty() || pfx.chars().any(|c| c.is_whitespace()) || pfx.chars().count() > 3 {
                        cfg.insert("command_prefix".into(), json!("!"));
                    }
                }
                None => {
                    note = Some("Your settings file couldn't be read, so YT2VM started with default settings. The old file was kept next to it.".to_string());
                }
            }
        }
        Config { map: cfg, note, bak_t: 0.0 }
    }

    pub fn save(&mut self) {
        let _g = SAVE_LOCK.lock();
        let sp = settings_path();
        let text = to_json_4(&Value::Object(self.map.clone()));
        if text.is_empty() {
            plog("SETTINGS", "saving settings failed: couldn't encode the settings");
            return;
        }
        let tmp = PathBuf::from(format!("{}.tmp", sp.display()));
        if let Err(e) = std::fs::write(&tmp, text.as_bytes()) {
            plog("SETTINGS", &format!("saving settings failed: {}", e));
            return;
        }
        if sp.exists() && crate::util::now() - self.bak_t > 60.0 && std::fs::copy(&sp, format!("{}.bak", sp.display())).is_ok() {
            self.bak_t = crate::util::now();
        }
        if let Err(e) = std::fs::rename(&tmp, &sp) {
            plog("SETTINGS", &format!("saving settings failed: {}", e));
        }
    }

    pub fn get(&self, k: &str) -> Option<&Value> {
        self.map.get(k)
    }
    pub fn str(&self, k: &str, d: &str) -> String {
        match self.map.get(k) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => d.to_string(),
            Some(v) => v.to_string(),
        }
    }
    pub fn bool(&self, k: &str, d: bool) -> bool {
        match self.map.get(k) {
            Some(Value::Bool(b)) => *b,
            Some(Value::Number(n)) => n.as_f64().map(|f| f != 0.0).unwrap_or(d),
            Some(Value::String(s)) => !s.is_empty(),
            Some(Value::Null) => false,
            Some(Value::Array(a)) => !a.is_empty(),
            Some(Value::Object(o)) => !o.is_empty(),
            None => d,
        }
    }
    pub fn f64(&self, k: &str, d: f64) -> f64 {
        match self.map.get(k) {
            Some(Value::Number(n)) => n.as_f64().unwrap_or(d),
            Some(Value::String(s)) => crate::util::py_float(s).unwrap_or(d),
            Some(Value::Bool(b)) => if *b { 1.0 } else { 0.0 },
            _ => d,
        }
    }
    pub fn i64(&self, k: &str, d: i64) -> i64 {
        let f = self.f64(k, d as f64);
        if f.is_finite() { f.trunc() as i64 } else { d }
    }
    pub fn set(&mut self, k: &str, v: Value) {
        self.map.insert(k.to_string(), v);
    }
}
