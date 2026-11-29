//! One command in, one frame out. The command parses no business data
//! and makes no decisions: it decodes, routes, persists, encodes.

use std::sync::{Mutex, MutexGuard};

use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{Manager, State};

use super::{now_secs, Core};
use crate::ipc::{self, UiRequest, UiResponse};
use crate::modules::feature_flags::{FlagKey, FlagRegistry};
use crate::modules::form_saving::FormVault;
use crate::modules::spaces::{SpaceBook, SpaceId, TabId};
use crate::modules::state_restoration::ensure_private_dir;
use crate::theme::Theme;

fn guarded<T>(mutex: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    mutex.lock().ok()
}

/// Persist whichever domains changed during the route. Failures are
/// non-fatal: the next mutation retries, and restore forgives gaps.
fn persist(
    core: &Core,
    book: Option<&SpaceBook>,
    vault: Option<&FormVault>,
    flags: Option<&FlagRegistry>,
) {
    if let Some(b) = book {
        let _ = core.store.save("spaces.bin", b);
    }
    if let Some(v) = vault {
        let _ = core.store.save("form_drafts.bin", v);
    }
    if let Some(f) = flags {
        let _ = core.store.save("flags.bin", f);
    }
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
        UiRequest::ListSpaces => match guarded(&core.book) {
            Some(book) => UiResponse::Spaces(book.view()),
            None => busy(),
        },
        UiRequest::CreateSpace { name } => {
            let Some(mut book) = guarded(&core.book) else {
                return busy();
            };
            match book.create_space(&name, now) {
                Ok(_) => {
                    persist(core, Some(&book), None, None);
                    UiResponse::Spaces(book.view())
                }
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::RenameSpace { id, name } => {
            let Some(mut book) = guarded(&core.book) else {
                return busy();
            };
            match book.rename_space(SpaceId(id), &name) {
                Ok(()) => {
                    persist(core, Some(&book), None, None);
                    UiResponse::Spaces(book.view())
                }
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::DeleteSpace { id } => {
            let Some(mut book) = guarded(&core.book) else {
                return busy();
            };
            match book.delete_space(SpaceId(id)) {
                Ok(()) => {
                    persist(core, Some(&book), None, None);
                    UiResponse::Spaces(book.view())
                }
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::OpenTab { space, url } => {
            let Some(mut book) = guarded(&core.book) else {
                return busy();
            };
            match book.open_tab(SpaceId(space), &url, "") {
                Ok(_) => {
                    persist(core, Some(&book), None, None);
                    UiResponse::Spaces(book.view())
                }
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::CloseTab { space, tab } => {
            let Some(mut book) = guarded(&core.book) else {
                return busy();
            };
            match book.close_tab(SpaceId(space), TabId(tab)) {
                Ok(()) => {
                    persist(core, Some(&book), None, None);
                    UiResponse::Spaces(book.view())
                }
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::ActivateSpace { id } => {
            let Some(mut book) = guarded(&core.book) else {
                return busy();
            };
            match book.activate_space(SpaceId(id)) {
                Ok(()) => {
                    persist(core, Some(&book), None, None);
                    UiResponse::Spaces(book.view())
                }
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::ActivateTab { space, tab } => {
            let Some(mut book) = guarded(&core.book) else {
                return busy();
            };
            match book.activate_tab(SpaceId(space), TabId(tab)) {
                Ok(()) => {
                    persist(core, Some(&book), None, None);
                    UiResponse::Spaces(book.view())
                }
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::SaveSession => {
            let Some(book) = guarded(&core.book) else {
                return busy();
            };
            persist(core, Some(&book), None, None);
            UiResponse::Saved
        }
        UiRequest::ListFlags => match guarded(&core.flags) {
            Some(flags) => UiResponse::Flags(flags.view()),
            None => busy(),
        },
        UiRequest::SetFlag { key, value } => {
            let Some(mut flags) = guarded(&core.flags) else {
                return busy();
            };
            match FlagKey::from_index(key) {
                Some(k) => {
                    flags.set(k, value);
                    persist(core, None, None, Some(&flags));
                    UiResponse::Flags(flags.view())
                }
                None => UiResponse::Rejected(String::from("unknown flag")),
            }
        }
        UiRequest::ResetFlag { key } => {
            let Some(mut flags) = guarded(&core.flags) else {
                return busy();
            };
            match FlagKey::from_index(key) {
                Some(k) => {
                    flags.reset(k);
                    persist(core, None, None, Some(&flags));
                    UiResponse::Flags(flags.view())
                }
                None => UiResponse::Rejected(String::from("unknown flag")),
            }
        }
        UiRequest::SaveFormDraft { key, fields } => {
            let Some(mut vault) = guarded(&core.vault) else {
                return busy();
            };
            match vault.save(key.space, &key.origin, &key.form, &fields, now) {
                Ok(()) => {
                    persist(core, None, Some(&vault), None);
                    UiResponse::DraftSummaries(vault.summaries())
                }
                Err(e) => UiResponse::Rejected(e.to_string()),
            }
        }
        UiRequest::LoadFormDraft { key } => match guarded(&core.vault) {
            Some(vault) => UiResponse::Draft(vault.load(key.space, &key.origin, &key.form).cloned()),
            None => busy(),
        },
        UiRequest::ClearFormDrafts { space } => {
            let Some(mut vault) = guarded(&core.vault) else {
                return busy();
            };
            let cleared = match space {
                Some(id) => vault.clear_space(SpaceId(id)),
                None => vault.clear_all(),
            };
            persist(core, None, Some(&vault), None);
            UiResponse::DraftsCleared(cleared as u32)
        }
        UiRequest::DraftSummaries => match guarded(&core.vault) {
            Some(vault) => UiResponse::DraftSummaries(vault.summaries()),
            None => busy(),
        },
    }
}

fn busy() -> UiResponse {
    UiResponse::Rejected(String::from("the core is busy; retry"))
}

/// The single entry command. Raw bincode in, raw bincode out; JSON is
/// refused at the door.
#[tauri::command]
fn dispatch(request: Request, core: State<'_, Core>) -> Result<Response, String> {
    let bytes: &[u8] = match request.body() {
        InvokeBody::Raw(bytes) => bytes,
        InvokeBody::Json(_) => {
            return Err(String::from("the render layer must send raw bincode frames"))
        }
    };
    let parsed = ipc::decode_request(bytes).map_err(|e| e.to_string())?;
    let response = route(&core, parsed);
    let frame = ipc::encode_response(&response).map_err(|e| e.to_string())?;
    Ok(Response::new(frame))
}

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
