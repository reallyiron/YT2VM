use crate::log::plog_throttled;
use once_cell::sync::Lazy;
use parking_lot::Mutex;

pub static LAST_SCENE: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));

pub fn set_scene(name: &str) {
    *LAST_SCENE.lock() = name.to_string();
    plog_throttled(&format!("obs-scene-{}", name), "OBS", &format!("scene -> {} (OBS control arrives in a later Rust stage)", name), 30.0, true);
}
