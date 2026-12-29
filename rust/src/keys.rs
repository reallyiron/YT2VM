use once_cell::sync::Lazy;
use serde_json::Value;
use std::collections::HashMap;

pub const DEFAULT_KEYCODES: &str = include_str!("../assets/keycodes.json");

pub struct KeyTables {
    pub raw: HashMap<String, Vec<u8>>,
    pub layouts: HashMap<String, Layout>,
}

#[derive(Default, Clone)]
pub struct Layout {
    pub noshift: HashMap<String, Vec<u8>>,
    pub shift: HashMap<String, Vec<u8>>,
    pub altgr: HashMap<String, Vec<u8>>,
}

fn seq(v: &Value) -> Vec<u8> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).map(|x| x as u8).collect()).unwrap_or_default()
}

fn table(v: Option<&Value>) -> HashMap<String, Vec<u8>> {
    v.and_then(|o| o.as_object()).map(|o| o.iter().map(|(k, v)| (k.clone(), seq(v))).collect()).unwrap_or_default()
}

fn parse(v: &Value) -> Option<KeyTables> {
    let raw = table(v.get("RAW"));
    let mut layouts = HashMap::new();
    for (name, lv) in v.get("LAYOUTS")?.as_object()? {
        layouts.insert(
            name.clone(),
            Layout { noshift: table(lv.get("noshift")), shift: table(lv.get("shift")), altgr: table(lv.get("altgr")) },
        );
    }
    if raw.is_empty() || !layouts.contains_key("US") {
        return None;
    }
    Some(KeyTables { raw, layouts })
}

pub static KEYS: Lazy<KeyTables> = Lazy::new(|| {
    let def: Value = serde_json::from_str(DEFAULT_KEYCODES).expect("built-in keycodes");
    let p = crate::config::file("keycodes.json");
    let loaded = std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let ok = loaded.as_ref().map(|l| l.get("LAYOUTS").is_some() && l.get("RAW").is_some() && l.get("VERSION") == def.get("VERSION")).unwrap_or(false);
    let data = if ok {
        loaded.unwrap()
    } else {
        let _ = std::fs::write(&p, crate::config::to_json_4(&def));
        def.clone()
    };
    parse(&data).or_else(|| parse(&def)).expect("keycode tables")
});

pub fn scancode(name: &str) -> Option<Vec<u8>> {
    KEYS.raw.get(name).cloned().filter(|s| !s.is_empty())
}

pub fn break_seq(seq: &[u8]) -> Vec<u8> {
    seq.iter().map(|&b| if b == 0xE0 || b == 0xE1 { b } else { b | 0x80 }).collect()
}

pub const SHIFT: &[u8] = &[0x2A];
pub const ALTGR: &[u8] = &[0xE0, 0x38];

fn is_upper(c: &str) -> bool {
    let has_cased = c.chars().any(|ch| ch.is_uppercase() || ch.is_lowercase());
    has_cased && !c.chars().any(|ch| ch.is_lowercase())
}

pub fn get_typed_codes(ch: &str, layout: &str) -> (Vec<Vec<u8>>, Vec<u8>) {
    let us = &KEYS.layouts["US"];
    let t = KEYS.layouts.get(layout).unwrap_or(us);
    if let Some(c) = t.shift.get(ch) {
        return (vec![SHIFT.to_vec()], c.clone());
    }
    if let Some(c) = t.altgr.get(ch) {
        return (vec![ALTGR.to_vec()], c.clone());
    }
    if let Some(c) = t.noshift.get(ch) {
        return (vec![], c.clone());
    }
    let lower = ch.to_lowercase();
    if is_upper(ch) {
        if let Some(c) = t.noshift.get(&lower) {
            return (vec![SHIFT.to_vec()], c.clone());
        }
    }
    if lower != ch {
        if let Some(c) = t.noshift.get(&lower) {
            return (vec![SHIFT.to_vec()], c.clone());
        }
    }
    if let Some(c) = t.noshift.get(&lower) {
        return (vec![], c.clone());
    }
    if let Some(c) = us.shift.get(ch) {
        return (vec![SHIFT.to_vec()], c.clone());
    }
    if let Some(c) = us.noshift.get(ch) {
        return (vec![], c.clone());
    }
    if is_upper(ch) {
        if let Some(c) = us.noshift.get(&lower) {
            return (vec![SHIFT.to_vec()], c.clone());
        }
    }
    if let Some(c) = us.noshift.get(&lower) {
        return (vec![], c.clone());
    }
    (vec![], vec![0])
}

fn dead_keys(layout: &str) -> &'static str {
    match layout {
        "DANISH" | "NORWEGIAN" | "SWEDISH" => "\u{b4}`\u{a8}^~",
        "GERMAN" => "^\u{b4}`",
        "FRENCH" => "\u{a8}~`",
        "TURKISH" => "^\u{a8}~`\u{b4}",
        _ => "",
    }
}

pub fn is_dead_key(ch: &str, layout: &str) -> bool {
    let up = layout.to_uppercase();
    let dk = dead_keys(&up);
    if ch.is_empty() || !dk.contains(ch) {
        return false;
    }
    let Some(t) = KEYS.layouts.get(&up) else { return false };
    if up == "FRENCH" && ch == "^" {
        return false;
    }
    t.noshift.contains_key(ch) || t.shift.contains_key(ch) || t.altgr.contains_key(ch)
}

pub fn type_char_seq(ch: &str, layout: &str) -> Vec<u8> {
    let (mods, codes) = get_typed_codes(ch, layout);
    let mut out = Vec::new();
    for m in &mods {
        out.extend_from_slice(m);
    }
    out.extend_from_slice(&codes);
    out.extend(break_seq(&codes));
    for m in mods.iter().rev() {
        out.extend(break_seq(m));
    }
    if is_dead_key(ch, layout) {
        out.extend_from_slice(&[0x39, 0xB9]);
    }
    out
}

pub const RELEASE_ALL_MODS: &[u8] = &[0xAA, 0xB6, 0x9D, 0xE0, 0x9D, 0xB8, 0xE0, 0xB8];
