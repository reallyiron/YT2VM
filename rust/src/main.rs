#![recursion_limit = "512"]
mod config;
mod keys;
mod log;
mod queue;
mod util;

fn main() {
    let codes = keys::type_char_seq("A", "US");
    log::plog("START", &format!("yt2vm {} codes={:?} port={}", config::VERSION, codes, config::overlay_port()));
    std::thread::sleep(std::time::Duration::from_millis(200));
}
