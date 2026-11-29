//! Spaces: named, isolated collections of tabs. Every decision —
//! validation, limits, id allocation — lives here; the render layer
//! only ever receives flat views.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[cfg(test)]
mod tests;

pub const MAX_SPACES: usize = 32;
pub const MAX_NAME_CHARS: usize = 64;
pub const MAX_TABS: usize = 128;
pub const MAX_URL_BYTES: usize = 2048;
pub const MAX_TITLE_CHARS: usize = 200;

#[derive(Debug, Error)]
pub enum SpacesError {
    #[error("space name must be 1..=64 characters")]
    BadName,
    #[error("tab title must be 1..=200 characters")]
    BadTitle,
    #[error("address must be a web address, like example.dev")]
    BadUrl,
    #[error("no such space")]
    NoSuchSpace,
    #[error("no such tab")]
    NoSuchTab,
    #[error("the space limit is 32")]
    SpaceLimit,
    #[error("the per-space tab limit is 128")]
    TabLimit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SpaceId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TabId(pub u64);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    pub id: TabId,
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Space {
    pub id: SpaceId,
    pub name: String,
    pub tabs: Vec<Tab>,
    pub active_tab: Option<TabId>,
    pub created_at: u64,
}

/// Flat view for the render layer. Field order is the wire order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TabView {
    pub id: u64,
    pub url: String,
    pub title: String,
}

/// Flat view for the render layer. Field order is the wire order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpaceView {
    pub id: u64,
    pub name: String,
    pub tabs: Vec<TabView>,
    pub tab_count: u32,
    pub active: bool,
}

/// The whole space domain in one serializable value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpaceBook {
    spaces: Vec<Space>,
    next_space_id: u64,
    next_tab_id: u64,
    active: Option<SpaceId>,
}

impl Default for SpaceBook {
    fn default() -> Self {
        Self::new()
    }
}

impl SpaceBook {
    pub fn new() -> Self {
        Self {
            spaces: Vec::new(),
            next_space_id: 1,
            next_tab_id: 1,
            active: None,
        }
    }

