//! Typed feature flags. Defaults live in code; user overrides win and
//! persist until reset. Flags are an enum, so an unknown key cannot
//! exist on the wire.

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlagKey {
    SplitScreen = 0,
    AdBlocker = 1,
    AutoUpdate = 2,
    NewTabPage = 3,
}

impl FlagKey {
    pub const ALL: [FlagKey; 4] = [
        FlagKey::SplitScreen,
        FlagKey::AdBlocker,
        FlagKey::AutoUpdate,
        FlagKey::NewTabPage,
    ];

    /// Wire form: the variant index as a byte.
    pub fn from_index(index: u8) -> Option<FlagKey> {
        match index {
            0 => Some(FlagKey::SplitScreen),
            1 => Some(FlagKey::AdBlocker),
            2 => Some(FlagKey::AutoUpdate),
            3 => Some(FlagKey::NewTabPage),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FlagKey::SplitScreen => "Split view",
            FlagKey::AdBlocker => "Ad blocker",
            FlagKey::AutoUpdate => "Update check",
            FlagKey::NewTabPage => "New tab page",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            FlagKey::SplitScreen => "Open two panels side by side",
            FlagKey::AdBlocker => "Drop known tracker hosts before load",
            FlagKey::AutoUpdate => "Look for releases on start",
            FlagKey::NewTabPage => "Show the Phantom start page for empty tabs",
        }
    }

    pub fn default_value(self) -> bool {
        match self {
            FlagKey::SplitScreen => false,
            FlagKey::AdBlocker => false,
            FlagKey::AutoUpdate => false,
            FlagKey::NewTabPage => true,
        }
    }
}

/// Flat view for the render layer. Field order is the wire order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlagView {
    pub key: u8,
    pub label: String,
    pub description: String,
    pub enabled: bool,
    pub overridden: bool,
}

/// Defaults plus overrides, serializable whole, so persistence is one
/// snapshot with no schema drift.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FlagRegistry {
    overrides: [Option<bool>; 4],
}

impl FlagRegistry {
    pub fn is_enabled(&self, key: FlagKey) -> bool {
        self.overrides[key as usize]
            .unwrap_or_else(|| key.default_value())
    }

    pub fn set(&mut self, key: FlagKey, value: bool) {
        self.overrides[key as usize] = Some(value);
    }

    pub fn reset(&mut self, key: FlagKey) {
        self.overrides[key as usize] = None;
    }

    pub fn reset_all(&mut self) {
        *self = Self::default();
    }

    pub fn override_count(&self) -> usize {
        self.overrides.iter().filter(|o| o.is_some()).count()
    }

    pub fn view(&self) -> Vec<FlagView> {
        FlagKey::ALL
            .iter()
            .map(|&key| {
                let overridden = self.overrides[key as usize].is_some();
                FlagView {
                    key: key as u8,
                    label: String::from(key.label()),
                    description: String::from(key.description()),
                    enabled: self.is_enabled(key),
                    overridden,
                }
            })
            .collect()
    }
}
