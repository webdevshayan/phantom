//! Runtime glue: window construction with the injected chrome, the ad
//! blocker navigation gate, page-load bookkeeping and the phantom://
//! endpoint that carries every command and snapshot. Phantom performs
//! zero telemetry: nothing here talks to the network on its own, and all
//! storage stays inside the Space's own data directory.

use std::sync::Mutex;

use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub mod adblock;
pub mod bridges;
pub mod commands;
pub mod devtools;
pub mod form;
pub mod omnibox;
pub mod prefs;
pub mod restoration;
pub mod search;
pub mod session;
pub mod space;
pub mod tab;
pub mod theme;
pub mod wire;

use commands::Dispatch;
use restoration::SpaceStore;
use session::{LoadRequest, Outcome, SessionState};
use space::Space;

/// The managed core: one session for the running Space behind a lock.
pub struct CoreState {
    session: Mutex<SessionState>,
}

/// The label of the single window the shell builds.
const MAIN_WINDOW: &str = "main";

pub fn run() {
    tauri::Builder::default()
        .register_asynchronous_uri_scheme_protocol("phantom", |ctx, request, responder| {
            let path = request.uri().path().to_string();
            let query = request.uri().query().unwrap_or("").to_string();
            let app = ctx.app_handle().clone();
            let dispatch = {
                let state = app.state::<CoreState>();
                let mut session = state
                    .session
                    .lock()
                    .expect("the session lock is never held across a panic");
                commands::dispatch(&mut session, &path, &query)
            };
            let Dispatch { body, outcome } = dispatch;
            apply_outcome(&app, &outcome);
            let response = tauri::http::Response::builder()
                .status(200)
                .header("Content-Type", "application/octet-stream")
                .header("Access-Control-Allow-Origin", "*")
                .header("Cache-Control", "no-store")
                .body(body)
                .expect("a static response always builds");
            responder.respond(response);
        })
        .on_page_load(|webview, payload| {
            let app = webview.app_handle().clone();
            let outcome = {
                let state = app.state::<CoreState>();
                let mut session = state
                    .session
                    .lock()
                    .expect("the session lock is never held across a panic");
                match payload.event() {
                    PageLoadEvent::Started => session.handle_url_event(payload.url()),
                    PageLoadEvent::Finished => session.handle_page_loaded(payload.url()),
                }
            };
            apply_outcome(&app, &outcome);
        })
        .setup(|app| {
            let space = Space::session();
            let data_root = app
                .path()
                .app_local_data_dir()
                .expect("the platform provides a local data directory")
                .join("phantom");
            let store = SpaceStore::open(&data_root, &space)
                .expect("the Space data directory opens");
            let mut session = SessionState::new(space, store);
            let outcome = session.restore();
            app.manage(CoreState {
                session: Mutex::new(session),
            });
            let window = WebviewWindowBuilder::new(
                app,
                MAIN_WINDOW,
                WebviewUrl::App("index.html".into()),
            )
            .title("Phantom")
            .initialization_script(&bridges::initialization_script())
            .on_navigation(|url| !adblock::enabled() || !adblock::blocks_url(url.as_str()))
            .build()?;
            let _ = window;
            apply_outcome(app.handle(), &outcome);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running phantom");
}

/// Applies one session outcome to the webview: navigation, draft
/// restoration and the wake that repaints the chrome from the fresh
/// snapshot.
fn apply_outcome(app: &AppHandle, outcome: &Outcome) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    match &outcome.load {
        LoadRequest::Url(url) => {
            let target = serde_json::to_string(url).unwrap_or_else(|_| "\"\"".to_string());
            let _ = window.eval(&format!("window.location.assign({target});"));
        }
        LoadRequest::Reload => {
            let _ = window.eval("window.location.reload();");
        }
        LoadRequest::None => {}
    }
    if let Some(fields) = &outcome.restore_form {
        let _ = window.eval(&bridges::form_restore_script(fields));
    }
    if outcome.changed {
        let _ = window.eval("if (window.__phantomWake) { window.__phantomWake(); }");
    }
}
