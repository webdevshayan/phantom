//! Behavior coverage for the space domain: validation, limits, focus
//! rules and the flattened view.

use super::*;

#[test]
fn first_space_becomes_active() {
    let mut b = SpaceBook::new();
    let id = b.create_space("Work", 10).expect("create");
    assert_eq!(b.active_id(), Some(id));
    let _ = b.create_space("Play", 11).expect("create");
    assert_eq!(b.active_id(), Some(id), "the first space keeps focus");
}

#[test]
fn names_are_trimmed_and_bounded() {
    let mut b = SpaceBook::new();
    assert!(matches!(b.create_space("   ", 1), Err(SpacesError::BadName)));
    assert!(matches!(b.create_space("", 1), Err(SpacesError::BadName)));
    let long = "x".repeat(MAX_NAME_CHARS + 1);
    assert!(matches!(b.create_space(&long, 1), Err(SpacesError::BadName)));
    let id = b.create_space("  Deep  ", 1).expect("trimmed name");
    let space = b.spaces().iter().find(|s| s.id == id).expect("exists");
    assert_eq!(space.name, "Deep");
}

#[test]
fn urls_must_be_web() {
    let mut b = SpaceBook::new();
    let id = b.create_space("Work", 1).expect("create");
    assert!(matches!(b.open_tab(id, "ftp://x", ""), Err(SpacesError::BadUrl)));
    assert!(matches!(
        b.open_tab(id, "javascript:alert(1)", ""),
        Err(SpacesError::BadUrl)
    ));
    assert!(matches!(b.open_tab(id, "   ", ""), Err(SpacesError::BadUrl)));
    let long = "https://x.dev/".repeat(300);
    assert!(matches!(b.open_tab(id, &long, ""), Err(SpacesError::BadUrl)));
    b.open_tab(id, "https://x.dev", "").expect("https works");
    b.open_tab(id, "http://x.dev", "").expect("http works");
}

#[test]
fn scheme_less_addresses_complete_to_https() {
    let mut b = SpaceBook::new();
    let id = b.create_space("Work", 1).expect("create");
    let cases = [
        ("chat.z.ai", "https://chat.z.ai"),
        ("  example.dev  ", "https://example.dev"),
        ("localhost", "https://localhost"),
        ("localhost:8080", "https://localhost:8080"),
        ("1.2.3.4", "https://1.2.3.4"),
        ("x.dev/docs?mode=night", "https://x.dev/docs?mode=night"),
    ];
    for (raw, expected) in cases {
        let t = b.open_tab(id, raw, "").expect(raw);
        let space = b.spaces().iter().find(|s| s.id == id).expect("exists");
        let tab = space.tabs.iter().find(|tab| tab.id == t).expect("tab");
        assert_eq!(tab.url, expected, "{raw} completes to {expected}");
        assert_eq!(
            tab.title, expected,
            "an inherited title carries the completed url"
        );
    }
}

#[test]
fn non_web_entries_stay_refused() {
    let mut b = SpaceBook::new();
    let id = b.create_space("Work", 1).expect("create");
    for raw in [
        "file:///etc/hosts",
        "mailto:x@y.dev",
        "data:text/html,hi",
        "tel:123",
        "hello world",
        "plain text",
        "//cdn.example.dev/lib.js",
        ":8080",
        "4:3",
    ] {
        assert!(
            matches!(b.open_tab(id, raw, ""), Err(SpacesError::BadUrl)),
            "{raw} is not a web address"
        );
    }
}

#[test]
fn tabs_are_bounded_and_ids_advance() {
    let mut b = SpaceBook::new();
    let id = b.create_space("Work", 1).expect("create");
    for _ in 0..MAX_TABS {
        b.open_tab(id, "https://x.dev", "").expect("tab");
    }
    assert!(matches!(
        b.open_tab(id, "https://x.dev", ""),
        Err(SpacesError::TabLimit)
    ));
    let views = b.view();
    assert_eq!(views[0].tab_count, MAX_TABS as u32);
}

