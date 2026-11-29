//! End-to-end coverage of the command surface: a full browsing session
//! driven through the phantom:// dispatcher, and the restart story where
//! a brand new session picks up everything the previous one persisted.

use phantom_mobile::commands::{dispatch, param, percent_decode};
use phantom_mobile::restoration::SpaceStore;
use phantom_mobile::session::SessionState;
use phantom_mobile::space::Space;
use phantom_mobile::wire::{decode_devtools, decode_snapshot, OVERLAY_NONE, OVERLAY_TABS};

fn shared_store(tag: &str) -> SpaceStore {
    let root = std::env::temp_dir().join(format!("phantom-core-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    SpaceStore::open(&root, &Space::session()).expect("store opens")
}

fn fresh_session(tag: &str) -> SessionState {
    let mut state = SessionState::new(Space::session(), shared_store(tag));
    state.restore();
    state
}

#[test]
fn a_session_survives_a_restart() {
    // One Space directory, two sessions over it.
    let store = shared_store("restart");
    let reopen = || SpaceStore::open(store.root(), &Space::session()).expect("store opens");
    // First run: browse, tweak settings, capture a draft.
    let mut first = SessionState::new(Space::session(), reopen());
    first.restore();
    dispatch(&mut first, "cmd/navigate", "input=example.com");
    dispatch(&mut first, "cmd/navigate", "input=https://example.com/docs");
    dispatch(&mut first, "cmd/engine", "code=3");
    dispatch(&mut first, "cmd/flag", "key=enable_ad_blocker&value=1");
    dispatch(
        &mut first,
        "event/form",
        &format!(
            "raw={}",
            encode_component(r#"{"url":"https://example.com/docs","fields":{"note":"draft"}}"#)
        ),
    );

    // Second run: a brand new session over the same Space directory.
    let mut second = SessionState::new(Space::session(), reopen());
    second.restore();
    let snapshot = second.snapshot();
    assert_eq!(snapshot.omnibox, "https://example.com/docs");
    assert!(snapshot.can_back);
    assert_eq!(snapshot.prefs.engine_code, 3);
    assert!(snapshot.prefs.ad_blocker);
    // The draft returns on the page load, not on restore itself.
    let restored = second.handle_page_loaded("https://example.com/docs");
    let fields = restored.restore_form.expect("the draft returns");
    assert_eq!(fields, vec![("note".to_string(), "draft".to_string())]);

    // The restored session walks its history correctly.
    let response = dispatch(&mut second, "cmd/back", "");
    let snapshot = decode_snapshot(&response.body).expect("snapshot decodes");
    assert_eq!(snapshot.omnibox, "https://example.com");
    let _ = std::fs::remove_dir_all(shared_store("restart").root());
}

#[test]
fn the_full_chrome_surface_round_trips() {
    let mut state = fresh_session("surface");

    let response = dispatch(&mut state, "cmd/overlay", "code=1");
    let snapshot = decode_snapshot(&response.body).expect("tabs open");
    assert_eq!(snapshot.overlay, OVERLAY_TABS);
    assert_ne!(snapshot.overlay, OVERLAY_NONE);

    let response = dispatch(&mut state, "cmd/new_tab", "");
    let snapshot = decode_snapshot(&response.body).expect("tab added");
    assert_eq!(snapshot.tab_count, 2);
    let fresh_id = snapshot.active_tab_id.clone();
    assert_eq!(snapshot.omnibox, "https://www.google.com");

    let response = dispatch(&mut state, "cmd/reorder", "from=1&to=0");
    let snapshot = decode_snapshot(&response.body).expect("reordered");
    assert_eq!(snapshot.tabs[0].id, fresh_id);
    // The freshly moved tab is also the active one: reorder never
    // changes the selection.
    assert!(snapshot.tabs[0].active);
    assert!(!snapshot.tabs[1].active);

    let response = dispatch(&mut state, "cmd/select", "id=tab-session-0");
    let snapshot = decode_snapshot(&response.body).expect("selected");
    assert!(snapshot.tabs[1].active);

    let response = dispatch(&mut state, "cmd/theme", "code=1");
    let snapshot = decode_snapshot(&response.body).expect("dark theme");
    assert!(snapshot.dark);
    assert_eq!(snapshot.theme.primary, 0xFF8A_B4F8);

    let response = dispatch(&mut state, "cmd/scheme", "dark=1");
    let snapshot = decode_snapshot(&response.body).expect("platform dark");
    assert!(snapshot.dark, "follow-device resolves through the platform");

    let response = dispatch(&mut state, "cmd/reload", "");
    assert!(!response.outcome.changed, "reload only replays the page");

    let response = dispatch(&mut state, "devtools", "");
    let feed = decode_devtools(&response.body).expect("feed decodes");
    assert!(feed.console.is_empty());
    assert!(feed.network.is_empty());

    let _ = std::fs::remove_dir_all(shared_store("surface").root());
}

#[test]
fn query_parsing_survives_hostile_input() {
    assert_eq!(param("a=1&a=2", "a").as_deref(), Some("1"));
    assert_eq!(percent_decode("%e2%9c%93"), "\u{2713}");
    assert_eq!(percent_decode("%zz"), "%zz");
    assert_eq!(
        percent_decode("https%3A%2F%2Fexample.com%2Fa%3Fb"),
        "https://example.com/a?b"
    );
}

fn encode_component(value: &str) -> String {
    let mut out = String::new();
    for &byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
