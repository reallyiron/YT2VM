use crate::app::{clean_name, App};
use crate::log::{append_to_all_msgs_log, console_log, plog, plog_v};
use crate::util::now;
use base64::Engine;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use rand::Rng;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/86.0.4240.183 Safari/537.36 Edg/86.0.622.63,gzip(gfe)";
const M_UA: &str = "Mozilla/5.0 (Linux; Android 6.0; Nexus 5 Build/MRA58N) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.114 Mobile Safari/537.36 Edg/91.0.864.59";
const PAGE_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
const CHAT_KEY: &str = "AIzaSyAO_FJ2SlqU8Q4STEHLGCilw_Y9_11qcW8";

pub fn base() -> String {
    std::env::var("YT2VM_YT_BASE").unwrap_or_else(|_| "https://www.youtube.com".into())
}
fn m_base() -> String {
    std::env::var("YT2VM_YT_BASE").unwrap_or_else(|_| "https://m.youtube.com".into())
}

fn client() -> reqwest::blocking::Client {
    let b = reqwest::blocking::Client::builder().timeout(Duration::from_secs(15)).gzip(true);
    let b = if std::env::var("YT2VM_YT_BASE").is_ok() { b.no_proxy() } else { b };
    b.build().unwrap_or_else(|_| reqwest::blocking::Client::new())
}

fn get_text(url: &str, ua: &str) -> Result<String, String> {
    client().get(url).header("User-Agent", ua).send().and_then(|r| r.text()).map_err(|e| e.to_string())
}

fn vn(mut val: u64) -> Vec<u8> {
    let mut buf = Vec::new();
    while val >> 7 != 0 {
        buf.push(((val & 0xFF) | 0x80) as u8);
        val >>= 7;
    }
    buf.push(val as u8);
    buf
}
fn tp(a: u64, b: u64, ary: &[u8]) -> Vec<u8> {
    let mut v = vn((b << 3) | a);
    v.extend_from_slice(ary);
    v
}
fn rs(a: u64, ary: &[u8]) -> Vec<u8> {
    let mut inner = vn(ary.len() as u64);
    inner.extend_from_slice(ary);
    tp(2, a, &inner)
}
fn nm(a: u64, val: u64) -> Vec<u8> {
    tp(0, a, &vn(val))
}

fn b64url(b: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE.encode(b)
}

