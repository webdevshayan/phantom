//! Drafts of typed web-form input, keyed by (space, origin, form id).
//! Sensitive fields are dropped on save and never reach the disk, and
//! every draft is bound to one space so isolation holds at query time.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::modules::spaces::SpaceId;

#[cfg(test)]
mod tests;

pub const MAX_DRAFTS: usize = 200;
pub const MAX_FIELDS: usize = 64;
pub const MAX_FIELD_NAME_CHARS: usize = 128;
pub const MAX_FORM_ID_CHARS: usize = 128;
pub const MAX_VALUE_BYTES: usize = 8 * 1024;
pub const DRAFT_TTL_SECS: u64 = 30 * 24 * 3600;

#[derive(Debug, Error)]
pub enum DraftsError {
    #[error("form id must be 1..=128 characters")]
    BadFormId,
    #[error("field name must be 1..=128 characters")]
    BadFieldName,
    #[error("field value exceeds the size limit")]
    ValueTooLarge,
    #[error("draft carries too many fields")]
    TooManyFields,
    #[error("origin must be an http or https site")]
    BadOrigin,
    #[error("draft store is full and nothing could be evicted")]
    StoreFull,
}

/// Where a draft lives. `origin` is normalized to scheme://host[:port],
/// so two spellings of one site share a slot and different schemes or
/// ports never do.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FormKey {
    pub space: SpaceId,
    pub origin: String,
    pub form: String,
}

/// The captured fields of one form plus the moment it changed last.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormDraft {
    pub fields: Vec<(String, String)>,
    pub updated_at: u64,
}

/// Flat summary for the render layer. Field order is the wire order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OriginSummaryView {
    pub origin: String,
    pub drafts: u32,
    pub updated_at: u64,
}

/// Field names that must never be stored, matched case-insensitively.
/// This list is the last resort, not the contract: when the capture
/// bridge lands it must send each field's `autocomplete` attribute —
/// `cc-number`, `cc-csc`, `cc-exp` and `one-time-code` are how sites
/// declare intent — and the vault will match that signal first. The
/// hints only catch names that sites spell by hand.
const SENSITIVE_HINTS: [&str; 12] = [
    "password", "passwd", "pwd", "token", "secret", "card", "ssn", "cvv",
    "cc-number", "cc-csc", "cc-exp", "one-time-code",
];

fn is_sensitive(field: &str) -> bool {
    let name = field.to_ascii_lowercase();
    SENSITIVE_HINTS.iter().any(|hint| name.contains(hint))
}

fn normalize_origin(raw: &str) -> Result<String, DraftsError> {
    let raw = raw.trim();
    let (scheme, rest) = raw.split_once("://").ok_or(DraftsError::BadOrigin)?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "https" && scheme != "http" {
        return Err(DraftsError::BadOrigin);
    }
    let authority = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if authority.is_empty() || authority.contains('@') {
        return Err(DraftsError::BadOrigin);
    }
    Ok(format!("{}://{}", scheme, authority))
}

/// The whole draft domain in one serializable value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FormVault {
    drafts: HashMap<FormKey, FormDraft>,
}

impl FormVault {
    pub fn new() -> Self {
        Self::default()
    }

    fn sanitize(fields: &[(String, String)]) -> Result<Vec<(String, String)>, DraftsError> {
        if fields.len() > MAX_FIELDS {
            return Err(DraftsError::TooManyFields);
        }
        let mut clean = Vec::with_capacity(fields.len());
        for (name, value) in fields {
            let name = name.trim();
            if name.is_empty() || name.chars().count() > MAX_FIELD_NAME_CHARS {
                return Err(DraftsError::BadFieldName);
            }
            if value.len() > MAX_VALUE_BYTES {
                return Err(DraftsError::ValueTooLarge);
            }
            if !is_sensitive(name) {
                clean.push((String::from(name), value.clone()));
            }
        }
        Ok(clean)
    }

    fn build_key(space: SpaceId, raw_origin: &str, raw_form: &str) -> Result<FormKey, DraftsError> {
        let origin = normalize_origin(raw_origin)?;
        let form = raw_form.trim();
        if form.is_empty() || form.chars().count() > MAX_FORM_ID_CHARS {
            return Err(DraftsError::BadFormId);
        }
        Ok(FormKey {
            space,
            origin,
            form: String::from(form),
        })
    }

    pub fn save(
        &mut self,
        space: SpaceId,
        raw_origin: &str,
        raw_form: &str,
        fields: &[(String, String)],
        now: u64,
    ) -> Result<(), DraftsError> {
        let key = Self::build_key(space, raw_origin, raw_form)?;
        let clean = Self::sanitize(fields)?;
        if clean.is_empty() {
            self.drafts.remove(&key);
            return Ok(());
        }
        if !self.drafts.contains_key(&key) {
            while self.drafts.len() >= MAX_DRAFTS {
                let oldest = self
                    .drafts
                    .iter()
                    .min_by_key(|(_, d)| d.updated_at)
                    .map(|(k, _)| k.clone());
                match oldest {
                    Some(k) => {
                        self.drafts.remove(&k);
                    }
                    None => return Err(DraftsError::StoreFull),
                }
            }
        }
        self.drafts.insert(
            key,
            FormDraft {
                fields: clean,
                updated_at: now,
            },
        );
        Ok(())
    }

    pub fn load(&self, space: SpaceId, raw_origin: &str, raw_form: &str) -> Option<&FormDraft> {
        let key = Self::build_key(space, raw_origin, raw_form).ok()?;
        self.drafts.get(&key)
    }

    pub fn clear_space(&mut self, space: SpaceId) -> usize {
        let before = self.drafts.len();
        self.drafts.retain(|k, _| k.space != space);
        before - self.drafts.len()
    }

    pub fn clear_all(&mut self) -> usize {
        let before = self.drafts.len();
        self.drafts.clear();
        before
    }

    pub fn purge_expired(&mut self, now: u64) -> usize {
        let before = self.drafts.len();
        let horizon = now.saturating_sub(DRAFT_TTL_SECS);
        self.drafts.retain(|_, d| d.updated_at >= horizon);
        before - self.drafts.len()
    }

    pub fn len(&self) -> usize {
        self.drafts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.drafts.is_empty()
    }

    /// One row per origin, newest activity first, origin name breaking
    /// ties. The render layer paints these rows verbatim.
    pub fn summaries(&self) -> Vec<OriginSummaryView> {
        let mut acc: HashMap<String, (u32, u64)> = HashMap::new();
        for (key, draft) in &self.drafts {
            let entry = acc.entry(key.origin.clone()).or_insert((0, 0));
            entry.0 += 1;
            entry.1 = entry.1.max(draft.updated_at);
        }
        let mut views: Vec<OriginSummaryView> = acc
            .into_iter()
            .map(|(origin, (drafts, updated_at))| OriginSummaryView {
                origin,
                drafts,
                updated_at,
            })
            .collect();
        views.sort_by(|a, b| {
            b.updated_at
                .cmp(&a.updated_at)
                .then_with(|| a.origin.cmp(&b.origin))
        });
        views
    }
}
