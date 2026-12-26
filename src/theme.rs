// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Standard §11 role tokens for the diagnostic tags.
//!
//! Rendezvous adopts the default `steelbore` palette and its
//! `steelbore-high-contrast` sibling. Values are copied from the
//! `steelbore-color-palette` bundle's `assets/steelbore.toml`
//! (`[themes.steelbore]` and `[themes.steelbore-high-contrast]`); this module
//! is the only place they appear, and nothing outside it names a color.

/// A 24-bit color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rgb(pub(crate) u8, pub(crate) u8, pub(crate) u8);

/// The §11.1 role tokens the diagnostics use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Theme {
    pub(crate) slug: &'static str,
    /// Canvas fill (the TUI's background).
    pub(crate) background: Rgb,
    /// Panel fill; never a text color (§11.0.1).
    pub(crate) surface: Rgb,
    /// Borders and table headers.
    pub(crate) border: Rgb,
    /// The selected row.
    pub(crate) focus: Rgb,
    pub(crate) error: Rgb,
    pub(crate) warning: Rgb,
    pub(crate) success: Rgb,
    pub(crate) structure: Rgb,
    pub(crate) accent: Rgb,
    pub(crate) foreground: Rgb,
}

/// `[themes.steelbore]`.
pub(crate) const STEELBORE: Theme = Theme {
    slug: "steelbore",
    background: Rgb(0x00, 0x00, 0x27),
    surface: Rgb(0x0E, 0x2A, 0x47),
    border: Rgb(0x8A, 0x6C, 0xFF),
    focus: Rgb(0xB4, 0xFF, 0x00),
    error: Rgb(0xFF, 0x3B, 0x3B),
    warning: Rgb(0xE4, 0x45, 0xFF),
    success: Rgb(0xB4, 0xFF, 0x00),
    structure: Rgb(0x8A, 0x6C, 0xFF),
    accent: Rgb(0xFF, 0x5E, 0x00),
    foreground: Rgb(0xD9, 0xDE, 0xE5),
};

/// `[themes.steelbore-high-contrast]` — the accessible-mode sibling.
pub(crate) const STEELBORE_HIGH_CONTRAST: Theme = Theme {
    slug: "steelbore-high-contrast",
    background: Rgb(0x00, 0x00, 0x27),
    surface: Rgb(0x0E, 0x2A, 0x47),
    border: Rgb(0xB3, 0xA1, 0xFF),
    focus: Rgb(0xB4, 0xFF, 0x00),
    error: Rgb(0xFF, 0x7A, 0x7A),
    warning: Rgb(0xEE, 0x7B, 0xFF),
    success: Rgb(0xB4, 0xFF, 0x00),
    structure: Rgb(0xB3, 0xA1, 0xFF),
    accent: Rgb(0xFF, 0x8A, 0x3D),
    foreground: Rgb(0xD9, 0xDE, 0xE5),
};

/// The outcome of theme resolution: a palette, or none (`steelbore-mono`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Resolved {
    Color(Theme),
    Mono,
}

/// Resolves the theme from the accessible-mode flag and `SPACECRAFT_THEME`.
///
/// Returns the theme and, when the declared slug is not one Rendezvous
/// carries, that slug — so the caller can report the fall-through under
/// `--verbose`. An unknown slug never fails (§11.6).
pub(crate) fn resolve(accessible: bool, declared: Option<&str>) -> (Resolved, Option<String>) {
    let (base, unknown) = match declared {
        None | Some("" | "steelbore") => (STEELBORE, None),
        Some("steelbore-high-contrast") => (STEELBORE_HIGH_CONTRAST, None),
        Some("steelbore-mono") => return (Resolved::Mono, None),
        Some(other) => (STEELBORE, Some(other.to_owned())),
    };
    if accessible {
        (Resolved::Color(STEELBORE_HIGH_CONTRAST), unknown)
    } else {
        (Resolved::Color(base), unknown)
    }
}

/// Wraps `text` in a 24-bit foreground escape, optionally bold or dim.
pub(crate) fn paint(text: &str, color: Rgb, weight: Weight) -> String {
    let Rgb(r, g, b) = color;
    let attr = match weight {
        Weight::Normal => "",
        Weight::Bold => "1;",
    };
    format!("\u{1b}[{attr}38;2;{r};{g};{b}m{text}\u{1b}[0m")
}

/// Text weight for [`paint`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Weight {
    Normal,
    Bold,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessible_mode_selects_high_contrast() {
        assert_eq!(
            resolve(true, None).0,
            Resolved::Color(STEELBORE_HIGH_CONTRAST)
        );
    }

    #[test]
    fn unknown_slug_falls_through_to_default() {
        let (theme, unknown) = resolve(false, Some("solarized-dark"));
        assert_eq!(theme, Resolved::Color(STEELBORE));
        assert_eq!(unknown.as_deref(), Some("solarized-dark"));
    }

    #[test]
    fn mono_disables_color() {
        assert_eq!(resolve(true, Some("steelbore-mono")).0, Resolved::Mono);
    }
}
