//! Coverage for the draft vault: origin normalization, sensitive-field
//! filtering, caps, expiry and space isolation.

use super::*;
use crate::modules::spaces::SpaceId;

const S: SpaceId = SpaceId(7);

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| (String::from(*k), String::from(*v)))
        .collect()
}

#[test]
fn drafts_round_trip_per_space_and_origin() {
    let mut v = FormVault::new();
    v.save(
        S,
        "https://Mail.example.com/inbox",
        "compose",
        &fields(&[("to", "a@b.dev"), ("body", "hi")]),
        10,
    )
    .expect("save");
    let d = v
        .load(S, "https://mail.example.com/", "compose")
        .expect("hit");
    assert_eq!(d.fields, fields(&[("to", "a@b.dev"), ("body", "hi")]));
    assert_eq!(d.updated_at, 10);
    assert!(v.load(S, "https://mail.example.com/", "other").is_none());
    assert!(
        v.load(SpaceId(8), "https://mail.example.com/", "compose").is_none(),
        "one space can never read another space's drafts"
    );
    assert!(
        v.load(S, "http://mail.example.com/", "compose").is_none(),
        "the scheme is part of the origin"
    );
}

#[test]
fn sensitive_fields_never_reach_the_vault() {
    let mut v = FormVault::new();
    v.save(
        S,
        "https://bank.test",
        "login",
        &fields(&[("user", "kim"), ("password", "hunter2"), ("CARD Number", "4111")]),
        1,
    )
    .expect("save");
    let d = v.load(S, "https://bank.test", "login").expect("hit");
    assert_eq!(d.fields, fields(&[("user", "kim")]));
}

#[test]
fn the_autocomplete_vocabulary_is_dropped_by_the_hints() {
    let mut v = FormVault::new();
    v.save(
        S,
        "https://pay.test",
        "checkout",
        &fields(&[
            ("cc-number", "4111111111111111"),
            ("CC-CSC", "123"),
            ("billing-cc-exp", "12/30"),
            ("sms one-time-code", "000000"),
            ("item", "notebook"),
        ]),
        1,
    )
    .expect("save");
    let d = v.load(S, "https://pay.test", "checkout").expect("hit");
    assert_eq!(
        d.fields,
        fields(&[("item", "notebook")]),
        "only the harmless field survives, whatever case or prefix it wears"
    );
}

#[test]
fn a_draft_that_turns_fully_sensitive_disappears() {
    let mut v = FormVault::new();
    v.save(S, "https://bank.test", "login", &fields(&[("user", "kim")]), 1)
        .expect("save");
    assert_eq!(v.len(), 1);
    v.save(S, "https://bank.test", "login", &fields(&[("password", "x")]), 2)
        .expect("save");
    assert!(v.is_empty(), "an all-sensitive draft removes the slot");
}

#[test]
fn validation_rejects_bad_input() {
    let mut v = FormVault::new();
    assert!(matches!(
        v.save(S, "ftp://x", "f", &fields(&[("a", "1")]), 1),
        Err(DraftsError::BadOrigin)
    ));
    assert!(matches!(
        v.save(S, "https://user@x", "f", &fields(&[("a", "1")]), 1),
        Err(DraftsError::BadOrigin)
    ));
    assert!(matches!(
        v.save(S, "https://x", "   ", &fields(&[("a", "1")]), 1),
        Err(DraftsError::BadFormId)
    ));
    assert!(matches!(
        v.save(S, "https://x", "f", &fields(&[("  ", "1")]), 1),
        Err(DraftsError::BadFieldName)
    ));
    let big = String::from("v").repeat(MAX_VALUE_BYTES + 1);
    assert!(matches!(
        v.save(S, "https://x", "f", &fields(&[("a", big.as_str())]), 1),
        Err(DraftsError::ValueTooLarge)
    ));
    let many: Vec<(String, String)> = (0..MAX_FIELDS + 1)
        .map(|i| (format!("f{i}"), String::from("1")))
        .collect();
    assert!(matches!(
        v.save(S, "https://x", "f", &many, 1),
        Err(DraftsError::TooManyFields)
    ));
}

#[test]
fn the_store_evicts_oldest_beyond_the_cap() {
    let mut v = FormVault::new();
    for i in 0..MAX_DRAFTS {
        v.save(S, "https://x", &format!("f{i}"), &fields(&[("a", "1")]), i as u64)
            .expect("save");
    }
    assert_eq!(v.len(), MAX_DRAFTS);
    v.save(S, "https://x", "brand-new", &fields(&[("a", "1")]), 99_999)
        .expect("save");
    assert_eq!(v.len(), MAX_DRAFTS, "the cap holds after eviction");
    assert!(v.load(S, "https://x", "f0").is_none(), "the oldest is gone");
    assert!(v.load(S, "https://x", "brand-new").is_some());
}

#[test]
fn clearing_respects_space_boundaries() {
    let mut v = FormVault::new();
    let other = SpaceId(9);
    v.save(S, "https://x", "f", &fields(&[("a", "1")]), 1).expect("s");
    v.save(other, "https://x", "f", &fields(&[("a", "1")]), 1).expect("o");
    assert_eq!(v.clear_space(S), 1);
    assert_eq!(v.len(), 1);
    assert_eq!(v.clear_all(), 1);
    assert!(v.is_empty());
}

#[test]
fn expiry_purges_stale_drafts() {
    let mut v = FormVault::new();
    v.save(S, "https://x", "old", &fields(&[("a", "1")]), 1).expect("old");
    v.save(S, "https://x", "fresh", &fields(&[("a", "1")]), 90_000)
        .expect("fresh");
    assert_eq!(v.purge_expired(DRAFT_TTL_SECS + 10), 1);
    assert!(v.load(S, "https://x", "fresh").is_some());
    assert!(v.load(S, "https://x", "old").is_none());
}

#[test]
fn summaries_group_by_origin_newest_first() {
    let mut v = FormVault::new();
    v.save(S, "https://beta.test", "f", &fields(&[("a", "1")]), 5).expect("b");
    v.save(S, "https://alpha.test", "f", &fields(&[("a", "1")]), 50).expect("a");
    v.save(S, "https://alpha.test", "g", &fields(&[("b", "2")]), 60).expect("a2");
    let views = v.summaries();
    assert_eq!(views.len(), 2);
    assert_eq!(views[0].origin, "https://alpha.test");
    assert_eq!(views[0].drafts, 2);
    assert_eq!(views[0].updated_at, 60);
    assert_eq!(views[1].origin, "https://beta.test");
}

#[test]
fn vault_round_trips_through_bincode() {
    let mut v = FormVault::new();
    v.save(S, "https://x", "f", &fields(&[("a", "1")]), 3).expect("save");
    let bytes = bincode::serialize(&v).expect("serialize");
    let back: FormVault = bincode::deserialize(&bytes).expect("deserialize");
    assert_eq!(v, back);
}
