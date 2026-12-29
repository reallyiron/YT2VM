use once_cell::sync::Lazy;
use parking_lot::Mutex;
use regex::Regex;
use std::collections::{HashMap, VecDeque};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

pub fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn source_label(src: Option<&str>) -> &'static str {
    match src.unwrap_or("").trim().to_lowercase().as_str() {
        "discord" => "Discord",
        "youtube" => "YouTube",
        _ => "",
    }
}

const DIGIT_ZEROS: &[u32] = &[
    0x0660, 0x06F0, 0x07C0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6, 0x0D66, 0x0DE6, 0x0E50, 0x0ED0, 0x0F20, 0x1040, 0x1090, 0x17E0,
    0x1810, 0x1946, 0x19D0, 0x1A80, 0x1A90, 0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0, 0xFF10,
];

fn ascii_digits(s: &str) -> String {
    s.chars()
        .map(|c| {
            let u = c as u32;
            for z in DIGIT_ZEROS {
                if u >= *z && u < z + 10 {
                    return char::from(b'0' + (u - z) as u8);
                }
            }
            c
        })
        .collect()
}

fn py_int_str(s: &str) -> Option<i64> {
    let owned = ascii_digits(s);
    let t = owned.trim();
    if t.is_empty() {
        return None;
    }
    let (sign, body) = match t.as_bytes()[0] {
        b'+' => (1i64, &t[1..]),
        b'-' => (-1i64, &t[1..]),
        _ => (1i64, t),
    };
    if body.is_empty() || body.starts_with('_') || body.ends_with('_') || body.contains("__") {
        return None;
    }
    let digits: String = body.chars().filter(|c| *c != '_').collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse::<i64>().ok().map(|v| v * sign)
}

pub fn py_float(s: &str) -> Option<f64> {
    let owned = ascii_digits(s);
    let t = owned.trim();
    if t.is_empty() {
        return None;
    }
    let low = t.to_ascii_lowercase();
    let body = low.trim_start_matches(['+', '-']);
    if matches!(body, "inf" | "infinity") {
        return Some(if low.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY });
    }
    if body == "nan" {
        return Some(f64::NAN);
    }
    if t.contains("__") || t.starts_with('_') || t.ends_with('_') {
        return None;
    }
    let cleaned: String = t.chars().filter(|c| *c != '_').collect();
    if cleaned.chars().any(|c| !(c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))) {
        return None;
    }
    cleaned.parse::<f64>().ok()
}

pub fn safe_int(val: &str, default: Option<i64>, lo: Option<i64>, hi: Option<i64>) -> Option<i64> {
    let mut n = match py_int_str(val) {
        Some(v) => v,
        None => match py_float(val) {
            Some(f) if f.is_finite() => f.trunc() as i64,
            _ => return default,
        },
    };
    if let Some(l) = lo {
        if n < l {
            n = l;
        }
    }
    if let Some(h) = hi {
        if n > h {
            n = h;
        }
    }
    Some(n)
}

pub fn parse_xy(arg: &str, lo: i64, hi: i64) -> Option<(i64, i64)> {
    let s = arg.replace(',', " ");
    let p: Vec<&str> = s.split_whitespace().collect();
    if p.len() != 2 {
        return None;
    }
    let x = safe_int(p[0], None, Some(lo), Some(hi))?;
    let y = safe_int(p[1], None, Some(lo), Some(hi))?;
    Some((x, y))
}

pub fn wait_seconds(arg: &str, default: f64, cap: f64) -> f64 {
    let s: String = arg.trim().to_lowercase().replace(' ', "");
    if s.is_empty() {
        return default;
    }
    let parsed = if let Some(v) = s.strip_suffix("ms") {
        py_float(v).map(|x| x / 1000.0)
    } else if let Some(v) = s.strip_suffix("sec") {
        py_float(v)
    } else if let Some(v) = s.strip_suffix("secs") {
        py_float(v)
    } else if let Some(v) = s.strip_suffix('s') {
        py_float(v)
    } else if let Some(v) = s.strip_suffix('m') {
        py_float(v).map(|x| x * 60.0)
    } else if let Some(v) = s.strip_suffix("min") {
        py_float(v).map(|x| x * 60.0)
    } else {
        py_float(&s)
    };
    match parsed {
        Some(v) if !v.is_nan() => v.min(cap).max(0.0),
        Some(_) => 0.0,
        None => default,
    }
}

pub fn wait_seconds_default(arg: &str) -> f64 {
    wait_seconds(arg, 0.5, 30.0)
}

