//! Local docs, route map, and live playground for `espn_sdk`.
//!
//! Loads `ESPN_LEAGUE_ID`, `ESPN_SEASON`, `ESPN_S2`, and `ESPN_SWID` from
//! `.env` in the process working directory or the repo root. Cookie values
//! stay in memory on this process. They are never written to a response,
//! a log line, or the page. ESPN JSON can repeat `SWID` as a `memberId`;
//! those copies are replaced with `[redacted]` before the response is sent.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use espn_sdk::Client;
use serde::Deserialize;
use serde_json::{json, Value};
use tower_http::services::ServeDir;

mod dispatch;

use dispatch::dispatch;

const CATALOG: &str = include_str!(concat!(env!("OUT_DIR"), "/catalog.json"));
const INDEX: &str = include_str!("../static/index.html");
const STYLES: &str = include_str!("../static/styles.css");
const APP: &str = include_str!("../static/app.js");

struct App {
    league_id: Option<u32>,
    season: u16,
    /// Present only when both cookie values parsed.
    client: Option<Client>,
    public: Client,
    auth: &'static str,
    /// Cookie values, used only to strip them from ESPN JSON. Never logged.
    secrets: Vec<String>,
}

#[derive(Deserialize)]
struct Call {
    method: String,
    #[serde(default)]
    params: Value,
}

#[tokio::main]
async fn main() {
    load_env();
    let app = Arc::new(build_app());
    let port: u16 = std::env::var("PLAYGROUND_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8787);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| {
            eprintln!("bind {addr}: {e}");
            std::process::exit(1);
        });
    println!("espn_sdk playground  http://127.0.0.1:{port}");
    println!("auth                {}", app.auth);
    if let Some(id) = app.league_id {
        println!("league_id           {id}");
    }
    println!("season              {}", app.season);
    let static_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static");
    let router = Router::new()
        .route("/", get(index))
        .route("/styles.css", get(css))
        .route("/app.js", get(js))
        .route("/api/catalog", get(catalog))
        .route("/api/session", get(session))
        .route("/api/call", post(call))
        .nest_service("/static", ServeDir::new(static_dir))
        .with_state(app);
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown())
        .await
        .expect("server");
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
}

fn load_env() {
    let _ = dotenvy::dotenv();
    let repo_env = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.env");
    let _ = dotenvy::from_path(repo_env);
}

fn env_nonempty(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|s| !s.is_empty())
}

fn build_app() -> App {
    let season: u16 = env_nonempty("ESPN_SEASON")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let league_id = env_nonempty("ESPN_LEAGUE_ID").and_then(|s| s.parse().ok());
    let s2 = env_nonempty("ESPN_S2");
    let swid = env_nonempty("ESPN_SWID");
    let mut secrets = Vec::new();
    if let Some(s) = &s2 {
        secrets.push(s.clone());
    }
    if let Some(s) = &swid {
        secrets.push(s.clone());
    }
    let public = Client::public().expect("public client");
    let (client, auth) = match (league_id, s2, swid) {
        (Some(id), Some(s2), Some(swid)) => {
            match Client::new(id).and_then(|c| c.with_cookies(&s2, &swid)) {
                Ok(c) => (Some(c), "ok"),
                Err(_) => (None, "invalid"),
            }
        }
        (Some(_), _, _) => (None, "missing"),
        _ => (None, "missing"),
    };
    App {
        league_id,
        season,
        client,
        public,
        auth,
        secrets,
    }
}

async fn index() -> Html<&'static str> {
    Html(INDEX)
}

async fn css() -> Response {
    (
        [(axum::http::header::CONTENT_TYPE, "text/css; charset=utf-8")],
        STYLES,
    )
        .into_response()
}

async fn js() -> Response {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        APP,
    )
        .into_response()
}

async fn catalog() -> Response {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "application/json; charset=utf-8",
        )],
        CATALOG,
    )
        .into_response()
}

async fn session(State(app): State<Arc<App>>) -> Json<Value> {
    Json(json!({
        "league_id": app.league_id,
        "season": app.season,
        "has_cookies": app.client.as_ref().is_some_and(Client::has_cookies),
        "auth": app.auth,
        "bind": "127.0.0.1",
    }))
}

async fn call(State(app): State<Arc<App>>, Json(req): Json<Call>) -> Response {
    let started = Instant::now();
    let result = dispatch(&app, &req.method, &req.params).await;
    let ms = started.elapsed().as_millis();
    let (status, mut body) = match result {
        Ok(value) => (
            StatusCode::OK,
            json!({
                "ok": true,
                "method": req.method,
                "ms": ms,
                "result": value,
            }),
        ),
        Err(CallError::UnknownMethod) => (
            StatusCode::BAD_REQUEST,
            json!({
                "ok": false,
                "error": format!("unknown method {}", req.method),
                "kind": "UnknownMethod",
            }),
        ),
        Err(CallError::NeedsCookies) => (
            StatusCode::FORBIDDEN,
            json!({
                "ok": false,
                "error": "this method needs ESPN_S2 and ESPN_SWID in .env",
                "kind": "NeedsCookies",
            }),
        ),
        Err(CallError::NeedsLeague) => (
            StatusCode::FORBIDDEN,
            json!({
                "ok": false,
                "error": "this method needs ESPN_LEAGUE_ID in .env",
                "kind": "NeedsLeague",
            }),
        ),
        Err(CallError::BadParam(msg)) => (
            StatusCode::BAD_REQUEST,
            json!({
                "ok": false,
                "error": msg,
                "kind": "BadParam",
            }),
        ),
        Err(CallError::Espn(e)) => (
            StatusCode::BAD_GATEWAY,
            json!({
                "ok": false,
                "error": e.to_string(),
                "kind": error_kind(&e),
            }),
        ),
    };
    redact_secrets(&mut body, &app.secrets);
    (status, Json(body)).into_response()
}

fn redact_secrets(value: &mut Value, secrets: &[String]) {
    match value {
        Value::String(s) => {
            for secret in secrets {
                if !secret.is_empty() && s.contains(secret.as_str()) {
                    *s = s.replace(secret.as_str(), "[redacted]");
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                redact_secrets(item, secrets);
            }
        }
        Value::Object(map) => {
            for item in map.values_mut() {
                redact_secrets(item, secrets);
            }
        }
        _ => {}
    }
}

enum CallError {
    UnknownMethod,
    NeedsCookies,
    NeedsLeague,
    BadParam(String),
    Espn(espn_sdk::Error),
}

impl From<espn_sdk::Error> for CallError {
    fn from(e: espn_sdk::Error) -> Self {
        Self::Espn(e)
    }
}

fn error_kind(e: &espn_sdk::Error) -> &'static str {
    use espn_sdk::Error::*;
    match e {
        Unauthorized { .. } => "Unauthorized",
        LeagueNotVisible => "LeagueNotVisible",
        NotFound => "NotFound",
        Forbidden => "Forbidden",
        RateLimited => "RateLimited",
        Status { .. } => "Status",
        Redirect => "Redirect",
        Timeout => "Timeout",
        Connect => "Connect",
        Request => "Request",
        Decode(_) => "Decode",
        InvalidCookies => "InvalidCookies",
        InvalidDateWindow => "InvalidDateWindow",
        InvalidWeekRange => "InvalidWeekRange",
        PageCap { .. } => "PageCap",
        MissingLeagueId => "MissingLeagueId",
    }
}

#[cfg(test)]
mod tests;
