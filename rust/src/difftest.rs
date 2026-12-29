use serde_json::{json, Value};
use std::io::BufRead;

pub fn run() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            println!("null");
            continue;
        };
        let a = v["a"].as_array().cloned().unwrap_or_default();
        let s = |i: usize| a.get(i).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let out = match v["f"].as_str().unwrap_or("") {
            "split" => {
                let p = s(1);
                let custom = a.get(2).and_then(|c| c.as_object().cloned()).unwrap_or_default();
                let mut known: std::collections::HashSet<String> = crate::parser::KNOWN_CMDS.iter().map(|x| x.to_string()).collect();
                known.insert("changevm".into());
                for k in custom.keys() {
                    if let Some(r) = k.strip_prefix(p.as_str()) {
                        known.insert(r.to_lowercase());
                    }
                }
                let r = crate::parser::split_chain_with(&s(0), &p, &known, &custom, 0, false);
                json!(r.into_iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>())
            }
            "danger" => json!(crate::util::payload_is_dangerous(&s(0))),
            "norm" => json!(crate::util::normalize_payload(&s(0))),
            "typed" => json!(crate::keys::type_char_seq(&s(0), &s(1))),
            "wait" => json!(crate::util::wait_seconds_default(&s(0))),
            "xy" => json!(crate::util::parse_xy(&s(0), a[1].as_i64().unwrap_or(0), a[2].as_i64().unwrap_or(16384)).map(|(x, y)| vec![x, y])),
            "safeint" => json!(crate::util::safe_int(&s(0), None, None, None)),
            "liveparam" => {
                let ts: Vec<u64> = a[2].as_array().map(|x| x.iter().filter_map(|t| t.as_u64()).collect()).unwrap_or_default();
                json!(crate::youtube::live_param(&s(0), &s(1), 3.0, Some([ts[0], ts[1], ts[2], ts[3], ts[4]])))
            }
            "avatar" => json!(crate::util::safe_avatar_url(&s(0))),
            "escape" => json!(crate::util::escape_html(&s(0))),
            "quote" => json!(crate::youtube::py_quote(&s(0))),
            "maint" => {
                let (x, y, z) = crate::exec::maint_messages(&s(0));
                json!([x, y, z, crate::exec::maint_who(&s(1))])
            }
            "icon" => json!(crate::util::overlay_icon_svg(&s(0), a.get(1).and_then(|c| c.as_str()))),
            "parseitem" => {
                let it = crate::youtube::parse_item(&a[0]);
                json!(it.map(|c| json!({"id": c.id, "name": c.author, "img": c.image_url, "owner": c.is_owner, "mod": c.is_mod, "member": c.is_member, "verified": c.is_verified, "msg": c.message})))
            }
            _ => Value::Null,
        };
        println!("{}", out);
    }
}