    fn normalize_name(raw: &str) -> Result<String, SpacesError> {
        let name = raw.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
            return Err(SpacesError::BadName);
        }
        Ok(name.to_string())
    }

    /// The omnibox speaks human addresses, not only canonical URLs:
    /// an entry that names a host without a scheme is completed to
    /// https, the way an address bar treats `example.dev` and
    /// `https://example.dev` as one destination. Everything else — an
    /// unknown scheme, plain text, emptiness — stays refused.
    fn normalize_url(raw: &str) -> Result<String, SpacesError> {
        let url = raw.trim();
        if url.len() > MAX_URL_BYTES {
            return Err(SpacesError::BadUrl);
        }
        if url.starts_with("https://") || url.starts_with("http://") {
            return Ok(url.to_string());
        }
        if Self::is_host_address(url) {
            return Ok(format!("https://{url}"));
        }
        Err(SpacesError::BadUrl)
    }

    /// `true` when the entry names a host the core can complete: a
    /// bare domain, an IP, or `localhost` with an optional port.
    /// Entries that carry a non-web scheme (`file:`, `mailto:`,
    /// `javascript:`) and plain text never complete.
    fn is_host_address(url: &str) -> bool {
        if !url.chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) {
            return false;
        }
        if url.chars().any(char::is_whitespace) {
            return false;
        }
        // `localhost:8080` names a host and a port; its colon is a
        // port separator, not a scheme.
        if url.starts_with("localhost") {
            return true;
        }
        if Self::url_scheme(url).is_some() {
            return false;
        }
        url.contains('.')
    }

    /// The RFC 3986 scheme head when the entry opens with a valid
    /// scheme. A relative reference cannot start with one, so an
    /// empty head reads as no scheme.
    fn url_scheme(url: &str) -> Option<&str> {
        let (head, _) = url.split_once(':')?;
        if head.is_empty() {
            return None;
        }
        let valid = head.chars().enumerate().all(|(i, c)| {
            if i == 0 {
                c.is_ascii_alphabetic()
            } else {
                c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')
            }
        });
        if valid {
            Some(head)
        } else {
            None
        }
    }

    fn space_mut(&mut self, id: SpaceId) -> Result<&mut Space, SpacesError> {
        self.spaces
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or(SpacesError::NoSuchSpace)
    }

    pub fn create_space(&mut self, raw_name: &str, now: u64) -> Result<SpaceId, SpacesError> {
        if self.spaces.len() >= MAX_SPACES {
            return Err(SpacesError::SpaceLimit);
        }
        let name = Self::normalize_name(raw_name)?;
        let id = SpaceId(self.next_space_id);
        self.next_space_id += 1;
        self.spaces.push(Space {
            id,
            name,
            tabs: Vec::new(),
            active_tab: None,
            created_at: now,
        });
        if self.active.is_none() {
            self.active = Some(id);
        }
        Ok(id)
    }

    pub fn rename_space(&mut self, id: SpaceId, raw_name: &str) -> Result<(), SpacesError> {
        let name = Self::normalize_name(raw_name)?;
        let space = self.space_mut(id)?;
        space.name = name;
        Ok(())
    }

    pub fn delete_space(&mut self, id: SpaceId) -> Result<(), SpacesError> {
        let before = self.spaces.len();
        self.spaces.retain(|s| s.id != id);
        if self.spaces.len() == before {
            return Err(SpacesError::NoSuchSpace);
        }
        if self.active == Some(id) {
            self.active = self.spaces.first().map(|s| s.id);
        }
        Ok(())
    }

    pub fn activate_space(&mut self, id: SpaceId) -> Result<(), SpacesError> {
        if !self.spaces.iter().any(|s| s.id == id) {
            return Err(SpacesError::NoSuchSpace);
        }
        self.active = Some(id);
        Ok(())
    }

    pub fn open_tab(
        &mut self,
        space: SpaceId,
        raw_url: &str,
        raw_title: &str,
    ) -> Result<TabId, SpacesError> {
        let url = Self::normalize_url(raw_url)?;
        let tab_id = TabId(self.next_tab_id);
        let title = {
            let t = raw_title.trim();
            if t.is_empty() {
                url.clone()
            } else if t.chars().count() > MAX_TITLE_CHARS {
                return Err(SpacesError::BadTitle);
            } else {
                t.to_string()
            }
        };
        {
            let s = self.space_mut(space)?;
            if s.tabs.len() >= MAX_TABS {
                return Err(SpacesError::TabLimit);
            }
            if s.active_tab.is_none() {
                s.active_tab = Some(tab_id);
            }
            s.tabs.push(Tab { id: tab_id, url, title });
        }
        self.next_tab_id += 1;
        Ok(tab_id)
    }

    pub fn close_tab(&mut self, space: SpaceId, tab: TabId) -> Result<(), SpacesError> {
        let s = self.space_mut(space)?;
        let before = s.tabs.len();
        s.tabs.retain(|t| t.id != tab);
        if s.tabs.len() == before {
            return Err(SpacesError::NoSuchTab);
        }
        if s.active_tab == Some(tab) {
            s.active_tab = s.tabs.last().map(|t| t.id);
        }
        Ok(())
    }

    pub fn activate_tab(&mut self, space: SpaceId, tab: TabId) -> Result<(), SpacesError> {
        let s = self.space_mut(space)?;
        if !s.tabs.iter().any(|t| t.id == tab) {
            return Err(SpacesError::NoSuchTab);
        }
        s.active_tab = Some(tab);
        Ok(())
    }

    pub fn set_tab_title(
        &mut self,
        space: SpaceId,
        tab: TabId,
        raw_title: &str,
    ) -> Result<(), SpacesError> {
        let title = {
            let t = raw_title.trim();
            if t.is_empty() || t.chars().count() > MAX_TITLE_CHARS {
                return Err(SpacesError::BadTitle);
            }
            t.to_string()
        };
        let s = self.space_mut(space)?;
        let target = s
            .tabs
            .iter_mut()
            .find(|t| t.id == tab)
            .ok_or(SpacesError::NoSuchTab)?;
        target.title = title;
        Ok(())
    }

    pub fn active_space(&self) -> Option<&Space> {
        let id = self.active?;
        self.spaces.iter().find(|s| s.id == id)
    }

    pub fn active_id(&self) -> Option<SpaceId> {
        self.active
    }

    pub fn spaces(&self) -> &[Space] {
        &self.spaces
    }

    pub fn view(&self) -> Vec<SpaceView> {
        self.spaces
            .iter()
            .map(|s| SpaceView {
                id: s.id.0,
                name: s.name.clone(),
                tabs: s
                    .tabs
                    .iter()
                    .map(|t| TabView {
                        id: t.id.0,
                        url: t.url.clone(),
                        title: t.title.clone(),
                    })
                    .collect(),
                tab_count: s.tabs.len() as u32,
                active: self.active == Some(s.id),
            })
            .collect()
    }
}
