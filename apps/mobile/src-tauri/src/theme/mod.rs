//! The visual contract. Every color, size, weight and radius the render
//! layer may use is declared here, before any widget exists. The layer
//! receives tokens as custom properties and may not invent its own.

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// An 8-bit sRGB color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// `#RRGGBB`, the only color form the render layer receives.
    pub fn css(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Relative luminance per WCAG 2.1.
    fn luminance(self) -> f64 {
        fn channel(v: u8) -> f64 {
            let v = v as f64 / 255.0;
            if v <= 0.039_28 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.212_6 * channel(self.r) + 0.715_2 * channel(self.g) + 0.072_2 * channel(self.b)
    }

    /// Contrast ratio per WCAG 2.1, 1.0 ..= 21.0.
    pub fn contrast(self, other: Rgb) -> f64 {
        let (hi, lo) = if self.luminance() >= other.luminance() {
            (self.luminance(), other.luminance())
        } else {
            (other.luminance(), self.luminance())
        };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Every role the chrome needs. Widgets pick a role, never a raw color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Palette {
    pub bg: Rgb,
    pub surface: Rgb,
    pub surface_alt: Rgb,
    pub text: Rgb,
    pub text_muted: Rgb,
    pub accent: Rgb,
    pub on_accent: Rgb,
    pub danger: Rgb,
    pub success: Rgb,
    pub border: Rgb,
}

/// One type ramp, two weights, two families. No other sizes exist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Typography {
    pub family_sans: String,
    pub family_mono: String,
    pub size_display: u8,
    pub size_title: u8,
    pub size_body: u8,
    pub size_caption: u8,
    pub size_micro: u8,
    pub weight_regular: u16,
    pub weight_strong: u16,
}

/// Five steps of spacing. Widgets snap to the scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spacing {
    pub xs: u8,
    pub sm: u8,
    pub md: u8,
    pub lg: u8,
    pub xl: u8,
}

/// Four corner treatments, including the omnibox pill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Radius {
    pub s: u8,
    pub m: u8,
    pub l: u8,
    pub pill: u16,
}

/// A complete, self-consistent theme.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub dark: bool,
    pub palette: Palette,
    pub typography: Typography,
    pub spacing: Spacing,
    pub radius: Radius,
}

impl Theme {
    /// Ink and amber: deep navy surfaces, a single warm accent.
    pub fn dark() -> Self {
        Self {
            name: String::from("phantom-dark"),
            dark: true,
            palette: Palette {
                bg: Rgb::new(0x0B, 0x0E, 0x14),
                surface: Rgb::new(0x14, 0x19, 0x24),
                surface_alt: Rgb::new(0x1C, 0x22, 0x30),
                text: Rgb::new(0xE9, 0xED, 0xF5),
                text_muted: Rgb::new(0x9A, 0xA3, 0xB6),
                accent: Rgb::new(0xF5, 0xB3, 0x3C),
                on_accent: Rgb::new(0x20, 0x14, 0x05),
                danger: Rgb::new(0xF2, 0x6D, 0x6D),
                success: Rgb::new(0x57, 0xD9, 0xA3),
                border: Rgb::new(0x27, 0x30, 0x43),
            },
            typography: Typography {
                family_sans: String::from(
                    "-apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif",
                ),
                family_mono: String::from(
                    "ui-monospace, 'Cascadia Mono', 'JetBrains Mono', Menlo, Consolas, monospace",
                ),
                size_display: 28,
                size_title: 20,
                size_body: 15,
                size_caption: 13,
                size_micro: 11,
                weight_regular: 400,
                weight_strong: 650,
            },
            spacing: Spacing { xs: 4, sm: 8, md: 12, lg: 20, xl: 28 },
            radius: Radius { s: 6, m: 10, l: 16, pill: 999 },
        }
    }

