// Taiwan Rust Service Template / 台灣 Rust 服務共用模板
// Creator: HHHuang. License: MIT.
//
// Copy this repo to start a new service in the series. It already wires:
//   - axum router + bilingual (zh-TW / English) UI skeleton
//   - GET /healthz and /api/health, GET /api/info
//   - systemd socket activation (fd 3 via LISTEN_FDS) or direct bind
//   - bind precedence BIND_ADDR > PORT > 127.0.0.1:8938 (loopback default)
//   - idle exit after IDLE_TIMEOUT_SECS (default 600, 0 = never),
//     via graceful shutdown (in-flight requests finish first)
//   - graceful shutdown on Ctrl-C / SIGTERM; bind failure exits 1 with a
//     clear message instead of panicking (release profile is panic=abort,
//     so a panic would SIGABRT and leave a coredump — see safe-test-run)
//   - mimalloc global allocator (feature "mimalloc", on by default;
//     run with MIMALLOC_PURGE_DELAY=0 — see systemd unit)
// Shared logic lives in crates/service-core; keep service-specific code here.

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use axum::{extract::State, response::Html, routing::get, Json, Router};
use service_core::{bind_from_env, idle_secs_from_env, Activity, Health};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SERVICE: &str = "taiwan-gov-application-portal";
mod catalog;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_PORT: u16 = 8938;
const INDEX: &str = include_str!("index.html");

struct AppState {
    started: Instant,
    activity: Activity,
}

type Shared = Arc<AppState>;

async fn index() -> Html<&'static str> {
    Html(INDEX)
}

async fn healthz(State(st): State<Shared>) -> Json<Health> {
    Json(Health::new(SERVICE, VERSION, st.started, &st.activity))
}

async fn api_info() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "service": SERVICE,
        "version": VERSION,
        "description_zh": "台灣政府申請整合平台：關鍵字與相似申請搜尋、官方連結、申請清單下載、本機進度追蹤；不蒐集個資、不代送申請。",
        "description_en": "Taiwan government application portal: keyword and similar-service search, official links, checklists, local-only progress tracking; no personal data collection, no submission on your behalf.",
        "endpoints": ["/", "/healthz", "/api/health", "/api/info", "/api/catalog?q=", "/api/catalog/{id}", "/api/checklist/{id}", "/api/security"],
        "creator": "HHHuang",
        "license": "MIT",
    }))
}


async fn security_headers(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let mut r = next.run(req).await;
    let h = r.headers_mut();
    h.insert("content-security-policy", "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'".parse().unwrap());
    h.insert("x-content-type-options", "nosniff".parse().unwrap());
    h.insert("x-frame-options", "DENY".parse().unwrap());
    h.insert("referrer-policy", "no-referrer".parse().unwrap());
    h.insert("permissions-policy", "camera=(), microphone=(), geolocation=(), payment=()".parse().unwrap());
    h.insert("cache-control", "no-store".parse().unwrap());
    r
}
#[derive(serde::Deserialize)]
struct CatalogQ { q: Option<String>, category: Option<String> }
async fn catalog_h(axum::extract::Query(p): axum::extract::Query<CatalogQ>) -> Json<serde_json::Value> {
    // Input caps: search terms only; never accept personal data here.
    let q: String = p.q.unwrap_or_default().chars().take(100).collect();
    let cat: String = p.category.unwrap_or_default().chars().take(50).collect();
    let items = catalog::search(&q, &cat);
    Json(serde_json::json!({"schema":"tw-gov-application-catalog/1","count":items.len(),"items":items,
      "note_zh":"僅供找官方管道與準備清單；實際資格、書表、費用、進度以官方網站為準。找不到不代表不存在（cannot_judge）。",
      "note_en":"Discovery and checklist aid only; eligibility, forms, fees and progress are authoritative only on official sites. No match does not mean no service exists (cannot_judge)."}))
}
async fn catalog_one_h(axum::extract::Path(id): axum::extract::Path<String>) -> Result<Json<serde_json::Value>, axum::http::StatusCode> {
    let e = catalog::ENTRIES.iter().find(|e| e.id == id).ok_or(axum::http::StatusCode::NOT_FOUND)?;
    Ok(Json(serde_json::json!({"item":e,"similar":catalog::similar(&id)})))
}
async fn checklist_h(axum::extract::Path(id): axum::extract::Path<String>) -> Result<Json<serde_json::Value>, axum::http::StatusCode> {
    let e = catalog::ENTRIES.iter().find(|e| e.id == id).ok_or(axum::http::StatusCode::NOT_FOUND)?;
    Ok(Json(serde_json::json!({"schema":"tw-gov-application-checklist/1","id":e.id,"title_zh":e.title_zh,
      "official_url":e.official_url,"auth_zh":e.auth_zh,"documents_zh":e.documents_zh,"steps_zh":e.steps_zh,
      "progress_zh":e.progress_zh,"security_zh":"勿在本平台輸入身分證字號、憑證密碼、健保卡號或上傳證件；只在官方網站驗證與送件。"})))
}
async fn security_h() -> Json<serde_json::Value> {
    Json(serde_json::json!({"schema":"tw-gov-portal-security/1","security_first":true,
      "collects_personal_data":false,"stores_credentials":false,"submits_applications":false,
      "progress_tracking":"browser localStorage only; export/import is client-side",
      "official_links_only":"https .gov.tw","bind":"127.0.0.1 by default; external deployment requires authentication, TLS and agency authorization",
      "headers":["CSP","nosniff","frame DENY","no-referrer","permissions-policy","no-store"],
      "cannot_judge":"查無結果不代表服務不存在；資格與進度以官方為準"}))
}

