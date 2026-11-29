//! The command surface. The injected chrome drives the core through the
//! phantom:// scheme: every request is a GET whose path names the
//! command and whose query string carries flat parameters (the Android
//! WebView cannot deliver a request body to a scheme handler, so there
//! is no POST channel), and every response body is binary — the fresh
//! bincode snapshot, or the bincode developer tools feed. All parsing,
//! validation and dispatch happens here, in the core.

use crate::search::SearchEngineId;
use crate::session::{Outcome, SessionState};
use crate::theme::ThemePreference;
use crate::wire::{decode_snapshot, encode_devtools, encode_snapshot};

/// The result of one protocol request: the bytes to return and the side
/// effects the runtime must perform on the webview.
pub struct Dispatch {
    pub body: Vec<u8>,
    pub outcome: Outcome,
}

impl Dispatch {
    fn state(state: &mut SessionState, outcome: Outcome) -> Self {
        Self {
            body: encode_snapshot(&state.snapshot()),
            outcome,
        }
    }

    fn devtools(state: &SessionState) -> Self {
        Self {
            body: encode_devtools(&state.devtools_snapshot()),
            outcome: Outcome::nothing(),
        }
    }
}

pub fn dispatch(state: &mut SessionState, path: &str, query: &str) -> Dispatch {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match segments.as_slice() {
        [] | ["state"] => Dispatch::state(state, Outcome::nothing()),
        ["devtools"] => Dispatch::devtools(state),
        ["cmd", name] => command(state, name, query),
        ["event", kind] => event(state, kind, query),
        _ => Dispatch::state(state, Outcome::nothing()),
    }
}

fn command(state: &mut SessionState, name: &str, query: &str) -> Dispatch {
    let outcome = match name {
        "navigate" => param(query, "input")
            .map(|input| state.navigate(&input))
            .unwrap_or_else(Outcome::nothing),
        "back" => state.back(),
        "forward" => state.forward(),
        "reload" => state.reload(),
        "new_tab" => state.add_tab(),
        "select" => param(query, "id")
            .map(|id| state.select_tab(&id))
            .unwrap_or_else(Outcome::nothing),
        "close" => param(query, "id")
            .map(|id| state.close_tab(&id))
            .unwrap_or_else(Outcome::nothing),
        "reorder" => match (param(query, "from"), param(query, "to")) {
            (Some(from), Some(to)) => match (from.parse::<usize>(), to.parse::<usize>()) {
                (Ok(from), Ok(to)) => state.reorder_tabs(from, to),
                _ => Outcome::nothing(),
            },
            _ => Outcome::nothing(),
        },
        "theme" => param(query, "code")
            .and_then(|code| code.parse::<u8>().ok())
            .and_then(ThemePreference::from_code)
            .map(|theme| state.set_theme(theme))
            .unwrap_or_else(Outcome::nothing),
        "engine" => param(query, "code")
            .and_then(|code| code.parse::<u8>().ok())
            .and_then(SearchEngineId::from_code)
            .map(|engine| state.set_search_engine(engine))
            .unwrap_or_else(Outcome::nothing),
        "flag" => match (param(query, "key"), param(query, "value")) {
            (Some(key), Some(value)) => match value.as_str() {
                "0" => state.set_feature_flag(&key, false),
                "1" => state.set_feature_flag(&key, true),
                _ => Outcome::nothing(),
            },
            _ => Outcome::nothing(),
        },
        "split" => state.toggle_split_view(),
        "overlay" => param(query, "code")
            .and_then(|code| code.parse::<u8>().ok())
            .map(|code| state.open_overlay(code))
            .unwrap_or_else(Outcome::nothing),
        "scheme" => param(query, "dark")
            .map(|dark| state.set_platform_dark(dark == "1"))
            .unwrap_or_else(Outcome::nothing),
        "clear_devtools" => {
            state.clear_devtools();
            Outcome::nothing()
        }
        "updates" => state.check_for_updates(),
        _ => Outcome::nothing(),
    };
    Dispatch::state(state, outcome)
}

fn event(state: &mut SessionState, kind: &str, query: &str) -> Dispatch {
    let raw = param(query, "raw").unwrap_or_default();
    match kind {
        "devtools" => {
            if !raw.is_empty() {
                state.handle_devtools_message(&raw);
            }
        }
        "form" => {
            if let Some((page_url, fields)) = crate::session::parse_form_event(&raw) {
                state.save_form_draft(&page_url, fields);
            }
        }
        _ => {}
    }
    Dispatch::state(state, Outcome::nothing())
}

/// Reads one flat parameter out of a query string, percent-decoded.
pub fn param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        if percent_decode(name) == key {
            Some(percent_decode(value))
        } else {
            None
        }
    })
}

/// Percent-decodes a component: %XX sequences are decoded byte-wise and
/// everything else passes through. Invalid UTF-8 is replaced, never
/// rejected.
pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && bytes[index + 1].is_ascii_hexdigit()
            && bytes[index + 2].is_ascii_hexdigit()
        {
            let high = hex_value(bytes[index + 1]);
            let low = hex_value(bytes[index + 2]);
            out.push(high * 16 + low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        _ => byte - b'A' + 10,
    }
}