pub fn py_quote(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn header(video_id: &str, channel_id: &str) -> String {
    let s1_3 = rs(1, video_id.as_bytes());
    let mut s1_5 = rs(1, channel_id.as_bytes());
    s1_5.extend(rs(2, video_id.as_bytes()));
    let mut s1 = rs(3, &s1_3);
    s1.extend(rs(5, &s1_5));
    let s3 = rs(48687757, &rs(1, video_id.as_bytes()));
    let mut hr = rs(1, &s1);
    hr.extend(rs(3, &s3));
    hr.extend(nm(4, 1));
    b64url(&hr)
}

pub fn live_param(video_id: &str, channel_id: &str, past_sec: f64, ts: Option<[u64; 5]>) -> String {
    let ts = ts.unwrap_or_else(|| {
        let n = now().trunc();
        let mut r = rand::thread_rng();
        let f = |x: f64| (x * 1_000_000.0) as u64;
        [
            f(n - r.gen_range(0.0..3.0)),
            f(n - r.gen_range(0.01..0.99)),
            f(n - past_sec + r.gen_range(0.0..1.0)),
            f(n - r.gen_range(600.0..3600.0)),
            f(n - r.gen_range(0.01..0.99)),
        ]
    });
    let chattype = 1u64;
    let mut body_inner = Vec::new();
    for part in [nm(1, 0), nm(2, 0), nm(3, 0), nm(4, 0), rs(7, b""), nm(8, 0), rs(9, b""), nm(10, ts[1]), nm(11, 3), nm(15, 0)] {
        body_inner.extend(part);
    }
    let mut entity = Vec::new();
    entity.extend(rs(3, header(video_id, channel_id).as_bytes()));
    entity.extend(nm(5, ts[0]));
    entity.extend(nm(6, 0));
    entity.extend(nm(7, 0));
    entity.extend(nm(8, 1));
    entity.extend(rs(9, &body_inner));
    entity.extend(nm(10, ts[2]));
    entity.extend(nm(11, ts[3]));
    entity.extend(nm(13, chattype));
    entity.extend(rs(16, &nm(1, chattype)));
    entity.extend(nm(17, 0));
    entity.extend(rs(19, &nm(1, 0)));
    entity.extend(nm(20, ts[4]));
    let cont = rs(119693434, &entity);
    py_quote(&b64url(&cont))
}

fn client_version() -> String {
    let d = chrono::Local::now() - chrono::Duration::days(1);
    format!("2.{}.01.00", d.format("%Y%m%d"))
}

static CH_EMBED: Lazy<Regex> = Lazy::new(|| Regex::new(r#"\\"channelId\\":\\"(.{24})\\""#).unwrap());
static CH_M: Lazy<Regex> = Lazy::new(|| Regex::new(r#""channelId":"(.{24})""#).unwrap());

pub fn get_channel_id(video_id: &str) -> Result<String, String> {
    let t = get_text(&format!("{}/embed/{}", base(), py_quote(video_id)), UA)?;
    if let Some(c) = CH_EMBED.captures(&t) {
        return Ok(c[1].to_string());
    }
    let t = get_text(&format!("{}/watch?v={}", m_base(), py_quote(video_id)), M_UA)?;
    CH_M.captures(&t).map(|c| c[1].to_string()).ok_or_else(|| format!("Cannot find channel id for video id:{}. This video id seems to be invalid.", video_id))
}

#[derive(Clone, Debug, Default)]
pub struct ChatItem {
    pub id: String,
    pub author: String,
    pub image_url: String,
    pub is_owner: bool,
    pub is_mod: bool,
    pub is_verified: bool,
    pub is_member: bool,
    pub message: String,
    pub kind: String,
    pub timestamp_ms: i64,
    pub amount: String,
}

fn simple_text(v: &Value) -> String {
    v.get("simpleText").and_then(|s| s.as_str()).map(|s| s.to_string()).unwrap_or_else(|| runs_text(v))
}

fn runs_text(v: &Value) -> String {
    let mut out = String::new();
    if let Some(runs) = v.get("runs").and_then(|r| r.as_array()) {
        for r in runs {
            if let Some(e) = r.get("emoji") {
                out.push_str(e.get("shortcuts").and_then(|s| s.get(0)).and_then(|s| s.as_str()).unwrap_or(""));
            } else {
                out.push_str(r.get("text").and_then(|t| t.as_str()).unwrap_or(""));
            }
        }
    }
    out
}

pub fn parse_item(action: &Value) -> Option<ChatItem> {
    let item = action.get("addChatItemAction")?.get("item")?;
    let (kind, r) = item.as_object()?.iter().next()?;
    let kind = match kind.as_str() {
        "liveChatTextMessageRenderer" => "textMessage",
        "liveChatPaidMessageRenderer" => "superChat",
        "liveChatPaidStickerRenderer" => "superSticker",
        "liveChatLegacyPaidMessageRenderer" => "newSponsor",
        "liveChatMembershipItemRenderer" => "newSponsor",
        "liveChatDonationAnnouncementRenderer" => "donation",
        _ => return None,
    };
    let mut c = ChatItem { kind: kind.into(), ..Default::default() };
    c.id = r.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    c.timestamp_ms = r.get("timestampUsec").and_then(|v| v.as_str().and_then(|s| s.parse::<i64>().ok()).or_else(|| v.as_i64())).unwrap_or(0) / 1000;
    c.author = r.get("authorName").and_then(|a| a.get("simpleText")).and_then(|s| s.as_str()).unwrap_or("").to_string();
    let thumbs = r.get("authorPhoto").and_then(|p| p.get("thumbnails")).and_then(|t| t.as_array());
    c.image_url = thumbs.and_then(|t| t.get(1).or_else(|| t.first())).and_then(|t| t.get("url")).and_then(|u| u.as_str()).unwrap_or("").to_string();
    if let Some(badges) = r.get("authorBadges").and_then(|b| b.as_array()) {
        for b in badges {
            let br = &b["liveChatAuthorBadgeRenderer"];
            if let Some(t) = br.get("icon").and_then(|i| i.get("iconType")).and_then(|t| t.as_str()) {
                match t {
                    "VERIFIED" => c.is_verified = true,
                    "OWNER" => c.is_owner = true,
                    "MODERATOR" => c.is_mod = true,
                    _ => {}
                }
            }
            if br.get("customThumbnail").is_some() {
                c.is_member = true;
            }
        }
    }
    c.message = r.get("message").map(runs_text).unwrap_or_default();
    if let Some(a) = r.get("purchaseAmountText") {
        c.amount = simple_text(a);
    }
    Some(c)
}

pub struct LiveChat {
    continuation: Option<String>,
    dat: String,
    http: reqwest::blocking::Client,
    pub alive: bool,
}

impl LiveChat {
    pub fn create(video_id: &str) -> Result<LiveChat, String> {
        std::thread::sleep(Duration::from_millis(100));
        let ch = get_channel_id(video_id)?;
        Ok(LiveChat { continuation: Some(live_param(video_id, &ch, 3.0, None)), dat: String::new(), http: client(), alive: true })
    }

    pub fn get(&mut self) -> Result<Vec<ChatItem>, String> {
        let Some(cont) = self.continuation.clone() else {
            self.alive = false;
            return Err("No Continuation".into());
        };
        let body = json!({"context": {"client": {"visitorData": self.dat, "userAgent": UA, "clientName": "WEB", "clientVersion": client_version()}}, "continuation": cont});
        let url = format!("{}/youtubei/v1/live_chat/get_live_chat?key={}", base(), CHAT_KEY);
        let mut last_err = String::new();
        let mut j: Option<Value> = None;
        for _ in 0..11 {
            match self.http.post(&url).header("User-Agent", UA).json(&body).send().and_then(|r| r.json::<Value>()) {
                Ok(v) => {
                    j = Some(v);
                    break;
                }
                Err(e) => {
                    last_err = e.to_string();
                    std::thread::sleep(Duration::from_secs(2));
                }
            }
        }
        let Some(j) = j else {
            self.alive = false;
            return Err(format!("Exceeded retry count. Last error: {}", last_err));
        };
        if j.get("responseContext").and_then(|r| r.get("errors")).is_some() {
            self.alive = false;
            return Err("The video_id would be wrong, or video is deleted or private.".into());
        }
        if self.dat.is_empty() {
            if let Some(d) = j.get("responseContext").and_then(|r| r.get("visitorData")).and_then(|d| d.as_str()) {
                self.dat = d.to_string();
            }
        }
        let Some(lcc) = j.get("continuationContents").and_then(|c| c.get("liveChatContinuation")) else {
            self.alive = false;
            return Err("Chat data stream is empty.".into());
        };
        let cont = lcc.get("continuations").and_then(|c| c.get(0));
        let meta = cont.and_then(|c| c.get("invalidationContinuationData").or_else(|| c.get("timedContinuationData")).or_else(|| c.get("reloadContinuationData")));
        let Some(meta) = meta else {
            self.alive = false;
            return Err("Received unknown continuation type".into());
        };
        self.continuation = meta.get("continuation").and_then(|c| c.as_str()).map(|s| s.to_string());
        Ok(lcc.get("actions").and_then(|a| a.as_array()).map(|a| a.iter().filter_map(parse_item).collect()).unwrap_or_default())
    }
}

pub fn resolve_live_video_id(url: &str, cache: &Mutex<HashMap<String, String>>) -> Result<String, String> {
    if let Some(v) = cache.lock().get(url) {
        return Ok(v.clone());
    }
    if let Some(rest) = url.split_once("v=").map(|x| x.1) {
        let vid = rest.split('&').next().unwrap_or("").to_string();
        cache.lock().insert(url.to_string(), vid.clone());
        return Ok(vid);
    }
    if let Some(rest) = url.split_once("youtu.be/").map(|x| x.1) {
        let vid = rest.split('?').next().unwrap_or("").to_string();
        cache.lock().insert(url.to_string(), vid.clone());
        return Ok(vid);
    }
    if url.contains('@') || url.contains("channel/") || url.contains("c/") {
        let mut check = url.to_string();
        if !check.starts_with("http") {
            check = format!("{}/{}", base(), check.trim_start_matches('/'));
        }
        let host = check.split("://").nth(1).and_then(|r| r.split('/').next()).unwrap_or("").to_string();
        let test_host = std::env::var("YT2VM_YT_BASE").ok().and_then(|b| b.split("://").nth(1).map(|s| s.trim_end_matches('/').to_string()));
        if !(host.ends_with("youtube.com") || host.ends_with("youtu.be") || Some(host.clone()) == test_host) {
            return Ok(url.to_string());
        }
        if !check.ends_with("live") {
            check = format!("{}/live", check.trim_end_matches('/'));
        }
        let html = get_text(&check, PAGE_UA)?;
        let low = html.to_lowercase();
        if low.contains("consent.youtube.com") || low.contains("captcha") {
            return Ok(url.to_string());
        }
        let pats = [r#"(?i)rel="canonical" href="https://www.youtube.com/watch\?v=([^"]+)""#, r#"(?i)"videoid":"([a-z0-9_-]{11})""#, r#"(?i)watch\?v=([a-z0-9_-]{11})"#];
        for p in pats {
            if let Some(c) = Regex::new(p).unwrap().captures(&html) {
                let vid = c[1].to_string();
                if vid.chars().count() == 11 {
                    cache.lock().insert(url.to_string(), vid.clone());
                    return Ok(vid);
                }
            }
        }
    }
    Ok(url.to_string())
}

pub fn is_video_currently_live(vid: &str) -> bool {
    match get_text(&format!("{}/watch?v={}", base(), vid), PAGE_UA) {
        Ok(h) => !h.to_lowercase().contains("live_stream_offline"),
        Err(_) => true,
    }
}

pub struct RecentIds {
    set: HashSet<String>,
    order: VecDeque<String>,
    cap: usize,
}
impl RecentIds {
    pub fn new(cap: usize) -> Self {
        RecentIds { set: HashSet::new(), order: VecDeque::new(), cap }
    }
    pub fn add(&mut self, x: &str) {
        if self.set.insert(x.to_string()) {
            self.order.push_back(x.to_string());
            while self.order.len() > self.cap {
                if let Some(o) = self.order.pop_front() {
                    self.set.remove(&o);
                }
            }
        }
    }
    pub fn contains(&self, x: &str) -> bool {
        self.set.contains(x)
    }
}

fn transient(msg: &str) -> bool {
    let l = msg.to_lowercase();
    [
        "timed out", "timeout", "readtimeout", "connecttimeout", "writetimeout", "read operation", "connection", "temporarily", "remotedisconnected", "remote_disconnected",
        "goaway", "reset by peer", "econnreset", "429", "500", "502", "503", "504", "handshake", "eof occurred",
    ]
    .iter()
    .any(|k| l.contains(k))
}

impl App {
    pub fn handle_youtube_item(&self, c: &ChatItem) {
        let mut name = c.author.clone();
        let mut clean = clean_name(&name);
        if clean == "nightbot" {
            return;
        }
        let staff = c.is_owner || c.is_mod;
        let (is_owner, is_mod);
        if (clean == "reallybotyt" || clean == "system") && staff {
            name = "[system]".into();
            is_owner = true;
            is_mod = true;
        } else {
            if name.trim_start_matches('@').starts_with('[') {
                name = format!("_{}", name.trim_start_matches('@').trim_matches(|ch| ch == '[' || ch == ']'));
                clean = name.to_lowercase().trim().to_string();
            }
            let st = self.st.lock();
            is_owner = c.is_owner || st.owners.contains(&clean);
            is_mod = is_owner || c.is_mod || st.admins.contains(&clean);
        }
        let shown = c.message.clone();
        let src = if name.starts_with('[') { None } else { Some("youtube") };
        let mut av = String::new();
        if src.is_some() {
            av = Regex::new(r"=s\d+-").unwrap().replace_all(&c.image_url, "=s128-").to_string();
        }
        self.add_to_history(&name, &shown, "user", is_mod, is_owner, src, &av);
        if src.is_some() {
            self.chat_pane_msg(&name, &shown, is_mod, is_owner, "youtube");
        }
        console_log("CHAT", &format!("[youtube] [{}]{}: {}", name, if is_owner { " (owner)" } else if is_mod { " (mod)" } else { "" }, shown));
        append_to_all_msgs_log(&name, &shown);
        let pfx = self.prefix();
        if c.message.to_lowercase().trim().starts_with(&format!("{}forcefixvm", pfx)) {
            let fcn = clean_name(&name);
            let admin = is_mod || is_owner || self.st.lock().admins.contains(&fcn) || self.is_owner_name(&fcn, false);
            if admin {
                if cfg!(windows) {
                    let vm = self.vbox.name();
                    let _ = std::process::Command::new("taskkill").args(["/F", "/FI", &format!("WINDOWTITLE eq *{}*", vm), "/IM", "VirtualBoxVM.exe", "/T"]).output();
                }
                self.clear_commands();
                self.trigger_command(crate::queue::Action::new("!startvm", "", &name));
            } else {
                let need = self.vote_need("restart");
                self.process_vote(&name, &format!("{}forcefixvm", pfx), need, false);
            }
            return;
        }
        if self.listening.load(Ordering::Relaxed) {
            self.parse_command(&c.message, &name, is_mod, is_owner, "youtube");
        }
    }

    pub fn chat_listener_loop(self: Arc<Self>, gen: u64) {
        let cache: Mutex<HashMap<String, String>> = Mutex::new(HashMap::new());
        let mut chat: Option<LiveChat> = None;
        let mut connected_url: Option<String> = None;
        let mut retry_delay = 2u64;
        let mut chat_start = now();
        let mut first_fetch = true;
        let mut is_connected = false;
        let mut first_connect = true;
        let mut processed = RecentIds::new(20000);
        let mut notlive: (String, f64) = (String::new(), 0.0);
        let alive = |me: &App| me.running.load(Ordering::Relaxed) && me.listener_gen.load(Ordering::Relaxed) == gen;
        while alive(&self) {
            let target = self.active_url.lock().clone();
            let force = self.force_connect.swap(false, Ordering::Relaxed);
            if !target.is_empty() && (Some(target.clone()) != connected_url || force) {
                match resolve_live_video_id(&target, &cache) {
                    Ok(vid) if vid.chars().count() == 11 => {
                        let strict = self.cfg.lock().bool("strict_live_check", true);
                        if strict && !is_video_currently_live(&vid) {
                            if notlive.0 != vid || now() - notlive.1 > 120.0 {
                                notlive = (vid.clone(), now());
                                self.log("[system]", &format!("[warn] video {} isn't live yet - retrying every 15s until it is.", vid), "err");
                            }
                            for _ in 0..15 {
                                if !alive(&self) || *self.active_url.lock() != target {
                                    break;
                                }
                                std::thread::sleep(Duration::from_secs(1));
                            }
                            continue;
                        }
                        plog("CHAT", &format!("connecting to youtube chat for video {}", vid));
                        match LiveChat::create(&vid) {
                            Ok(c) => {
                                chat = Some(c);
                                connected_url = Some(target.clone());
                                retry_delay = 2;
                                chat_start = now();
                                first_fetch = true;
                                if !is_connected {
                                    is_connected = true;
                                    self.chat_connected.store(true, Ordering::Relaxed);
                                    self.log("[system]", if first_connect { "connected to yt chat" } else { "successfully connected to yt chat" }, "sysmsg");
                                    first_connect = false;
                                }
                            }
                            Err(e) => {
                                if transient(&e) {
                                    self.log("[system]", &format!("[warn] youtube chat unreachable (timeout). retrying in {}s...", retry_delay), "sysmsg");
                                } else {
                                    console_log("ERROR", &format!("chat init error: {}", e));
                                    self.log("[system]", &format!("[error] chat init error: {}", e), "err");
                                }
                                chat = None;
                                std::thread::sleep(Duration::from_secs(retry_delay));
                                retry_delay = (retry_delay * 2).min(60);
                                if is_connected {
                                    self.log("[system]", "disconnected from yt connecting to stream", "sysmsg");
                                    is_connected = false;
                                    self.chat_connected.store(false, Ordering::Relaxed);
                                }
                                continue;
                            }
                        }
                    }
                    Ok(_) => {
                        std::thread::sleep(Duration::from_secs(2));
                        continue;
                    }
                    Err(e) => {
                        self.log("[system]", &format!("[error] resolve live video error: {}", e), "err");
                        std::thread::sleep(Duration::from_secs(retry_delay));
                        retry_delay = (retry_delay * 2).min(60);
                        continue;
                    }
                }
            }
            if let Some(c) = chat.as_mut() {
                if c.alive {
                    if now() - chat_start > 21600.0 {
                        cache.lock().clear();
                        chat = None;
                        connected_url = None;
                        chat_start = now();
                        continue;
                    }
                    let t0 = now();
                    match c.get() {
                        Ok(items) => {
                            plog_v("CHAT", &format!("fetched {} item(s)", items.len()));
                            if first_fetch {
                                plog("CHAT", &format!("first fetch: skipping {} backlog message(s)", items.len()));
                                first_fetch = false;
                                for it in &items {
                                    processed.add(&it.id);
                                }
                            } else {
                                for it in items.iter() {
                                    if processed.contains(&it.id) {
                                        continue;
                                    }
                                    processed.add(&it.id);
                                    if !self.listening.load(Ordering::Relaxed) {
                                        continue;
                                    }
                                    self.handle_youtube_item(it);
                                }
                            }
                        }
                        Err(e) => {
                            plog("CHAT", &format!("chat fetch failed: {}", e));
                            std::thread::sleep(Duration::from_secs(1));
                        }
                    }
                    let el = now() - t0;
                    if el < 1.0 {
                        std::thread::sleep(Duration::from_secs_f64(1.0 - el));
                    }
                } else {
                    if is_connected {
                        self.log("[system]", "disconnected from yt connecting to stream", "sysmsg");
                        is_connected = false;
                        self.chat_connected.store(false, Ordering::Relaxed);
                    }
                    chat = None;
                    connected_url = None;
                    std::thread::sleep(Duration::from_secs(retry_delay));
                    retry_delay = (retry_delay * 2).min(60);
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        self.chat_connected.store(false, Ordering::Relaxed);
    }

    pub fn stats_loop(self: Arc<Self>) {
        let cache: Mutex<HashMap<String, String>> = Mutex::new(HashMap::new());
        let rv = [
            Regex::new(r#""originalViewCount":"(\d+)""#).unwrap(),
            Regex::new(r#"\{"viewCount":\{"runs":\[\{"text":"([\d,\.]+)""#).unwrap(),
            Regex::new(r#""viewCount":"(\d+)""#).unwrap(),
        ];
        let rl = [Regex::new(r#""likeCount":"(\d+)""#).unwrap(), Regex::new(r#""defaultText":\{"accessibility":\{"accessibilityData":\{"label":"([\d,\.]+) likes"#).unwrap()];
        while self.running.load(Ordering::Relaxed) {
            let interval = self.cfg.lock().f64("stats_interval", 15.0);
            let url = self.active_url.lock().clone();
            if !url.is_empty() && url != "[DEBUG_MODE]" {
                if let Ok(vid) = resolve_live_video_id(&url, &cache) {
                    if vid.chars().count() == 11 {
                        if let Ok(html) = get_text(&format!("{}/watch?v={}", base(), vid), PAGE_UA) {
                            if let Some(c) = rv.iter().find_map(|r| r.captures(&html)) {
                                self.ov.lock().viewers = c[1].replace(',', "");
                            }
                            if let Some(c) = rl.iter().find_map(|r| r.captures(&html)) {
                                self.ov.lock().likes = c[1].replace(',', "");
                            }
                        }
                    }
                }
            }
            let wait = if interval.is_finite() { interval.max(5.0) } else { 15.0 };
            let end = now() + wait;
            while now() < end && self.running.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }
}
