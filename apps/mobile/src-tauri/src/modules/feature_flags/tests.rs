//! Coverage for the flag registry: precedence, reset and wire indices.

use super::*;

#[test]
fn defaults_hold_until_overridden() {
    let r = FlagRegistry::default();
    assert!(!r.is_enabled(FlagKey::SplitScreen));
    assert!(!r.is_enabled(FlagKey::AdBlocker));
    assert!(!r.is_enabled(FlagKey::AutoUpdate));
    assert!(r.is_enabled(FlagKey::NewTabPage), "the start page ships on");
    assert_eq!(r.override_count(), 0);
}

#[test]
fn overrides_win_and_reset_restores() {
    let mut r = FlagRegistry::default();
    r.set(FlagKey::SplitScreen, true);
    assert!(r.is_enabled(FlagKey::SplitScreen));
    assert_eq!(r.override_count(), 1);
    r.set(FlagKey::SplitScreen, false);
    assert!(!r.is_enabled(FlagKey::SplitScreen));
    assert_eq!(r.override_count(), 1, "one slot per key");
    r.reset(FlagKey::SplitScreen);
    assert!(!r.is_enabled(FlagKey::SplitScreen), "back to default");
    assert_eq!(r.override_count(), 0);
    r.set(FlagKey::AdBlocker, true);
    r.reset_all();
    assert_eq!(r.override_count(), 0);
    assert!(!r.is_enabled(FlagKey::AdBlocker));
}

#[test]
fn registry_round_trips_through_bincode() {
    let mut r = FlagRegistry::default();
    r.set(FlagKey::AutoUpdate, true);
    let bytes = bincode::serialize(&r).expect("serialize");
    let back: FlagRegistry = bincode::deserialize(&bytes).expect("deserialize");
    assert_eq!(r, back);
    assert!(back.is_enabled(FlagKey::AutoUpdate));
}

#[test]
fn wire_indices_are_stable() {
    for (index, key) in FlagKey::ALL.iter().enumerate() {
        assert_eq!(FlagKey::from_index(index as u8), Some(*key));
        assert!(!key.label().is_empty());
        assert!(!key.description().is_empty());
    }
    assert_eq!(FlagKey::from_index(4), None);
    assert_eq!(FlagKey::from_index(255), None);
}

#[test]
fn views_carry_labels_and_override_state() {
    let mut r = FlagRegistry::default();
    r.set(FlagKey::NewTabPage, false);
    let views = r.view();
    assert_eq!(views.len(), 4);
    let start = views.iter().find(|v| v.key == FlagKey::NewTabPage as u8).expect("start");
    assert!(!start.enabled);
    assert!(start.overridden);
    let split = views.iter().find(|v| v.key == FlagKey::SplitScreen as u8).expect("split");
    assert!(!split.enabled);
    assert!(!split.overridden);
}
