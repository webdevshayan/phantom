//! Golden frames lock the wire contract in both directions, plus a
//! round trip for every variant. The node-side codec test mirrors the
//! same byte arrays; if these drift, both suites fail.

use base64::Engine as _;

use super::frames::{decode_carrier, decode_request, IpcError};
use super::{SnapshotError, UiRequest, UiResponse, MAX_FRAME_BYTES};
use crate::modules::form_saving::{FormDraft, FormKey};
use crate::modules::spaces::{SpaceId, SpaceView, TabView};

#[test]
fn request_golden_list_spaces() {
    let bytes = bincode::serialize(&UiRequest::ListSpaces).expect("serialize");
    assert_eq!(bytes, vec![1, 0, 0, 0]);
}

#[test]
fn request_golden_get_theme_dark() {
    let bytes = bincode::serialize(&UiRequest::GetTheme { dark: true }).expect("serialize");
    assert_eq!(bytes, vec![0, 0, 0, 0, 1]);
}

#[test]
fn request_golden_set_flag() {
    let bytes = bincode::serialize(&UiRequest::SetFlag { key: 1, value: false }).expect("serialize");
    assert_eq!(bytes, vec![11, 0, 0, 0, 1, 0]);
}

#[test]
fn request_golden_create_space() {
    let bytes = bincode::serialize(&UiRequest::CreateSpace {
        name: String::from("Work"),
    })
    .expect("serialize");
    assert_eq!(
        bytes,
        vec![2, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 87, 111, 114, 107]
    );
}

#[test]
fn response_golden_ok() {
    let bytes = bincode::serialize(&UiResponse::Ok).expect("serialize");
    assert_eq!(bytes, vec![7, 0, 0, 0]);
}

#[test]
fn response_golden_saved() {
    let bytes = bincode::serialize(&UiResponse::Saved).expect("serialize");
    assert_eq!(bytes, vec![6, 0, 0, 0]);
}

#[test]
fn response_golden_rejected() {
    let bytes = bincode::serialize(&UiResponse::Rejected(String::from("x"))).expect("serialize");
    assert_eq!(bytes, vec![8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 120]);
}

#[test]
fn spaces_frame_is_locked_across_the_stack() {
    let view = SpaceView {
        id: 1,
        name: String::from("Work"),
        tabs: vec![TabView {
            id: 2,
            url: String::from("https://x.dev"),
            title: String::from("X"),
        }],
        tab_count: 1,
        active: true,
    };
    let bytes =
        bincode::serialize(&UiResponse::Spaces(vec![view.clone()])).expect("serialize");
    let expected: Vec<u8> = vec![
        1, 0, 0, 0, // variant: Spaces
        1, 0, 0, 0, 0, 0, 0, 0, // one space
        1, 0, 0, 0, 0, 0, 0, 0, // id 1
        4, 0, 0, 0, 0, 0, 0, 0, 87, 111, 114, 107, // "Work"
        1, 0, 0, 0, 0, 0, 0, 0, // one tab
        2, 0, 0, 0, 0, 0, 0, 0, // tab id 2
        13, 0, 0, 0, 0, 0, 0, 0, 104, 116, 116, 112, 115, 58, 47, 47, 120, 46,
        100, 101, 118, // "https://x.dev"
        1, 0, 0, 0, 0, 0, 0, 0, 88, // "X"
        1, 0, 0, 0, // tab_count 1
        1, // active
    ];
    assert_eq!(bytes, expected);
    let back: UiResponse = bincode::deserialize(&expected).expect("deserialize");
    assert_eq!(back, UiResponse::Spaces(vec![view]));
}

#[test]
fn every_request_variant_round_trips() {
    let key = FormKey {
        space: SpaceId(3),
        origin: String::from("https://x.dev"),
        form: String::from("compose"),
    };
    let requests = vec![
        UiRequest::GetTheme { dark: false },
        UiRequest::ListSpaces,
        UiRequest::CreateSpace {
            name: String::from("s"),
        },
        UiRequest::RenameSpace {
            id: 1,
            name: String::from("t"),
        },
        UiRequest::DeleteSpace { id: 2 },
        UiRequest::OpenTab {
            space: 1,
            url: String::from("https://x.dev"),
        },
        UiRequest::CloseTab { space: 1, tab: 2 },
        UiRequest::ActivateSpace { id: 1 },
        UiRequest::ActivateTab { space: 1, tab: 2 },
        UiRequest::SaveSession,
        UiRequest::ListFlags,
        UiRequest::SetFlag { key: 0, value: true },
        UiRequest::ResetFlag { key: 3 },
        UiRequest::SaveFormDraft {
            key: key.clone(),
            fields: vec![(String::from("a"), String::from("1"))],
        },
        UiRequest::LoadFormDraft { key },
        UiRequest::ClearFormDrafts { space: Some(1) },
        UiRequest::DraftSummaries,
    ];
    for request in requests {
        let bytes = bincode::serialize(&request).expect("serialize");
        let back: UiRequest = bincode::deserialize(&bytes).expect("deserialize");
        assert_eq!(request, back);
    }
}

