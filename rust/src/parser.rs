use crate::app::{clean_name, App};
use crate::log::{append_to_json_log, console_log, plog};
use crate::queue::Action;
use crate::util::{fmt_g, now, payload_is_dangerous, wait_seconds_default};
use once_cell::sync::Lazy;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::atomic::Ordering;

pub static KNOWN_CMDS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    "abs alert allowshell altgr announce autoclose backend ban bans blacklist blockword c changevm clear
clearvotes click closedialog cmd coinflip combo cooldown d dismiss drag enablechat enablecv errors fixscript fixvm flash
forcefixvm k kd key keydown keyup kill killglobal killsvc killtightvnc killvnc ku lc lockdown lowpower m makesnapshot
mclick modhelp move music mute nuke pardon pausechat pausesong pin ping protect purge queue ratelimit rc rclick rebuild
remake2 replay restartnow restartvm resumesong revert revertnow roll run s say scene scroll send settle shout shutdown
skip skipsong slowmode snapshotnow startvm stats stopsong strikes swichsnapshot switchsnapshot t testanticopyright
timeout title trace type unban unlock unlockall unmute uptime vmstatus vmswitch volumedown volumeup votedrop voterandom
votereplay voteshuffle votestop w wait warn whois lclick tob64 eb64 unblock unb64 plugins plugin
help lock screen screenshot teach ai aitask aistart aistop"
        .split_whitespace()
        .collect()
});

pub static TEXT_CMDS: Lazy<HashSet<&'static str>> =
    Lazy::new(|| "say announce flash shout alert pin warn title teach ai aitask".split_whitespace().collect());

pub const HELP_VIEWER: &[(&str, &str)] = &[
    ("!type <text>", "type text into the VM"),
    ("!send <text>", "type text, then press Enter"),
    ("!key <key>", "press one key (enter, tab, f5, esc ...)"),
    ("!combo <a+b>", "press keys together (win+r, ctrl+c)"),
    ("!keydown <key> / !keyup <key>", "hold a key down / release it"),
    ("!click / !rclick / !mclick", "left / right / middle mouse click"),
    ("!move <x> <y> / !abs <x> <y>", "move the mouse by, or to, x y"),
    ("!scroll <n> / !drag <x> <y>", "scroll the wheel / drag the mouse"),
    ("!wait <time>", "pause in a chain - !wait 2, !wait 2s, !wait 500ms"),
    ("!run <cmd> / !cmd <cmd>", "run a program / run a line in CMD"),
    ("!screenshot / !screen / !s", "post a screenshot of the VM to Discord"),
    ("!roll / !coinflip", "roll a dice / flip a coin"),
    ("!revert", "vote to revert the VM (mods revert instantly)"),
    ("!music <url>", "queue a song"),
    ("!skipsong / !pausesong / !resumesong", "vote song controls"),
    ("!ai <message>", "talk to the AI player while it plays"),
    ("!teach <text>", "teach the AI something, e.g. !teach !combo win+r opens the Run box"),
    ("chaining", "join commands with | : !combo win+r | !wait 1 | !send notepad"),
    ("!help", "show this list"),
];
pub const HELP_MOD: &[(&str, &str)] = &[
    ("!ban @user / !unban @user", "ban or unban a user from using commands"),
    ("!timeout @user <min>", "mute a user for some minutes"),
    ("!lock / !unlock", "lock commands to mods only / re-open to everyone"),
    ("!purge", "clear the command queue"),
    ("!slowmode <sec>", "set the viewer cooldown"),
    ("!sendfile + file", "Discord, admins and owner only: put the attached file on the VM desktop"),
    ("!whois @user / !strikes @user", "show / clear a user's status"),
    ("!clearvotes", "clear the active votes"),
    ("!revertnow / !restartnow / !snapshotnow", "run VM maintenance right now"),
    ("!vmstatus / !stats / !queue", "status info"),
    ("!flash <text> / !announce <text>", "show a message on stream"),
    ("!protect", "toggle blocking dangerous VM commands"),
    ("!aitask <task>", "give the AI player a new task"),
    ("!aistart / !aistop", "start or stop the AI player"),
];
pub const HELP_OWNER: &[(&str, &str)] = &[
    ("!tob64 / !eb64", "turn the encoding filter off / on"),
    ("!unblock @user", "remove a user from the encoding filter block list"),
    ("!pausechat / !enablechat", "owner-only chat pause"),
    ("!plugins ...", "manage plugins (list / reload / enable / disable)"),
];

const POWER_CMDS: &[&str] = &[
    "!revert", "!startvm", "!shutdown", "!restartvm", "!switchsnapshot", "!swichsnapshot", "!makesnapshot", "!changevm", "!remake2", "!fixvm",
    "!forcefixvm", "!snapshotnow", "!revertnow", "!restartnow",
];

fn alias(cmd: &str) -> &str {
    match cmd {
        "!c" => "!combo",
        "!k" => "!key",
        "!t" => "!type",
        "!m" => "!move",
        "!d" => "!drag",
        "!w" => "!wait",
        "!kd" => "!keydown",
        "!ku" => "!keyup",
        "!lc" => "!click",
        "!rc" => "!rclick",
        "!s" => "!screenshot",
        "!screen" => "!screenshot",
        x => x,
    }
}

