//! The only wire between the core and the render layer: bincode frames,
//! little-endian and fixed-width. No JSON anywhere on this path.

use serde::{Deserialize, Serialize};

pub use crate::modules::feature_flags::FlagView;
pub use crate::modules::form_saving::{FormDraft, FormKey, OriginSummaryView};
pub use crate::modules::spaces::{SpaceView, TabView};
pub use crate::modules::state_restoration::SnapshotError;
pub use frames::{decode_carrier, decode_request, encode_response};

#[cfg(test)]
mod tests;

pub mod frames;

/// The one frame budget for the wire, declared exactly once: the
/// codecs here and the render layer's reader all derive from it, so
/// no direction can ever end up stricter than another.
pub const MAX_FRAME_BYTES: usize = 256 * 1024;

/// Persistence failures cross the wire as `Rejected`, whatever the
/// route wanted to answer: never report success for work that did not
/// happen. The in-memory mutation stands either way, so the next
/// successful write heals the disk.
pub fn persisted(ok: UiResponse, result: Result<(), SnapshotError>) -> UiResponse {
    match result {
        Ok(()) => ok,
        Err(e) => UiResponse::Rejected(format!("could not persist: {e}")),
    }
}

/// Requests travel render layer -> core. Variant order is the wire
/// contract; new variants append at the end only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum UiRequest {
    GetTheme { dark: bool },                                       // 0
    ListSpaces,                                                    // 1
    CreateSpace { name: String },                                  // 2
    RenameSpace { id: u64, name: String },                         // 3
    DeleteSpace { id: u64 },                                       // 4
    OpenTab { space: u64, url: String },                           // 5
    CloseTab { space: u64, tab: u64 },                             // 6
    ActivateSpace { id: u64 },                                     // 7
    ActivateTab { space: u64, tab: u64 },                          // 8
    SaveSession,                                                   // 9
    ListFlags,                                                     // 10
    SetFlag { key: u8, value: bool },                              // 11
    ResetFlag { key: u8 },                                         // 12
    SaveFormDraft { key: FormKey, fields: Vec<(String, String)> }, // 13
    LoadFormDraft { key: FormKey },                                // 14
    ClearFormDrafts { space: Option<u64> },                        // 15
    DraftSummaries,                                                // 16
}

/// Responses travel core -> render layer. Variant order is the wire
/// contract; new variants append at the end only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum UiResponse {
    Theme(String),                          // 0
    Spaces(Vec<SpaceView>),                 // 1
    Flags(Vec<FlagView>),                   // 2
    Draft(Option<FormDraft>),               // 3
    DraftSummaries(Vec<OriginSummaryView>), // 4
    DraftsCleared(u32),                     // 5
    Saved,                                  // 6
    Ok,                                     // 7
    Rejected(String),                       // 8
}