fn router(state: Shared) -> Router {
    let activity_state = state.clone();
    Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h))
        .route("/", get(index))
        .route("/healthz", get(healthz))
        .route("/api/health", get(healthz))
        .route("/api/info", get(api_info))
        .route("/api/catalog", get(catalog_h))
        .route("/api/catalog/{id}", get(catalog_one_h))
        .route("/api/checklist/{id}", get(checklist_h))
        .route("/api/security", get(security_h))
        .layer(axum::middleware::from_fn(
            move |req: axum::extract::Request, next: axum::middleware::Next| {
                let st = activity_state.clone();
                async move {
                    st.activity.touch();
                    next.run(req).await
                }
            },
        ))
        .layer(axum::middleware::from_fn(security_headers))
        .with_state(state)
}

/// systemd socket activation passes the listening socket as fd 3.
/// Returns None when not socket-activated (caller binds directly).
#[cfg(unix)]
fn socket_activated_listener() -> Option<Result<tokio::net::TcpListener, String>> {
    if std::env::var("LISTEN_FDS")
        .map(|v| v == "0")
        .unwrap_or(true)
    {
        return None;
    }
    use std::os::unix::io::FromRawFd;
    // SAFETY: systemd guarantees fd 3 is the listening socket when
    // LISTEN_FDS >= 1; ownership transfers to the TcpListener exactly once.
    let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
    Some(
        std_listener
            .set_nonblocking(true)
            .map_err(|e| format!("socket-activation listener: {e}"))
            .and_then(|()| {
                tokio::net::TcpListener::from_std(std_listener)
                    .map_err(|e| format!("socket-activation listener: {e}"))
            }),
    )
}

#[cfg(not(unix))]
fn socket_activated_listener() -> Option<Result<tokio::net::TcpListener, String>> {
    None
}

async fn shutdown_signal(state: Shared, idle_secs: u64) {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    let idle = async {
        if idle_secs == 0 {
            std::future::pending::<()>().await;
        }
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            if state.activity.should_exit(idle_secs) {
                eprintln!("idle {idle_secs}s, graceful exit for socket activation");
                return;
            }
        }
    };

    tokio::select! {
        _ = ctrl_c => eprintln!("Ctrl-C received, graceful shutdown"),
        _ = terminate => eprintln!("SIGTERM received, graceful shutdown"),
        _ = idle => {}
    }
}


// ---- Batch C flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "範本預設不含 GIS 圖磚，PMTiles 明示 cannot_judge，衍生服務依適用性整合",
        "pmtiles_note_en": "Template ships no GIS tiles by default; PMTiles declared cannot_judge, derived services integrate where applicable",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}

#[tokio::main]
async fn main() {
    let state: Shared = Arc::new(AppState {
        started: Instant::now(),
        activity: Activity::new(),
    });
    let app = router(state.clone());

    let listener = match socket_activated_listener() {
        Some(Ok(l)) => l,
        Some(Err(e)) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
        None => {
            let addr = bind_from_env(DEFAULT_PORT);
            match tokio::net::TcpListener::bind(&addr).await {
                Ok(l) => l,
                Err(e) => {
                    // Graceful, no panic: with panic=abort a bind panic is a
                    // SIGABRT coredump (e.g. test-launching while the systemd
                    // .socket already holds the port). Say what to do instead.
                    eprintln!(
                        "error: cannot bind {addr}: {e} \
                         (address already in use or invalid; if a systemd .socket \
                         holds this port, use the running service or stop the \
                         .socket unit; otherwise set BIND_ADDR or PORT to a free address)"
                    );
                    std::process::exit(1);
                }
            }
        }
    };
    eprintln!(
        "{SERVICE} {VERSION} listening on {:?}",
        listener.local_addr()
    );

    let idle_secs = idle_secs_from_env();
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(state, idle_secs))
        .await
    {
        eprintln!("error: server failed: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> Shared {
        Arc::new(AppState {
            started: Instant::now(),
            activity: Activity::new(),
        })
    }

    #[tokio::test]
    async fn healthz_ok() {
        let Json(h) = healthz(State(state())).await;
        assert_eq!(h.status, "ok");
        assert_eq!(h.service, SERVICE);
        assert_eq!(h.version, VERSION);
    }

    #[tokio::test]
    async fn info_is_bilingual() {
        let Json(v) = api_info().await;
        assert!(v["description_zh"].as_str().unwrap().contains("政府申請"));
        assert!(v["description_en"].as_str().unwrap().contains("government application"));
        assert_eq!(v["creator"], "HHHuang");
    }

    #[test]
    fn index_has_both_languages_and_no_logo() {
        assert!(INDEX.contains("繁體中文") && INDEX.contains("English"));
        assert!(INDEX.contains("data-i18n"));
        assert!(!INDEX.to_lowercase().contains("logo"));
    }

    #[test]
    fn router_builds() {
        let _ = router(state());
    }
}