fn split_ws1(s: &str) -> (String, String) {
    let t = s.trim_start();
    match t.find(char::is_whitespace) {
        Some(i) => (t[..i].to_string(), t[i..].trim_start().to_string()),
        None => (t.to_string(), String::new()),
    }
}

pub struct ChainMatch {
    pub start: usize,
    pub name: String,
}

pub fn find_cmd_tokens(msg: &str, p: &str) -> Vec<ChainMatch> {
    let mut out = Vec::new();
    if p.is_empty() {
        return out;
    }
    let mut i = 0;
    while i < msg.len() {
        if !msg.is_char_boundary(i) {
            i += 1;
            continue;
        }
        if !msg[i..].starts_with(p) {
            i += msg[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            continue;
        }
        let ok_before = i == 0 || msg[..i].chars().next_back().map(|c| c.is_whitespace() || c == '|').unwrap_or(true);
        let ns = i + p.len();
        let mut j = ns;
        let mut chars = msg[ns..].char_indices();
        let mut valid = false;
        if let Some((_, c0)) = chars.next() {
            if c0.is_ascii_alphabetic() {
                valid = true;
                j = ns + 1;
                for (off, c) in msg[ns + 1..].char_indices() {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        j = ns + 1 + off + c.len_utf8();
                    } else {
                        break;
                    }
                }
            }
        }
        let ok_after = valid && (j == msg.len() || msg[j..].chars().next().map(|c| c.is_whitespace() || c == '|').unwrap_or(true));
        if ok_before && ok_after {
            out.push(ChainMatch { start: i, name: msg[ns..j].to_string() });
            i = j;
        } else {
            i += msg[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        }
    }
    out
}

pub fn custom_body(v: &Value) -> String {
    let body = match v {
        Value::Object(o) => o.get("value").cloned().unwrap_or(Value::String(String::new())),
        x => x.clone(),
    };
    match body {
        Value::Array(a) => a.iter().map(|x| match x { Value::String(s) => s.clone(), o => o.to_string() }).collect::<Vec<_>>().join(" | "),
        Value::String(s) => s,
        Value::Null => "None".into(),
        o => o.to_string(),
    }
}

pub fn split_chain_with(msg: &str, p: &str, known: &HashSet<String>, custom: &serde_json::Map<String, Value>, depth: u32, trusted: bool) -> Vec<(String, bool)> {
    let mut msg = msg.to_string();
    if trusted && !msg.trim_start().starts_with(p) {
        let mut fixed = Vec::new();
        for piece in msg.split('|') {
            let (w0, _) = split_ws1(piece.trim());
            let mut piece = piece.to_string();
            if !w0.is_empty() && !w0.starts_with(p) && known.contains(&w0.to_lowercase()) {
                let lead_len = piece.len() - piece.trim_start().len();
                piece = format!("{}{}{}", &piece[..lead_len], p, piece.trim_start());
            }
            fixed.push(piece);
        }
        msg = fixed.join("|");
    }
    let mut starts: Vec<usize> = Vec::new();
    let mut text_open = false;
    for m in find_cmd_tokens(&msg, p) {
        let name = m.name.to_lowercase();
        if !known.contains(&name) {
            continue;
        }
        if let Some(&last) = starts.last() {
            if text_open && !msg[last..m.start].contains('|') {
                continue;
            }
        }
        starts.push(m.start);
        text_open = TEXT_CMDS.contains(name.as_str());
    }
    let mut segs = Vec::new();
    for (i, &st) in starts.iter().enumerate() {
        let en = if i + 1 < starts.len() { starts[i + 1] } else { msg.len() };
        let mut seg = msg[st..en].to_string();
        if i + 1 < starts.len() {
            seg = seg.trim_end().to_string();
            if seg.ends_with('|') {
                seg = seg[..seg.len() - 1].trim_end().to_string();
            }
        }
        segs.push(seg);
    }
    let mut out = Vec::new();
    for seg in segs {
        let first = seg.split_whitespace().next().map(|s| s.to_lowercase()).unwrap_or_default();
        if let Some(mc) = custom.get(&first) {
            if depth < 4 {
                let body = custom_body(mc);
                let inner = split_chain_with(&body, p, known, custom, depth + 1, true);
                plog("CHAIN", &format!("macro {} expanded to {} step(s)", first, inner.len()));
                out.extend(inner.into_iter().map(|(s, _)| (s, true)));
            } else {
                plog("CHAIN", &format!("macro {} nested too deep - skipped", first));
            }
        } else {
            out.push((seg, trusted));
        }
    }
    out
}

impl App {
    pub fn known_cmds(&self, p: &str, custom: &serde_json::Map<String, Value>) -> HashSet<String> {
        let mut known: HashSet<String> = KNOWN_CMDS.iter().map(|s| s.to_string()).collect();
        let (style, osname) = {
            let c = self.cfg.lock();
            (c.str("osvote_style", "cmd"), c.str("osvote_cmd", "changevm"))
        };
        if style != "direct" {
            known.insert(osname.to_lowercase());
        }
        for k in custom.keys() {
            if let Some(rest) = k.strip_prefix(p) {
                known.insert(rest.to_lowercase());
            }
        }
        known
    }

    pub fn split_chain(&self, msg: &str) -> Vec<(String, bool)> {
        let p = self.prefix();
        let custom = self.cfg.lock().get("custom_commands").and_then(|v| v.as_object().cloned()).unwrap_or_default();
        let known = self.known_cmds(&p, &custom);
        split_chain_with(msg, &p, &known, &custom, 0, false)
    }

    pub fn command_power_ok(&self, cmd: &str, user: &str, is_admin: bool) -> (bool, String) {
        let cp = self.cfg.lock().get("command_power").and_then(|v| v.get(cmd.to_lowercase())).cloned();
        let Some(cp) = cp.filter(|v| v.as_object().map(|o| !o.is_empty()).unwrap_or(false)) else { return (true, String::new()) };
        let level = cp.get("level").and_then(|v| v.as_str()).unwrap_or("everyone").to_lowercase();
        let clean = clean_name(user);
        if level == "disabled" {
            if self.is_owner_name(&clean, false) {
                return (true, String::new());
            }
            return (false, "command is disabled".into());
        }
        if level.starts_with("admin") && !is_admin {
            return (false, "admins only".into());
        }
        let cd = cp.get("countdown").and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(crate::util::py_float))).unwrap_or(0.0);
        if cd > 0.0 {
            let key = (cmd.to_lowercase(), clean);
            let t = now();
            let mut st = self.st.lock();
            let last = st.cmd_power_last.get(&key).copied().unwrap_or(0.0);
            if t - last < cd {
                return (false, format!("countdown {}s remaining", (cd - (t - last)) as i64));
            }
            st.cmd_power_last.insert(key, t);
        }
        (true, String::new())
    }

    pub fn security_gate(&self, clean_user: &str, cmd: &str, arg: &str, chain_step: bool, trusted: bool) -> (bool, String) {
        let t = now();
        if trusted && chain_step {
            return (true, String::new());
        }
        let (protect, max_type, allow_shell, cd, rl_on, lim) = {
            let c = self.cfg.lock();
            (
                c.bool("protect_vm", false),
                c.i64("max_type_len", 200),
                c.bool("allow_viewer_shell", false),
                c.f64("viewer_cooldown", 1.5),
                c.bool("rate_limit_enabled", true),
                { let l = c.i64("viewer_rate_limit", 7); if l == 0 { 7 } else { l } },
            )
        };
        let arg_len = arg.chars().count() as i64;
        let typey = matches!(cmd, "!type" | "!send" | "!cmd" | "!run" | "!key");
        if chain_step {
            if protect && typey {
                if let Some(hit) = payload_is_dangerous(&format!("{} {}", cmd, arg)) {
                    return (false, format!("blocked term '{}'", hit));
                }
                if arg_len > max_type {
                    return (false, "message too long".into());
                }
            }
            if arg_len > 4000 {
                return (false, "command too long (max 4000 chars)".into());
            }
            return (true, String::new());
        }
        let unlocked = !protect;
        if (cmd == "!cmd" || cmd == "!run") && !unlocked && !trusted && !allow_shell {
            return (false, "shell commands are mod-only".into());
        }
        let is_ai = clean_user == "[ai]";
        let mut st = self.st.lock();
        let cd = if cd.is_nan() { 0.0 } else { cd };
        if cd > 0.0 && !is_ai && t - st.user_last_cmd.get(clean_user).copied().unwrap_or(0.0) < cd {
            return (false, "cooldown".into());
        }
        st.user_last_cmd.insert(clean_user.to_string(), t);
        if rl_on && !is_ai {
            let hits = st.user_cmd_hits.entry(clean_user.to_string()).or_default();
            hits.retain(|h| t - h < 10.0);
            hits.push(t);
            if hits.len() as i64 > lim {
                let n = st.user_strikes.get(clean_user).copied().unwrap_or(0) + 1;
                st.user_strikes.insert(clean_user.to_string(), n);
                if n >= 3 {
                    st.user_strikes.insert(clean_user.to_string(), 0);
                    st.timed_bans.insert(clean_user.to_string(), t + 300.0);
                    drop(st);
                    self.log("[system]", &format!("[ban] {} auto timed out 5m (spam)", clean_user), "sysmsg");
                    return (false, "spam - auto timeout".into());
                }
                return (false, "spam".into());
            }
        }
        if !unlocked && !trusted && typey {
            if let Some(hit) = payload_is_dangerous(&format!("{} {}", cmd, arg)) {
                let n = st.user_strikes.get(clean_user).copied().unwrap_or(0) + 1;
                st.user_strikes.insert(clean_user.to_string(), n);
                return (false, format!("blocked term '{}'", hit));
            }
            if cmd == "!key" && arg.trim().chars().count() == 1 {
                let (mut buf, bts) = st.typed_buf.get(clean_user).cloned().unwrap_or((String::new(), 0.0));
                if t - bts > 8.0 {
                    buf.clear();
                }
                buf.push_str(arg.trim());
                let n = buf.chars().count();
                if n > 40 {
                    buf = buf.chars().skip(n - 40).collect();
                }
                st.typed_buf.insert(clean_user.to_string(), (buf.clone(), t));
                if let Some(hit) = payload_is_dangerous(&buf) {
                    st.typed_buf.insert(clean_user.to_string(), (String::new(), t));
                    return (false, format!("blocked spelled term '{}'", hit));
                }
            }
        }
        if !unlocked && !trusted && arg_len > max_type {
            return (false, "message too long".into());
        }
        if arg_len > 4000 {
            return (false, "command too long (max 4000 chars)".into());
        }
        (true, String::new())
    }

    pub fn help_oneliner(&self) -> String {
        let mut names: Vec<String> = Vec::new();
        let re = regex::Regex::new(r"!\w+").unwrap();
        for (c, _) in HELP_VIEWER {
            for m in re.find_iter(c) {
                let tok = m.as_str().to_string();
                if tok != "!help" && !names.contains(&tok) {
                    names.push(tok);
                }
            }
        }
        format!("Commands: {}  |  chain with |  e.g. !combo win+r | !wait 1 | !send notepad", names.join(" "))
    }

    pub fn send_help(&self, is_admin: bool, is_owner: bool, src: &str) {
        let t = now();
        let key = if src == "discord" { "discord" } else { "local" };
        {
            let mut st = self.st.lock();
            if !is_owner && t - st.help_last.get(key).copied().unwrap_or(0.0) < 20.0 {
                return;
            }
            st.help_last.insert(key.to_string(), t);
        }
        let mut sections: Vec<(&str, &[(&str, &str)])> = vec![("Commands", HELP_VIEWER)];
        if is_admin {
            sections.push(("Mod commands", HELP_MOD));
        }
        if is_owner {
            sections.push(("Owner commands", HELP_OWNER));
        }
        self.log("[announcement]", &self.help_oneliner(), "sysmsg");
        for (title, items) in sections {
            console_log("HELP", &format!("-- {} --", title));
            for (c, d) in items {
                console_log("HELP", &format!("{}  -  {}", c, d));
            }
        }
    }

    fn not_yet(&self, what: &str) {
        let key = format!("notyet:{}", what);
        let t = now();
        let mut st = self.st.lock();
        if t - st.vote_said.get(&key).copied().unwrap_or(0.0) < 60.0 {
            return;
        }
        st.vote_said.insert(key, t);
        drop(st);
        self.log("[system]", &format!("[warn] {} isn't in the Rust build yet - it arrives in a later stage.", what), "sysmsg");
    }

    pub fn handle_mod_command(&self, cmd: &str, arg: &str, user: &str, is_owner: bool) -> bool {
        let a = arg.trim();
        let toks: Vec<&str> = a.split_whitespace().collect();
        let target = toks.first().map(|t| t.replace('@', "").to_lowercase().trim().to_string()).unwrap_or_default();
        let rest = toks.iter().skip(1).cloned().collect::<Vec<_>>().join(" ");
        let flash = |t: &str, k: &str, d: i64| self.send_flash(t, k, d);
        match cmd {
            "!tob64" | "!eb64" => {
                if !is_owner {
                    self.log("[system]", &format!("[warn] {}: only the owner can switch the encoding filter.", user), "sysmsg");
                    return true;
                }
                let off = cmd == "!tob64";
                self.cfg.lock().set("b64_filter", json!(!off));
                self.save_settings();
                if off {
                    flash("encoding filter OFF", "err", 5);
                    self.log("[system]", &format!("[warn] encoding filter turned OFF by {}. !eb64 turns it back on.", user), "sysmsg");
                } else {
                    flash("encoding filter ON", "good", 5);
                    self.log("[system]", &format!("encoding filter turned ON by {}.", user), "sysmsg");
                }
                true
            }
            "!unblock" | "!unb64" => {
                if !target.is_empty() {
                    self.log("[system]", &format!("{} is not on the encoding filter block list.", target), "sysmsg");
                }
                true
            }
            "!ban" => {
                if !target.is_empty() {
                    {
                        let mut st = self.st.lock();
                        st.blacklisted.insert(target.clone());
                        st.timed_bans.remove(&target);
                    }
                    flash(&format!("{} was banned", target), "err", 6);
                    self.log("[system]", &format!("[ban] {} banned by {}", target, user), "sysmsg");
                }
                true
            }
            "!unban" | "!unmute" | "!pardon" => {
                if !target.is_empty() {
                    {
                        let mut st = self.st.lock();
                        st.blacklisted.remove(&target);
                        st.timed_bans.remove(&target);
                    }
                    flash(&format!("{} was unbanned", target), "good", 5);
                    self.log("[system]", &format!("[ban] {} unbanned by {}", target, user), "sysmsg");
                }
                true
            }
            "!timeout" | "!mute" => {
                let mut mins = 5.0;
                if toks.len() > 1 {
                    mins = crate::util::py_float(toks[1]).unwrap_or(5.0);
                    mins = if mins.is_nan() { 5.0 } else { mins.clamp(0.1, 525600.0) };
                }
                if !target.is_empty() {
                    self.st.lock().timed_bans.insert(target.clone(), now() + mins * 60.0);
                    flash(&format!("{} timed out {}m", target, mins as i64), "warn", 6);
                    self.log("[system]", &format!("[ban] {} timed out {}m by {}", target, py_float_str(mins), user), "sysmsg");
                }
                true
            }
            "!blacklist" => {
                if !target.is_empty() {
                    self.st.lock().blacklisted.insert(target);
                }
                true
            }
            "!bans" => {
                let n = {
                    let st = self.st.lock();
                    st.blacklisted.len() + st.timed_bans.len()
                };
                flash(&format!("{} users banned/timed out", n), "info", 5);
                true
            }
            "!warn" => {
                let who = if target.is_empty() { "chat".to_string() } else { format!("@{}", target) };
                flash(&format!("{}: {}", who, if rest.is_empty() { "behave!" } else { &rest }), "warn", 7);
                true
            }
            "!scene" => {
                if !a.is_empty() {
                    self.not_yet("OBS scene control");
                }
                true
            }
            "!shout" => {
                if !a.is_empty() {
                    flash(&a.to_uppercase(), "warn", 8);
                }
                true
            }
            "!alert" => {
                if !a.is_empty() {
                    flash(a, "err", 8);
                }
                true
            }
            "!pin" => {
                if !a.is_empty() {
                    flash(a, "info", 20);
                }
                true
            }
            "!announce" => {
                if !a.is_empty() {
                    self.log("[announcement]", a, "sysmsg");
                }
                true
            }
            "!nuke" => {
                self.clear_history();
                flash("CHAT NUKED", "err", 5);
                true
            }
            "!whois" => {
                if !target.is_empty() {
                    let info = {
                        let st = self.st.lock();
                        let banned = st.blacklisted.contains(&target);
                        let left = (st.timed_bans.get(&target).copied().unwrap_or(0.0) - now()).max(0.0) as i64;
                        let strikes = st.user_strikes.get(&target).copied().unwrap_or(0);
                        let state = if banned { "BANNED".to_string() } else if left > 0 { format!("timeout {}s", left) } else { "ok".to_string() };
                        format!("{}: {}, {} strikes", target, state, strikes)
                    };
                    flash(&info, "info", 8);
                    self.log("[system]", &info, "sysmsg");
                }
                true
            }
            "!cooldown" => {
                if let Some(v) = crate::util::py_float(&target).filter(|v| !v.is_nan()) {
                    let v = v.max(0.0);
                    self.cfg.lock().set("viewer_cooldown", json!(v));
                    self.save_settings();
                    flash(&format!("cooldown set to {}s", py_float_str(v)), "info", 5);
                }
                true
            }
            "!slowmode" => {
                let v = if target.is_empty() { Some(5.0) } else { crate::util::py_float(&target).filter(|v| !v.is_nan()) };
                if let Some(v) = v {
                    let v = v.max(0.0);
                    self.cfg.lock().set("viewer_cooldown", json!(v));
                    self.save_settings();
                    flash(&format!("slowmode {}s", py_float_str(v)), "warn", 6);
                }
                true
            }
            "!queue" => {
                flash("playing: nothing | 0 queued", "info", 7);
                true
            }
            "!purge" => {
                self.clear_commands();
                flash("command queue purged", "warn", 5);
                true
            }
            "!strikes" => {
                if !target.is_empty() {
                    {
                        let mut st = self.st.lock();
                        st.user_strikes.remove(&target);
                        st.timed_bans.remove(&target);
                    }
                    flash(&format!("cleared strikes for {}", target), "good", 5);
                }
                true
            }
            "!blockword" => {
                if !a.is_empty() {
                    crate::util::DANGER_PHRASES.lock().push(a.to_lowercase());
                    flash(&format!("blocked '{}'", a), "warn", 5);
                }
                true
            }
            "!unlockall" | "!protect" => {
                {
                    let mut c = self.cfg.lock();
                    let v = if cmd == "!protect" { !c.bool("protect_vm", false) } else { false };
                    c.set("protect_vm", json!(v));
                }
                self.save_settings();
                let st = if self.cfg.lock().bool("protect_vm", false) { "PROTECTED (dangerous cmds blocked)" } else { "UNLOCKED (everything allowed)" };
                flash(&format!("VM is now {}", st), "warn", 7);
                self.log("[system]", &format!("vm protection -> {}", st), "sysmsg");
                true
            }
            "!killvnc" | "!killtightvnc" => {
                self.not_yet("VNC cleanup (VMware backend)");
                true
            }
            "!altgr" => {
                let mode = target.to_lowercase();
                if !["alt_r", "ctrl_alt", "numpad"].contains(&mode.as_str()) {
                    let cur = self.cfg.lock().str("altgr_mode", "alt_r");
                    flash(&format!("altgr mode is {} (alt_r / ctrl_alt / numpad)", cur), "info", 8);
                    return true;
                }
                self.cfg.lock().set("altgr_mode", json!(mode));
                self.save_settings();
                flash(&format!("altgr mode -> {}", mode), "info", 6);
                true
            }
            "!autoclose" => {
                let v = !self.cfg.lock().bool("auto_close_crash_dialogs", true);
                self.cfg.lock().set("auto_close_crash_dialogs", json!(v));
                self.save_settings();
                flash(&format!("auto-close crash dialogs {}", if v { "ON" } else { "OFF" }), "info", 6);
                true
            }
            "!trace" | "!errors" => {
                let f = self.failed_cmds.load(Ordering::Relaxed);
                self.log("[system]", &format!("{} commands failed since start", f), "sysmsg");
                true
            }
            "!lowpower" => {
                let v = !self.cfg.lock().bool("low_power", false);
                self.cfg.lock().set("low_power", json!(v));
                self.save_settings();
                flash(&format!("low power {}", if v { "ON" } else { "OFF" }), "info", 5);
                true
            }
            "!settle" => {
                match crate::util::py_float(&target).filter(|v| !v.is_nan()) {
                    Some(v) => {
                        let v = v.clamp(0.0, 5.0);
                        self.cfg.lock().set("vmware_settle", json!(v));
                        self.save_settings();
                        flash(&format!("vmware key delay {}x", py_float_str(v)), "info", 5);
                    }
                    None => {
                        let cur = self.cfg.lock().f64("vmware_settle", 1.0);
                        flash(&format!("key delay is {}x", py_float_str(cur)), "info", 5);
                    }
                }
                true
            }
            "!ratelimit" => {
                let v = !self.cfg.lock().bool("rate_limit_enabled", true);
                self.cfg.lock().set("rate_limit_enabled", json!(v));
                self.save_settings();
                flash(&format!("rate limit {}", if v { "ON" } else { "OFF" }), "info", 5);
                true
            }
            "!allowshell" => {
                let v = !self.cfg.lock().bool("allow_viewer_shell", false);
                self.cfg.lock().set("allow_viewer_shell", json!(v));
                self.save_settings();
                flash(&format!("viewer shell access {}", if v { "ON (risky)" } else { "OFF" }), "warn", 7);
                true
            }
            "!vmswitch" => {
                if !a.is_empty() {
                    self.not_yet("switching VMs");
                }
                true
            }
            "!backend" => {
                let b = self.cfg.lock().str("backend", "virtualbox");
                flash(&format!("backend: {}", b), "info", 5);
                true
            }
            "!modhelp" => {
                flash("mod cmds: ban/timeout/whois/slowmode/purge/scene/flash/lockdown/vmstatus/snapshotnow", "info", 12);
                true
            }
            "!skip" => {
                self.not_yet("the music player");
                true
            }
            "!killsvc" | "!killglobal" => {
                let vb = self.vbox.clone();
                std::thread::spawn(move || vb.kill_global());
                flash("restarting vbox interface", "warn", 5);
                true
            }
            "!closedialog" | "!dismiss" => {
                let vb = self.vbox.clone();
                std::thread::spawn(move || vb.dismiss_crash_dialogs());
                flash("closing crash dialogs", "warn", 4);
                true
            }
            "!kill" => {
                let vb = self.vbox.clone();
                std::thread::spawn(move || vb.kill_tasks());
                self.log("[system]", "vbox tasks killed.", "sysmsg");
                true
            }
            "!rebuild" => {
                self.vbox.force_refresh();
                self.log("[system]", "com rebuild queued.", "sysmsg");
                true
            }
            "!vmstatus" => {
                flash(&format!("VM: {}", if self.vbox.is_running() { "running" } else { "stopped" }), "info", 5);
                true
            }
            "!stats" => {
                let v = self.ov.lock().viewers.clone();
                flash(&format!("{} viewers | {} cmds run", v, self.total_cmds.load(Ordering::Relaxed)), "info", 6);
                true
            }
            "!lockdown" | "!lock" => {
                self.chat_paused.store(true, Ordering::Relaxed);
                flash("LOCKED - mods only", "warn", 6);
                self.log("[system]", &format!("commands locked by {} - mods only. !unlock re-opens.", user), "sysmsg");
                true
            }
            "!unlock" => {
                self.chat_paused.store(false, Ordering::Relaxed);
                flash("chat open again", "good", 5);
                true
            }
            "!snapshotnow" => {
                self.trigger_command(Action::new("makesnapshot", "", "[console]"));
                flash("snapshot taken", "good", 4);
                true
            }
            "!revertnow" => {
                self.trigger_command(Action::new("revert", "", "[console]"));
                flash("reverting VM", "warn", 5);
                true
            }
            "!restartnow" => {
                self.trigger_command(Action::new("restartvm", "", "[console]"));
                flash("restarting VM", "warn", 5);
                true
            }
            "!clearvotes" => {
                self.votes.lock().clear();
                flash("votes cleared", "info", 4);
                true
            }
            "!title" => {
                if !a.is_empty() {
                    self.log("[announcement]", a, "sysmsg");
                }
                true
            }
            _ => false,
        }
    }

    pub fn parse_command(&self, msg: &str, user: &str, is_mod: bool, is_owner: bool, src: &str) {
        let pfx = self.prefix();
        if !msg.starts_with(&pfx) {
            return;
        }
        let clean_user = clean_name(user);
        {
            let mut st = self.st.lock();
            if st.blacklisted.contains(&clean_user) {
                return;
            }
            if let Some(&tb) = st.timed_bans.get(&clean_user) {
                if now() < tb {
                    return;
                }
                st.timed_bans.remove(&clean_user);
            }
            let low = msg.to_lowercase();
            if let Some(t) = st.blocked_terms.iter().find(|t| low.contains(t.as_str())) {
                plog("CHAIN", &format!("{}: message dropped by blocked term {:?}", clean_user, t));
                return;
            }
        }
        let steps = self.split_chain(msg);
        if steps.is_empty() {
            return;
        }
        if steps.len() > 1 || steps[0].1 {
            plog("CHAIN", &format!("{}: {} step(s): {}", clean_user, steps.len(), steps.iter().map(|(s, _)| crate::util::truncate_chars(s, 70)).collect::<Vec<_>>().join(" || ")));
        }
        let mut is_owner = is_owner;
        let mut gated_once = false;
        let mut action_chain: Vec<Action> = Vec::new();
        let mut is_admin = false;
        let (osstyle, osname) = {
            let c = self.cfg.lock();
            (c.str("osvote_style", "cmd"), c.str("osvote_cmd", "changevm"))
        };
        for (c, trusted) in steps {
            let (raw_cmd, rest) = split_ws1(c.trim());
            if raw_cmd.is_empty() {
                continue;
            }
            let raw_cmd = raw_cmd.to_lowercase();
            if !raw_cmd.starts_with(&pfx) {
                continue;
            }
            let mut cmd = format!("!{}", &raw_cmd[pfx.len()..]);
            cmd = alias(&cmd).to_string();
            if osstyle != "direct" && cmd == format!("!{}", osname) {
                cmd = "!changevm".into();
            }
            let arg = rest.trim().to_string();
            self.total_cmds.fetch_add(1, Ordering::Relaxed);
            {
                let st = self.st.lock();
                if st.owners.contains(&clean_user) {
                    is_owner = true;
                }
                is_admin = is_owner || is_mod || user == "[console]" || user == "[CONSOLE]" || st.admins.contains(&clean_user);
            }
            if POWER_CMDS.contains(&cmd.as_str()) {
                let (ok, why) = self.command_power_ok(&cmd, user, is_admin);
                if !ok {
                    plog("CHAIN", &format!("{}: {} blocked ({})", clean_user, cmd, why));
                    continue;
                }
            }
            if is_admin && self.handle_mod_command(&cmd, &arg, user, is_owner) {
                continue;
            }
            let music_votes: &[(&str, i64)] = &[
                ("!skipsong", 4), ("!pausesong", 3), ("!stopsong", 2), ("!resumesong", 3), ("!voteshuffle", 4), ("!votereplay", 3), ("!votedrop", 4), ("!voterandom", 3),
            ];
            if let Some((_, n)) = music_votes.iter().find(|(k, _)| *k == cmd) {
                self.process_vote(user, &cmd, *n, is_admin);
                continue;
            }
            if cmd == "!music" && !arg.is_empty() {
                self.not_yet("the music player");
                continue;
            }
            if cmd == "!testanticopyright" && is_owner && !arg.is_empty() {
                self.not_yet("the music player");
                continue;
            }
            if cmd == "!volumeup" || cmd == "!volumedown" {
                if is_mod && !arg.is_empty() && arg.chars().all(|c| c.is_ascii_digit()) {
                    self.trigger_command(Action::new(&cmd, &arg, user));
                }
                continue;
            }
            if cmd == "!pausechat" {
                if is_owner {
                    self.chat_paused.store(true, Ordering::Relaxed);
                    self.log("[system]", "chat has been paused by owner. only owners can send commands.", "sysmsg");
                }
                continue;
            }
            if cmd == "!enablechat" {
                if is_owner {
                    self.chat_paused.store(false, Ordering::Relaxed);
                    self.log("[system]", "chat has been unpaused. everyone can send commands again.", "sysmsg");
                }
                continue;
            }
            if self.chat_paused.load(Ordering::Relaxed) && !is_admin {
                continue;
            }
            let logged = format!("{} {}", cmd, arg).trim().to_string();
            append_to_json_log(crate::config::logs_path(), user, &logged);
            if is_admin {
                append_to_json_log(crate::config::modlogs_path(), user, &logged);
            }
            match cmd.as_str() {
                "!help" => {
                    self.send_help(is_admin, is_owner, src);
                    continue;
                }
                "!screenshot" => {
                    self.not_yet("Discord screenshots");
                    continue;
                }
                "!teach" | "!ai" | "!aitask" | "!aistart" | "!aistop" => {
                    if clean_user != "[ai]" {
                        self.not_yet("the AI player");
                    }
                    continue;
                }
                "!ping" => {
                    self.log("[system]", "pong! chat control is active.", "sysmsg");
                    continue;
                }
                "!uptime" => {
                    let s = (now() - self.start_time) as i64;
                    let (h, m, s) = (s / 3600, (s % 3600) / 60, s % 60);
                    self.log("[system]", &format!("bot uptime: {}h {}m {}s", h, m, s), "sysmsg");
                    continue;
                }
                "!enablecv" => {
                    if is_owner {
                        self.st.lock().changevm_enabled = true;
                    }
                    continue;
                }
                _ => {}
            }
            if self.st.lock().disabled_commands.contains(&cmd) && !is_admin {
                plog("CHAIN", &format!("{}: {} is disabled - step skipped", clean_user, cmd));
                continue;
            }
            if !is_admin {
                let (allow, why) = self.security_gate(&clean_user, &cmd, &arg, gated_once, trusted);
                gated_once = true;
                if !allow {
                    plog("CHAIN", &format!("{}: {} blocked ({})", clean_user, cmd, why));
                    if !why.is_empty() && !why.starts_with("cooldown") {
                        let wk = (clean_user.clone(), why.split(' ').next().unwrap_or("").to_string());
                        let say = {
                            let mut st = self.st.lock();
                            if st.warn_seen.len() > 5000 {
                                st.warn_seen.clear();
                            }
                            if now() - st.warn_seen.get(&wk).copied().unwrap_or(0.0) > 30.0 {
                                st.warn_seen.insert(wk, now());
                                true
                            } else {
                                false
                            }
                        };
                        if say {
                            self.log("[system]", &format!("[warn] blocked {}: {}", clean_user, why), "sysmsg");
                        }
                    }
                    if why.starts_with("cooldown") || why.starts_with("spam") {
                        break;
                    }
                    continue;
                }
            }
            if cmd == "!changevm" {
                self.not_yet("!changevm / OS voting");
                continue;
            }
            if ["!votestop", "!clear", "!switchsnapshot", "!swichsnapshot", "!say", "!fixvm", "!forcefixvm", "!shutdown", "!remake2", "!makesnapshot", "!fixscript"].contains(&cmd.as_str()) {
                if cmd == "!say" && !self.st.lock().say_admin_only {
                    let bad = { let st = self.st.lock(); st.banned_words.iter().any(|w| arg.to_lowercase().contains(w.as_str())) };
                    if !bad {
                        self.log("[announcement]", &arg, "sysmsg");
                    }
                    continue;
                }
                if is_admin {
                    match cmd.as_str() {
                        "!votestop" => self.votes.lock().clear(),
                        "!clear" => self.clear_history(),
                        "!switchsnapshot" | "!swichsnapshot" => {
                            let snaps = self.vbox.snapshots();
                            if snaps.len() > 1 {
                                let cur = self.st.lock().current_snapshot.clone();
                                let next = match snaps.iter().position(|s| *s == cur) {
                                    Some(i) => snaps[(i + 1) % snaps.len()].clone(),
                                    None => snaps[snaps.len() - 1].clone(),
                                };
                                self.save_snapshot_name(&next);
                                self.log("[system]", &format!("switched to snapshot: {}", next), "sysmsg");
                            }
                        }
                        "!makesnapshot" => action_chain.push(Action::new("makesnapshot", &arg, user)),
                        "!say" => self.log("[announcement]", &arg, "sysmsg"),
                        "!fixvm" => action_chain.push(Action::new("fixvm", "", user)),
                        "!shutdown" => action_chain.push(Action::new("shutdown", "", user)),
                        "!remake2" => action_chain.push(Action::new("remake2", "", user)),
                        "!forcefixvm" => action_chain.push(Action::new("forcefixvm", "", user)),
                        "!fixscript" => {
                            self.save_settings();
                            crate::restart_self();
                        }
                        _ => {}
                    }
                } else if cmd == "!forcefixvm" {
                    let need = self.vote_need("restart");
                    self.process_vote(user, &format!("{}forcefixvm", pfx), need, false);
                }
                continue;
            }
            if cmd == "!restartvm" {
                if is_admin {
                    action_chain.push(Action::new("restartvm", "", user));
                } else {
                    let need = self.vote_need("restart");
                    self.process_vote(user, &format!("{}restartvm", pfx), need, false);
                }
                continue;
            }
            if cmd == "!flash" {
                if is_admin && !arg.is_empty() {
                    self.send_flash(&arg, "info", 6);
                }
                continue;
            }
            if cmd == "!replay" {
                if is_owner {
                    self.not_yet("chat replay");
                }
                continue;
            }
            if cmd == "!revert" {
                if self.st.lock().revert_disabled {
                    self.log("[system]", "[warn] !revert is temporarily disabled while the system recovers.", "sysmsg");
                    continue;
                }
                if is_admin {
                    action_chain.push(Action::new("revert", "", user));
                } else {
                    let need = self.vote_need("revert");
                    self.process_vote(user, &format!("{}revert", pfx), need, false);
                }
                continue;
            }
            if cmd == "!plugins" || cmd == "!plugin" {
                if is_owner {
                    self.not_yet("plugins (Rhai)");
                }
                continue;
            }
            const VALID: &[&str] = &[
                "!run", "!startvm", "!type", "!send", "!key", "!combo", "!keydown", "!keyup", "!move", "!abs", "!click", "!rclick", "!mclick", "!scroll", "!drag",
                "!wait", "!cmd", "!roll", "!coinflip",
            ];
            if VALID.contains(&cmd.as_str()) {
                action_chain.push(Action::new(&cmd, &arg, user));
            }
        }
        if !action_chain.is_empty() && !is_admin {
            let (max_wait, max_steps) = {
                let c = self.cfg.lock();
                (c.f64("viewer_chain_max_wait", 10.0), c.i64("viewer_chain_max_steps", 12))
            };
            let mut kept = Vec::new();
            let mut waited = 0.0;
            let mut cut = 0;
            for mut st in action_chain {
                if kept.len() as i64 >= max_steps {
                    cut += 1;
                    continue;
                }
                let b = st.cmd.to_lowercase();
                let b = b.trim_start_matches('!');
                if b == "wait" || b == "w" {
                    let mut w = wait_seconds_default(&st.arg);
                    w = w.min((max_wait - waited).max(0.0));
                    waited += w;
                    if w <= 0.0 {
                        cut += 1;
                        continue;
                    }
                    st.arg = fmt_g(w);
                }
                kept.push(st);
            }
            if cut > 0 || waited >= max_wait {
                plog("CHAIN", &format!("{}: chain trimmed to {} step(s), {}s of waits (viewer limits {} steps / {}s)", clean_user, kept.len(), fmt_g(waited), max_steps, fmt_g(max_wait)));
            }
            action_chain = kept;
        }
        if !action_chain.is_empty() {
            self.trigger_command_chain(action_chain, is_admin);
        }
    }
}

pub fn py_float_str(v: f64) -> String {
    if v.is_finite() && v == v.trunc() && v.abs() < 1e16 {
        format!("{:.1}", v)
    } else {
        format!("{}", v)
    }
}
