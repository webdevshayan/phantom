//! Guards for the visual contract: readability ratios, scale sanity and
//! token completeness. Fail these and a palette change has broken users.

use super::{Theme, Rgb};

fn assert_readable(fg: Rgb, bg: Rgb, min: f64, label: &str) {
    let ratio = fg.contrast(bg);
    assert!(
        ratio >= min,
        "{}: contrast {:.2} is below the {:.2} floor",
        label,
        ratio,
        min
    );
}

fn check_theme(t: &Theme) {
    let p = t.palette;
    assert_readable(p.text, p.bg, 4.5, "text on bg");
    assert_readable(p.text, p.surface, 4.5, "text on surface");
    assert_readable(p.text_muted, p.surface, 4.5, "muted text on surface");
    assert_readable(p.text_muted, p.bg, 4.5, "muted text on bg");
    assert_readable(p.on_accent, p.accent, 4.5, "on-accent on accent");
    assert_readable(p.accent, p.bg, 4.5, "accent on bg");

    let ty = &t.typography;
    assert!(ty.size_display > ty.size_title, "display must beat title");
    assert!(ty.size_title > ty.size_body, "title must beat body");
    assert!(ty.size_body > ty.size_caption, "body must beat caption");
    assert!(ty.size_caption > ty.size_micro, "caption must beat micro");
    assert!(ty.weight_strong > ty.weight_regular, "weights must differ");

    let s = t.spacing;
    assert!(
        s.xs < s.sm && s.sm < s.md && s.md < s.lg && s.lg < s.xl,
        "spacing scale must rise"
    );
    let r = t.radius;
    assert!(
        r.s < r.m && r.m < r.l && u16::from(r.l) < r.pill,
        "radius scale must rise"
    );
}

#[test]
fn dark_theme_meets_the_readability_contract() {
    check_theme(&Theme::dark());
}

#[test]
fn light_theme_meets_the_readability_contract() {
    check_theme(&Theme::light());
}

#[test]
fn themes_are_distinct_and_labeled() {
    let dark = Theme::dark();
    let light = Theme::light();
    assert_ne!(dark, light);
    assert!(dark.dark, "dark theme must set its flag");
    assert!(!light.dark, "light theme must clear its flag");
    assert_eq!(dark.name, "phantom-dark");
    assert_eq!(light.name, "phantom-light");
}

#[test]
fn css_variables_carry_every_token() {
    let css = Theme::dark().css_variables();
    let required = [
        "--phantom-bg",
        "--phantom-surface",
        "--phantom-surface-alt",
        "--phantom-text",
        "--phantom-text-muted",
        "--phantom-accent",
        "--phantom-on-accent",
        "--phantom-danger",
        "--phantom-success",
        "--phantom-border",
        "--phantom-font-sans",
        "--phantom-font-mono",
        "--phantom-size-display",
        "--phantom-size-title",
        "--phantom-size-body",
        "--phantom-size-caption",
        "--phantom-size-micro",
        "--phantom-weight-regular",
        "--phantom-weight-strong",
        "--phantom-space-xs",
        "--phantom-space-sm",
        "--phantom-space-md",
        "--phantom-space-lg",
        "--phantom-space-xl",
        "--phantom-radius-s",
        "--phantom-radius-m",
        "--phantom-radius-l",
        "--phantom-radius-pill",
    ];
    for key in required {
        assert!(css.contains(key), "css payload misses {}", key);
    }
    assert!(css.starts_with("--phantom-bg:"), "payload must open with bg");
    assert!(css.ends_with(';'), "payload must end with a terminator");
}

#[test]
fn theme_round_trips_through_bincode() {
    for t in [Theme::dark(), Theme::light()] {
        let bytes = bincode::serialize(&t).expect("theme serializes");
        let back: Theme = bincode::deserialize(&bytes).expect("theme deserializes");
        assert_eq!(t, back);
    }
}

#[test]
fn known_pill_value_reaches_the_payload() {
    let css = Theme::dark().css_variables();
    assert!(
        css.contains("--phantom-radius-pill:999px;"),
        "omnibox pill radius must be exact"
    );
    assert!(
        css.contains("--phantom-accent:#F5B33C;"),
        "dark accent must stay amber"
    );
}
