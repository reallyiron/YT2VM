use crate::app::App;
use crate::config::VERSION;
use crate::log::plog;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;

pub static PORT: AtomicU16 = AtomicU16::new(0);

const PULSE: &str = include_str!("../assets/overlays/pulse.html");
const INDEX: &str = include_str!("../assets/overlays/index.html");
const OGCHAT: &str = include_str!("../assets/overlays/ogchat.html");
const CLOCK: &str = include_str!("../assets/overlays/clock.html");
const OBS: &str = include_str!("../assets/overlays/obs.html");
const OBS2: &str = include_str!("../assets/overlays/obs2.html");
const OBSNEW: &str = include_str!("../assets/overlays/obsnew.html");
const OLDOBSNEW: &str = include_str!("../assets/overlays/oldobsnew.html");
const DEBUGCHAT: &str = include_str!("../assets/overlays/debugchat.html");
const ULTRADEBUG: &str = include_str!("../assets/overlays/ultradebug.html");
const STATS: &str = include_str!("../assets/overlays/stats.html");
const FAVICON: &[u8] = include_bytes!("../assets/favicon.ico");

type S = State<Arc<App>>;

fn html(body: String) -> Response {
    let mut r = body.into_response();
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    r
}

fn page(s: &'static str) -> Response {
    html(s.to_string())
}

async fn pulse_feed(State(app): S, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let after: i64 = q.get("after").and_then(|v| v.parse().ok()).unwrap_or(-1);
    let (items, last) = {
        let h = app.hist.lock();
        let v: Vec<Value> = h.items.iter().filter(|m| m.get("id").and_then(|i| i.as_i64()).unwrap_or(0) > after).cloned().collect();
        (v, h.last_id)
    };
    let items: Vec<Value> = items.iter().skip(items.len().saturating_sub(60)).cloned().collect();
    let running: String = app.exec_current.lock().chars().take(120).collect();
    let ov = app.ov.lock();
    Json(json!({
        "items": items, "last": last, "vote": ov.vote_info, "viewers": ov.viewers, "likes": ov.likes,
        "chat_visible": ov.chat_visible, "status": ov.status, "running": running, "queue": app.queue.qsize(),
        "prefix": app.prefix(), "vmstat": app.vm_status_view()
    }))
}

async fn icon(Path(name): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let name = name.strip_suffix(".svg").unwrap_or(&name).to_string();
    match crate::util::overlay_icon_svg(&name, q.get("c").map(|s| s.as_str())) {
        Some(svg) => {
            let mut r = svg.into_response();
            r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("image/svg+xml"));
            r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("max-age=3600"));
            r
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn favicon() -> Response {
    let mut r = FAVICON.into_response();
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("image/x-icon"));
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("max-age=86400"));
    r
}

async fn stats_data(State(app): S) -> Json<Value> {
    let ov = app.ov.lock();
    Json(json!({"uptime": app.uptime_str(), "commands": app.total_cmds.load(Ordering::Relaxed), "failed": app.failed_cmds.load(Ordering::Relaxed),
                "viewers": ov.viewers, "likes": ov.likes}))
}

async fn updates(State(app): S) -> Json<Value> {
    let data: Vec<Value> = app.hist.lock().buffer.drain(..).collect();
    Json(Value::Array(data))
}

async fn debug_data(State(app): S) -> Json<Value> {
    let comstate = if app.vbox.cli_input() { "FALSE" } else { "TRUE" };
    Json(json!({"qsize": app.queue.qsize(), "comstate": comstate, "threads": 0, "rebuild": "0s ago", "failed": app.failed_cmds.load(Ordering::Relaxed)}))
}

async fn history(State(app): S) -> Json<Value> {
    Json(Value::Array(app.hist.lock().items.iter().cloned().collect()))
}

async fn overlay_cfg(State(app): S) -> Json<Value> {
    Json(json!({"scale": app.ov.lock().scale}))
}

async fn status_update(State(app): S) -> Json<Value> {
    let ov = app.ov.lock();
    Json(json!({"status": ov.status, "vote": ov.vote_info, "viewers": ov.viewers, "likes": ov.likes, "chat_visible": ov.chat_visible, "split_mode": ov.split_mode}))
}

async fn flash_json(State(app): S) -> Json<Value> {
    Json(app.ov.lock().flash.clone())
}

async fn vmstatus_json(State(app): S) -> Json<Value> {
    Json(app.vm_status_view())
}

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/", get(|| async { html(INDEX.replace("{{VERSION}}", VERSION)) }))
        .route("/pulse", get(|| async { page(PULSE) }))
        .route("/pulse_feed", get(pulse_feed))
        .route("/vmstatus", get(|| async { page(PULSE) }))
        .route("/vmstatus.json", get(vmstatus_json))
        .route("/clock", get(|| async { page(CLOCK) }))
        .route("/ogchat", get(|| async { page(OGCHAT) }))
        .route("/icons/{name}", get(icon))
        .route("/favicon.ico", get(favicon))
        .route("/obs", get(|| async { page(OBS) }))
        .route("/obs2", get(|| async { page(OBS2) }))
        .route("/obsnew", get(|| async { page(OBSNEW) }))
        .route("/oldobsnew", get(|| async { page(OLDOBSNEW) }))
        .route("/debugchat", get(|| async { page(DEBUGCHAT) }))
        .route("/ultradebug", get(|| async { page(ULTRADEBUG) }))
        .route("/stats", get(|| async { html(STATS.replace("{{VERSION}}", VERSION)) }))
        .route("/stats_data", get(stats_data))
        .route("/updates", get(updates))
        .route("/debug_data", get(debug_data))
        .route("/history", get(history))
        .route("/overlay_cfg", get(overlay_cfg))
        .route("/status_update", get(status_update))
        .route("/flash.json", get(flash_json))
        .with_state(app)
}

pub fn start(app: Arc<App>) {
    let lan = app.cfg.lock().bool("flask_bind_lan", false);
    let host = if lan { "0.0.0.0" } else { "127.0.0.1" };
    let base = crate::config::overlay_port();
    std::thread::Builder::new()
        .name("overlay-server".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() {
                Ok(r) => r,
                Err(e) => {
                    plog("FLASK", &format!("couldn't start the overlay runtime: {}", e));
                    return;
                }
            };
            rt.block_on(async move {
                for port in base..base + 10 {
                    match tokio::net::TcpListener::bind((host, port)).await {
                        Ok(l) => {
                            PORT.store(port, Ordering::Relaxed);
                            plog("FLASK", &format!("overlay server on http://{}:{}", host, port));
                            if port != base {
                                plog("FLASK", &format!("port {} was busy - using {}", base, port));
                            }
                            let _ = axum::serve(l, router(app.clone())).await;
                            return;
                        }
                        Err(e) => plog("FLASK", &format!("port {} unavailable: {}", port, e)),
                    }
                }
                plog("FLASK", "no free port for the overlay server");
            });
        })
        .ok();
}