/// Decodes a snapshot response the way the chrome does, for tests.
pub fn decode_response(dispatch: &Dispatch) -> Option<crate::wire::UiSnapshot> {
    decode_snapshot(&dispatch.body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::restoration::SpaceStore;
    use crate::space::Space;
    use crate::wire::{decode_devtools, OVERLAY_NONE, OVERLAY_TABS};

    fn temp_store(tag: &str) -> SpaceStore {
        let root =
            std::env::temp_dir().join(format!("phantom-commands-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        SpaceStore::open(&root, &Space::session()).expect("store opens")
    }

    fn session(tag: &str) -> SessionState {
        let mut state = SessionState::new(Space::session(), temp_store(tag));
        state.restore();
        state
    }

    #[test]
    fn percent_decoding_covers_the_common_shapes() {
        assert_eq!(percent_decode("hello%20world"), "hello world");
        assert_eq!(percent_decode("a%26b%3Dc"), "a&b=c");
        assert_eq!(percent_decode("plain_text.v1~x"), "plain_text.v1~x");
        assert_eq!(percent_decode("%2Fpath"), "/path");
        assert_eq!(percent_decode("trailing%"), "trailing%");
        assert_eq!(percent_decode("bad%G1"), "bad%G1");
    }

    #[test]
    fn params_parse_out_of_any_order() {
        let query = "value=1&key=enable_ad_blocker";
        assert_eq!(param(query, "key").as_deref(), Some("enable_ad_blocker"));
        assert_eq!(param(query, "value").as_deref(), Some("1"));
        assert_eq!(param(query, "missing"), None);
        assert_eq!(param("", "key"), None);
    }

    #[test]
    fn state_endpoint_serves_a_decodable_snapshot() {
        let mut state = session("state");
        let response = dispatch(&mut state, "state", "");
        let snapshot = decode_response(&response).expect("snapshot decodes");
        assert_eq!(snapshot.tab_count, 1);
        assert_eq!(snapshot.overlay, OVERLAY_NONE);
        // The bare path (no segment) behaves the same way.
        let response = dispatch(&mut state, "", "");
        assert!(decode_response(&response).is_some());
    }

    #[test]
    fn commands_flow_through_the_protocol() {
        let mut state = session("commands");
        let response = dispatch(&mut state, "cmd/navigate", "input=example.com");
        let snapshot = decode_response(&response).expect("snapshot decodes");
        assert_eq!(snapshot.omnibox, "https://example.com");

        let response = dispatch(&mut state, "cmd/new_tab", "");
        let snapshot = decode_response(&response).expect("snapshot decodes");
        assert_eq!(snapshot.tab_count, 2);

        let new_id = snapshot.active_tab_id.clone();
        let response = dispatch(&mut state, "cmd/close", &format!("id={new_id}"));
        let snapshot = decode_response(&response).expect("snapshot decodes");
        assert_eq!(snapshot.tab_count, 1);

        let response = dispatch(&mut state, "cmd/overlay", "code=1");
        let snapshot = decode_response(&response).expect("snapshot decodes");
        assert_eq!(snapshot.overlay, OVERLAY_TABS);

        let response = dispatch(&mut state, "cmd/overlay", "code=0");
        let snapshot = decode_response(&response).expect("snapshot decodes");
        assert_eq!(snapshot.overlay, OVERLAY_NONE);

        // Garbage parameters never panic and never change state.
        let response = dispatch(&mut state, "cmd/theme", "code=99");
        assert!(decode_response(&response).is_some());
        let response = dispatch(&mut state, "cmd/reorder", "from=abc&to=1");
        assert!(decode_response(&response).is_some());
        let response = dispatch(&mut state, "cmd/unknown_command", "");
        assert!(decode_response(&response).is_some());
    }

    #[test]
    fn events_flow_through_the_protocol() {
        let mut state = session("events");
        dispatch(
            &mut state,
            "cmd/navigate",
            "input=https%3A%2F%2Fexample.com%2Fform",
        );
        let raw = encode_component(r#"{"url":"https://example.com/form","fields":{"user":"ada"}}"#);
        let query = format!("raw={raw}");
        let response = dispatch(&mut state, "event/form", &query);
        assert!(decode_response(&response).is_some());
        let outcome = state.handle_page_loaded("https://example.com/form");
        let fields = outcome.restore_form.expect("the draft was stored");
        assert_eq!(fields, vec![("user".to_string(), "ada".to_string())]);

        let raw = encode_component(r#"{"kind":"console","level":"log","message":"hi","at":1}"#);
        let query = format!("raw={raw}");
        let response = dispatch(&mut state, "event/devtools", &query);
        assert!(decode_response(&response).is_some());
        let response = dispatch(&mut state, "devtools", "");
        let feed = decode_devtools(&response.body).expect("feed decodes");
        assert_eq!(feed.console.len(), 1);
        assert_eq!(feed.console[0].message, "hi");
    }

    #[test]
    fn unknown_event_kinds_are_ignored() {
        let mut state = session("unknown-events");
        let response = dispatch(&mut state, "event/other", "raw=x");
        assert!(decode_response(&response).is_some());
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
}