    /// Day counterpart of the same roles.
    pub fn light() -> Self {
        Self {
            name: String::from("phantom-light"),
            dark: false,
            palette: Palette {
                bg: Rgb::new(0xF5, 0xF6, 0xF8),
                surface: Rgb::new(0xFF, 0xFF, 0xFF),
                surface_alt: Rgb::new(0xE9, 0xEB, 0xEF),
                text: Rgb::new(0x16, 0x1B, 0x25),
                text_muted: Rgb::new(0x5A, 0x63, 0x75),
                accent: Rgb::new(0x7C, 0x52, 0x05),
                on_accent: Rgb::new(0xFF, 0xFF, 0xFF),
                danger: Rgb::new(0xC2, 0x34, 0x34),
                success: Rgb::new(0x1F, 0x7A, 0x4D),
                border: Rgb::new(0xD5, 0xD9, 0xE0),
            },
            typography: Typography {
                family_sans: String::from(
                    "-apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif",
                ),
                family_mono: String::from(
                    "ui-monospace, 'Cascadia Mono', 'JetBrains Mono', Menlo, Consolas, monospace",
                ),
                size_display: 28,
                size_title: 20,
                size_body: 15,
                size_caption: 13,
                size_micro: 11,
                weight_regular: 400,
                weight_strong: 650,
            },
            spacing: Spacing { xs: 4, sm: 8, md: 12, lg: 20, xl: 28 },
            radius: Radius { s: 6, m: 10, l: 16, pill: 999 },
        }
    }

    /// The whole theme as `--phantom-*` custom properties. This string is
    /// the only styling payload that ever crosses the wire.
    pub fn css_variables(&self) -> String {
        let p = &self.palette;
        let t = &self.typography;
        let s = &self.spacing;
        let r = &self.radius;
        let mut out = String::with_capacity(512);
        out.push_str("--phantom-bg:");
        out.push_str(&p.bg.css());
        out.push(';');
        out.push_str("--phantom-surface:");
        out.push_str(&p.surface.css());
        out.push(';');
        out.push_str("--phantom-surface-alt:");
        out.push_str(&p.surface_alt.css());
        out.push(';');
        out.push_str("--phantom-text:");
        out.push_str(&p.text.css());
        out.push(';');
        out.push_str("--phantom-text-muted:");
        out.push_str(&p.text_muted.css());
        out.push(';');
        out.push_str("--phantom-accent:");
        out.push_str(&p.accent.css());
        out.push(';');
        out.push_str("--phantom-on-accent:");
        out.push_str(&p.on_accent.css());
        out.push(';');
        out.push_str("--phantom-danger:");
        out.push_str(&p.danger.css());
        out.push(';');
        out.push_str("--phantom-success:");
        out.push_str(&p.success.css());
        out.push(';');
        out.push_str("--phantom-border:");
        out.push_str(&p.border.css());
        out.push(';');
        out.push_str("--phantom-font-sans:");
        out.push_str(&t.family_sans);
        out.push(';');
        out.push_str("--phantom-font-mono:");
        out.push_str(&t.family_mono);
        out.push(';');
        for (key, value) in [
            ("--phantom-size-display", t.size_display),
            ("--phantom-size-title", t.size_title),
            ("--phantom-size-body", t.size_body),
            ("--phantom-size-caption", t.size_caption),
            ("--phantom-size-micro", t.size_micro),
        ] {
            out.push_str(key);
            out.push(':');
            out.push_str(&format!("{}px", value));
            out.push(';');
        }
        for (key, value) in [
            ("--phantom-weight-regular", t.weight_regular),
            ("--phantom-weight-strong", t.weight_strong),
        ] {
            out.push_str(key);
            out.push(':');
            out.push_str(&value.to_string());
            out.push(';');
        }
        for (key, value) in [
            ("--phantom-space-xs", s.xs),
            ("--phantom-space-sm", s.sm),
            ("--phantom-space-md", s.md),
            ("--phantom-space-lg", s.lg),
            ("--phantom-space-xl", s.xl),
        ] {
            out.push_str(key);
            out.push(':');
            out.push_str(&format!("{}px", value));
            out.push(';');
        }
        for (key, value) in [
            ("--phantom-radius-s", r.s),
            ("--phantom-radius-m", r.m),
            ("--phantom-radius-l", r.l),
        ] {
            out.push_str(key);
            out.push(':');
            out.push_str(&format!("{}px", value));
            out.push(';');
        }
        out.push_str("--phantom-radius-pill:");
        out.push_str(&format!("{}px", r.pill));
        out.push(';');
        out
    }
}