pub fn fmt_g(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{:.6}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub static DANGER_PHRASES: Lazy<Mutex<Vec<String>>> = Lazy::new(|| {
    Mutex::new(
        [
            "shutdown", "logoff", "poweroff", "slidetoshutdown", "format ", "diskpart", "bcdedit", "vssadmin", "cipher /w",
            "del /f", "del /q", "rd /s", "rmdir /s", "reg delete", "regdelete", "rundll32", "taskkill", "net user",
            "net localgroup", "wmic ", "powershell -e", "-encodedcommand", "invoke-expression", "iex(", "downloadstring",
            "certutil -urlcache", "bitsadmin /transfer", "mshta ", "attrib +h", "icacls", "takeown", "sc delete",
            "schtasks /create", "wscript", "cscript", "vssadmin delete", "cipher", "fsutil",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
    )
});

pub const IP_GRABBERS: &[&str] = &[
    "iplogger", "grabify", "ipgrabber", "ipinfo", "ifconfig.me", "icanhazip", "whatismyip", "whatismyipaddress", "ipify",
    "ip-api", "ipapi", "freegeoip", "geoip", "iplocation", "iptracker", "ip-tracker", "blasze", "yip.su", "2no.co", "ipstack",
    "ipdata", "showmyip", "myipaddress", "ip-lookup", "iplocator",
];

fn leet(c: char) -> char {
    match c {
        '0' => 'o',
        '1' => 'i',
        '2' => 'z',
        '3' => 'e',
        '4' => 'a',
        '5' => 's',
        '6' => 'g',
        '7' => 't',
        '8' => 'b',
        '9' => 'g',
        '@' => 'a',
        '$' => 's',
        '!' => 'i',
        '|' => 'i',
        '+' => 't',
        x => x,
    }
}

pub fn normalize_payload(text: &str) -> String {
    let mut res: Vec<char> = Vec::new();
    for c in text.to_lowercase().chars() {
        let c = leet(c);
        if c.is_ascii_lowercase() && res.last() != Some(&c) {
            res.push(c);
        }
    }
    res.into_iter().collect()
}

pub fn payload_is_dangerous(text: &str) -> Option<String> {
    let raw = text.to_lowercase();
    let phrases = DANGER_PHRASES.lock().clone();
    for f in &phrases {
        if raw.contains(f.as_str()) {
            return Some(f.clone());
        }
    }
    let norm = normalize_payload(text);
    for f in phrases.iter().map(|s| s.as_str()).chain(IP_GRABBERS.iter().copied()) {
        let nf = normalize_payload(f);
        if !nf.is_empty() && nf.len() >= 4 && norm.contains(&nf) {
            return Some(f.to_string());
        }
    }
    None
}

const AVATAR_HOSTS: &[&str] = &["ggpht.com", "googleusercontent.com", "ytimg.com", "discordapp.com", "discordapp.net", "discord.com"];

pub fn safe_avatar_url(url: &str) -> String {
    let mut u = url.trim().to_string();
    if u.starts_with("//") {
        u = format!("https:{}", u);
    }
    if !u.starts_with("https://") || u.chars().count() > 700 || u.chars().any(|c| c.is_whitespace() || "\"'<>\\`".contains(c)) {
        return String::new();
    }
    let rest = &u["https://".len()..];
    let hostport = rest.split(['/', '?', '#']).next().unwrap_or("");
    let hostport = hostport.rsplit('@').next().unwrap_or("");
    let host = hostport.split(':').next().unwrap_or("").to_lowercase();
    if !AVATAR_HOSTS.iter().any(|h| host == *h || host.ends_with(&format!(".{}", h))) {
        return String::new();
    }
    u
}

type AvatarStore = (HashMap<(String, String), String>, VecDeque<(String, String)>);
static AVATARS: Lazy<Mutex<AvatarStore>> = Lazy::new(|| Mutex::new((HashMap::new(), VecDeque::new())));

pub fn remember_avatar(src: &str, name: &str, url: &str) -> String {
    let u = safe_avatar_url(url);
    let key = (src.to_lowercase(), name.trim_start_matches('@').trim().to_lowercase());
    if key.1.is_empty() {
        return String::new();
    }
    let mut g = AVATARS.lock();
    if !u.is_empty() {
        if g.0.insert(key.clone(), u.clone()).is_some() {
            g.1.retain(|k| k != &key);
        }
        g.1.push_back(key);
        while g.1.len() > 5000 {
            if let Some(old) = g.1.pop_front() {
                g.0.remove(&old);
            }
        }
        return u;
    }
    g.0.get(&key).cloned().unwrap_or_default()
}

static ICONS: Lazy<serde_json::Value> =
    Lazy::new(|| serde_json::from_str(include_str!("../assets/overlay_icons.json")).unwrap_or(serde_json::Value::Null));
static HEX_COLOR: Lazy<Regex> = Lazy::new(|| Regex::new(r"^#?[0-9A-Fa-f]{3,8}$").unwrap());
static SVG_TAG: Lazy<Regex> = Lazy::new(|| Regex::new(r"<svg\b[^>]*>").unwrap());
static FILL_ATTR: Lazy<Regex> = Lazy::new(|| Regex::new(r#"\sfill="[^"]*""#).unwrap());

pub fn overlay_icon_svg(name: &str, color: Option<&str>) -> Option<String> {
    let name = name.trim().to_lowercase();
    let entry = ICONS.get(&name)?;
    let mut svg = entry.get(0)?.as_str()?.to_string();
    let default = entry.get(1).and_then(|v| v.as_str()).map(|s| s.to_string());
    for folder in [crate::config::app_dir().join("assets").join("icons"), crate::config::app_dir().join("icons")] {
        let fp = folder.join(format!("{}.svg", name));
        if let Ok(md) = std::fs::metadata(&fp) {
            if md.is_file() && md.len() < 200_000 {
                if let Ok(s) = std::fs::read_to_string(&fp) {
                    svg = s;
                    break;
                }
            }
        }
    }
    let col = color.map(|s| s.to_string()).filter(|s| !s.is_empty()).or(default);
    if let Some(col) = col {
        if HEX_COLOR.is_match(&col) {
            let col = if col.starts_with('#') { col } else { format!("#{}", col) };
            if let Some(m) = SVG_TAG.find(&svg) {
                let tag = FILL_ATTR.replace_all(m.as_str(), "").to_string();
                let tag = tag.replacen("<svg", &format!("<svg fill=\"{}\"", col), 1);
                svg = format!("{}{}{}", &svg[..m.start()], tag, &svg[m.end()..]);
            }
        }
    }
    Some(svg)
}

pub fn truncate_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