#[test]
fn every_response_variant_round_trips() {
    let responses = vec![
        UiResponse::Theme(String::from("--phantom-bg:#000000;")),
        UiResponse::Spaces(vec![]),
        UiResponse::Flags(vec![]),
        UiResponse::Draft(Some(FormDraft {
            fields: vec![(String::from("a"), String::from("1"))],
            updated_at: 9,
        })),
        UiResponse::DraftSummaries(vec![]),
        UiResponse::DraftsCleared(3),
        UiResponse::Saved,
        UiResponse::Ok,
        UiResponse::Rejected(String::from("no")),
    ];
    for response in responses {
        let bytes = bincode::serialize(&response).expect("serialize");
        let back: UiResponse = bincode::deserialize(&bytes).expect("deserialize");
        assert_eq!(response, back);
    }
}

#[test]
fn garbage_frames_are_malformed() {
    assert!(matches!(
        decode_request(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
        Err(IpcError::Malformed)
    ));
    assert!(matches!(decode_request(&[]), Err(IpcError::Malformed)));
}

#[test]
fn oversized_frames_are_refused() {
    let big = vec![0u8; MAX_FRAME_BYTES + 1];
    assert!(matches!(
        decode_request(&big),
        Err(IpcError::TooLarge { .. })
    ));
}

#[test]
fn space_id_is_transparent_on_the_wire() {
    let bytes = bincode::serialize(&SpaceId(3)).expect("serialize");
    assert_eq!(bytes, vec![3, 0, 0, 0, 0, 0, 0, 0]);
    let back: SpaceId = bincode::deserialize(&bytes).expect("deserialize");
    assert_eq!(back, SpaceId(3));
}

/* --- carrier: the android bridge wraps frames in one base64 string --- */

#[test]
fn base64_carrier_decodes_to_the_same_frame() {
    let frame_bytes = bincode::serialize(&UiRequest::ListSpaces).expect("serialize");
    let encoded = base64::engine::general_purpose::STANDARD.encode(&frame_bytes);
    assert_eq!(
        decode_carrier(&serde_json::Value::String(encoded)).expect("decode"),
        frame_bytes,
        "the carrier unwraps to the exact bincode frame"
    );
}

#[test]
fn the_carrier_matches_the_render_side_constant() {
    // ui/codec.test.js pins the same constant: one frame, one base64
    // string, no drift between the suites.
    assert_eq!(
        decode_carrier(&serde_json::Value::String(String::from("AQAAAA=="))).expect("decode"),
        vec![1, 0, 0, 0]
    );
}

#[test]
fn json_objects_are_not_carriers() {
    // A number-keyed object is exactly what JSON.stringify makes of a
    // typed array; it must never reach the decoder as a frame.
    let as_object = serde_json::json!({ "0": 1, "1": 0, "2": 0, "3": 0 });
    assert!(matches!(
        decode_carrier(&as_object),
        Err(IpcError::NotRawFrame)
    ));
    assert!(matches!(
        decode_carrier(&serde_json::Value::Null),
        Err(IpcError::NotRawFrame)
    ));
}

#[test]
fn carrier_that_is_not_base64_is_refused() {
    assert!(matches!(
        decode_carrier(&serde_json::Value::String(String::from("not base64 **"))),
        Err(IpcError::Carrier)
    ));
}

#[test]
fn persistence_failures_answer_rejected() {
    let failure = Err(SnapshotError::Io(std::io::Error::new(
        std::io::ErrorKind::StorageFull,
        "disk full",
    )));
    match super::persisted(UiResponse::Saved, failure) {
        UiResponse::Rejected(msg) => {
            assert!(msg.contains("could not persist"), "the reason is named");
            assert!(msg.contains("disk full"), "the cause rides along");
        }
        other => panic!("a failed write must not answer {other:?}"),
    }
    assert_eq!(
        super::persisted(UiResponse::Saved, Ok(())),
        UiResponse::Saved,
        "a landed write keeps the route's answer"
    );
}