#[test]
fn spaces_are_bounded() {
    let mut b = SpaceBook::new();
    for n in 0..MAX_SPACES {
        b.create_space(&format!("s{n}"), n as u64).expect("space");
    }
    assert!(matches!(
        b.create_space("one more", 0),
        Err(SpacesError::SpaceLimit)
    ));
}

#[test]
fn deleting_the_active_space_moves_focus() {
    let mut b = SpaceBook::new();
    let a = b.create_space("A", 1).expect("a");
    let c = b.create_space("B", 2).expect("b");
    let _ = b.create_space("C", 3).expect("c");
    b.activate_space(c).expect("activate");
    b.delete_space(c).expect("delete");
    assert_eq!(
        b.active_id(),
        Some(a),
        "focus falls back to the first space"
    );
    assert!(matches!(b.delete_space(c), Err(SpacesError::NoSuchSpace)));
}

#[test]
fn closing_the_active_tab_moves_focus() {
    let mut b = SpaceBook::new();
    let s = b.create_space("Work", 1).expect("space");
    let t1 = b.open_tab(s, "https://a.dev", "A").expect("t1");
    let t2 = b.open_tab(s, "https://b.dev", "B").expect("t2");
    b.activate_tab(s, t1).expect("activate");
    b.close_tab(s, t1).expect("close");
    let space = b.active_space().expect("active");
    assert_eq!(space.active_tab, Some(t2), "focus lands on the next tab");
    assert!(matches!(b.close_tab(s, t1), Err(SpacesError::NoSuchTab)));
}

#[test]
fn empty_titles_inherit_the_url() {
    let mut b = SpaceBook::new();
    let s = b.create_space("Work", 1).expect("space");
    let t = b.open_tab(s, "https://x.dev", "   ").expect("tab");
    let space = b.active_space().expect("active");
    let tab = space.tabs.iter().find(|t2| t2.id == t).expect("tab");
    assert_eq!(tab.title, "https://x.dev");
}

#[test]
fn titles_are_settable_and_bounded() {
    let mut b = SpaceBook::new();
    let s = b.create_space("Work", 1).expect("space");
    let t = b.open_tab(s, "https://x.dev", "").expect("tab");
    b.set_tab_title(s, t, "  Docs  ").expect("title");
    let space = b.active_space().expect("active");
    let tab = space.tabs.iter().find(|t2| t2.id == t).expect("tab");
    assert_eq!(tab.title, "Docs");
    let long = "y".repeat(MAX_TITLE_CHARS + 1);
    assert!(matches!(b.set_tab_title(s, t, &long), Err(SpacesError::BadTitle)));
    assert!(matches!(b.set_tab_title(s, t, "  "), Err(SpacesError::BadTitle)));
}

#[test]
fn views_expose_flattened_ids_and_focus() {
    let mut b = SpaceBook::new();
    let a = b.create_space("Alpha", 1).expect("a");
    let _ = b.create_space("Beta", 2).expect("beta");
    let t = b.open_tab(a, "https://x.dev", "X").expect("tab");
    let views = b.view();
    assert_eq!(views.len(), 2);
    assert!(views[0].active, "the first space is active");
    assert!(!views[1].active);
    assert_eq!(views[0].tabs.len(), 1);
    assert_eq!(views[0].tabs[0].id, t.0);
    assert_eq!(views[0].tab_count, 1);
}

#[test]
fn book_round_trips_through_bincode() {
    let mut b = SpaceBook::new();
    let s = b.create_space("Work", 5).expect("space");
    b.open_tab(s, "https://x.dev", "X").expect("tab");
    let bytes = bincode::serialize(&b).expect("serialize");
    let back: SpaceBook = bincode::deserialize(&bytes).expect("deserialize");
    assert_eq!(b, back);
    assert_eq!(back.active_id(), Some(s));
}
