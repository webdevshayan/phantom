//! One command in, one frame out. The command parses no business data
//! and makes no decisions: it decodes, routes, persists, encodes.

use std::sync::{Mutex, MutexGuard};

use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{Manager, State};

use super::{now_secs, Core};
use crate::ipc::{self, persisted, UiRequest, UiResponse};
use crate::modules::feature_flags::{FlagKey, FlagRegistry};
use crate::modules::form_saving::FormVault;
use crate::modules::spaces::{SpaceBook, SpaceId, TabId};
use crate::modules::state_restoration::{ensure_private_dir, SnapshotError};
use crate::theme::Theme;

/// Domain values behind these locks are whole, self-consistent
/// snapshots: if a panic ever poisons a lock, the value inside is
/// still a valid state, so accept it and keep serving. A poisoned
/// lock must never brick the core with a retry that cannot succeed.
fn guarded<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// Persist whichever domains changed during the route. The caller
/// paints the outcome through `persisted`: a failed write crosses the
/// wire as `Rejected`, never as a silent success. The in-memory
/// mutation stands either way, so the next successful write heals the
/// disk.
fn persist(
    core: &Core,
    book: Option<&SpaceBook>,
    vault: Option<&FormVault>,
    flags: Option<&FlagRegistry>,
) -> Result<(), SnapshotError> {
    if let Some(b) = book {
        core.store.save("spaces.bin", b)?;
    }
    if let Some(v) = vault {
        core.store.save("form_drafts.bin", v)?;
    }
    if let Some(f) = flags {
        core.store.save("flags.bin", f)?;
    }
    Ok(())
}

fn route(core: &Core, request: UiRequest) -> UiResponse {
    let now = now_secs();
    match request {
        UiRequest::GetTheme { dark } => {
            let theme = if dark {
                Theme::dark()
            } else {
                Theme::light()
            };
            UiResponse::Theme(theme.css_variables())
        }
        UiRequest::ListSpaces => UiResponse::Spaces(guarded(&core.book).view()),
        UiRequest::CreateSpace { name } => {
            let mut book = guarded(&core.book);
            match book.create_space(&name, now) {
                Ok(_) => persisted(
                    UiResponse::Spaces(book.view()),
                    persist(core, Some(&book), None, None),
                ),
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::RenameSpace { id, name } => {
            let mut book = guarded(&core.book);
            match book.rename_space(SpaceId(id), &name) {
                Ok(()) => persisted(
                    UiResponse::Spaces(book.view()),
                    persist(core, Some(&book), None, None),
                ),
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::DeleteSpace { id } => {
            let mut book = guarded(&core.book);
            match book.delete_space(SpaceId(id)) {
                Ok(()) => persisted(
                    UiResponse::Spaces(book.view()),
                    persist(core, Some(&book), None, None),
                ),
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::OpenTab { space, url } => {
            let mut book = guarded(&core.book);
            match book.open_tab(SpaceId(space), &url, "") {
                Ok(_) => persisted(
                    UiResponse::Spaces(book.view()),
                    persist(core, Some(&book), None, None),
                ),
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::CloseTab { space, tab } => {
            let mut book = guarded(&core.book);
            match book.close_tab(SpaceId(space), TabId(tab)) {
                Ok(()) => persisted(
                    UiResponse::Spaces(book.view()),
                    persist(core, Some(&book), None, None),
                ),
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::ActivateSpace { id } => {
            let mut book = guarded(&core.book);
            match book.activate_space(SpaceId(id)) {
                Ok(()) => persisted(
                    UiResponse::Spaces(book.view()),
                    persist(core, Some(&book), None, None),
                ),
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::ActivateTab { space, tab } => {
            let mut book = guarded(&core.book);
            match book.activate_tab(SpaceId(space), TabId(tab)) {
                Ok(()) => persisted(
                    UiResponse::Spaces(book.view()),
                    persist(core, Some(&book), None, None),
                ),
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::SaveSession => {
            let book = guarded(&core.book);
            persisted(
                UiResponse::Saved,
                persist(core, Some(&book), None, None),
            )
        }
        UiRequest::ListFlags => UiResponse::Flags(guarded(&core.flags).view()),
        UiRequest::SetFlag { key, value } => {
            let mut flags = guarded(&core.flags);
            match FlagKey::from_index(key) {
                Some(k) => {
                    flags.set(k, value);
                    persisted(
                        UiResponse::Flags(flags.view()),
                        persist(core, None, None, Some(&flags)),
                    )
                }
                None => UiResponse::Rejected(String::from("unknown flag")),
            }
        }
        UiRequest::ResetFlag { key } => {
            let mut flags = guarded(&core.flags);
            match FlagKey::from_index(key) {
                Some(k) => {
                    flags.reset(k);
                    persisted(
                        UiResponse::Flags(flags.view()),
                        persist(core, None, None, Some(&flags)),
                    )
                }
                None => UiResponse::Rejected(String::from("unknown flag")),
            }
        }
        UiRequest::SaveFormDraft { key, fields } => {
            let mut vault = guarded(&core.vault);
            // The horizon is enforced at query time, not only at boot:
            // a session that lives for weeks never serves expired
            // drafts, and every persist lands the purged vault.
            vault.purge_expired(now);
            match vault.save(key.space, &key.origin, &key.form, &fields, now) {
                Ok(()) => persisted(
                    UiResponse::DraftSummaries(vault.summaries()),
                    persist(core, None, Some(&vault), None),
                ),
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::LoadFormDraft { key } => {
            let mut vault = guarded(&core.vault);
            vault.purge_expired(now);
            UiResponse::Draft(vault.load(key.space, &key.origin, &key.form).cloned())
        }
        UiRequest::ClearFormDrafts { space } => {
            let mut vault = guarded(&core.vault);
            vault.purge_expired(now);
            let cleared = match space {
                Some(id) => vault.clear_space(SpaceId(id)),
                None => vault.clear_all(),
            };
            persisted(
                UiResponse::DraftsCleared(cleared as u32),
                persist(core, None, Some(&vault), None),
            )
        }
        UiRequest::DraftSummaries => {
            let mut vault = guarded(&core.vault);
            vault.purge_expired(now);
            UiResponse::DraftSummaries(vault.summaries())
        }
    }
}

/// The single entry command. Raw bincode in, raw bincode out on
/// desktop; on android the same frame arrives base64-wrapped in one
/// JSON string because the postMessage bridge carries strings only.
/// JSON is refused at the door in every other shape.
#[tauri::command]
fn dispatch(request: Request, core: State<'_, Core>) -> Result<Response, String> {
    let parsed = match request.body() {
        InvokeBody::Raw(bytes) => ipc::decode_request(bytes).map_err(|e| e.to_string())?,
        InvokeBody::Json(value) => {
            let bytes = ipc::frames::decode_carrier(&value).map_err(|e| e.to_string())?;
            ipc::decode_request(&bytes).map_err(|e| e.to_string())?
        }
    };
    let response = route(&core, parsed);
    let frame = ipc::encode_response(&response).map_err(|e| e.to_string())?;
    Ok(Response::new(frame))
}

/// Entry for the desktop binary and the android runtime. The mobile
/// entry macro generates the JNI anchor the android runtime calls
/// into; without it the library loads but the core never starts.
#[cfg_attr(feature = "shell", tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // The draft vault holds user-typed content. If the app data
            // directory cannot be resolved, refuse to start: a shared,
            // reboot-wiped temp directory would break the contract the
            // vault makes, so the shell never runs mis-homed.
            let dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("cannot resolve the app data directory: {e}"))?;
            let store_dir = dir.join("phantom");
            ensure_private_dir(&store_dir)
                .map_err(|e| format!("cannot prepare the snapshot store: {e}"))?;
            app.manage(Core::from_dir(store_dir));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![dispatch])
        .run(tauri::generate_context!())
        .expect("the phantom shell failed to start");
}
