//! The app's saved look settings (brightness and accent) and their mapping onto the framework's themes. Colours,
//! sizes and the rest of the style come from the framework's tokens; nothing here paints.

use craft::theme::{AccentSeeds, Mode, Rgba, ThemeId};
use egui::{Color32, FontFamily, FontId};
use serde::{Deserialize, Serialize};

use crate::i18n::n_;

/// The built-in theme of the Light and Dark brightness levels.
const THEME: &str = "craft.vectorcraft-modern";

/// The built-in theme of the Medium light and Medium dark brightness levels.
const THEME_MEDIUM: &str = "craft.vectorcraft-modern-medium";

/// Settings › Interface › Brightness: the greys of the interface. The 3D and 2D views keep their
/// studio slate in every level (they show a render, not chrome).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Brightness {
    Dark,
    MediumLight,
    Light,
    /// Charcoal, the default. An unknown value (a newer settings file) loads as this (serde wants
    /// it last).
    #[default]
    #[serde(other)]
    MediumDark,
}

impl Brightness {
    pub const ALL: [Brightness; 4] = [Brightness::Dark, Brightness::MediumDark, Brightness::MediumLight, Brightness::Light];

    /// The English label (translated where it is shown).
    pub fn label(self) -> &'static str {
        match self {
            Brightness::Dark => n_("Dark"),
            Brightness::MediumDark => n_("Medium dark"),
            Brightness::MediumLight => n_("Medium light"),
            Brightness::Light => n_("Light"),
        }
    }

    /// The built-in theme and mode this level shows.
    pub fn theme(self) -> (ThemeId, Mode) {
        let (id, mode) = match self {
            Brightness::Light => (THEME, Mode::Light),
            Brightness::Dark => (THEME, Mode::Dark),
            Brightness::MediumLight => (THEME_MEDIUM, Mode::Light),
            Brightness::MediumDark => (THEME_MEDIUM, Mode::Dark),
        };
        // The ids are constants that a test checks; the match only keeps non-test code from panicking.
        let id = match ThemeId::parse(id) {
            Ok(id) => id,
            Err(_) => ThemeId::suite_default(),
        };
        (id, mode)
    }
}

/// Settings › Interface › Accent color: the one colour for what is on, chosen or focused. Copper,
/// the default, is the app icon's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Accent {
    Coral,
    Blue,
    Violet,
    Green,
    Amber,
    Pink,
    /// An unknown value (a newer settings file) loads as this (serde wants it last).
    #[default]
    #[serde(other)]
    Copper,
}

impl Accent {
    pub const ALL: [Accent; 7] = [Accent::Copper, Accent::Coral, Accent::Blue, Accent::Violet, Accent::Green, Accent::Amber, Accent::Pink];

    /// The English label (translated where it is shown).
    pub fn label(self) -> &'static str {
        match self {
            Accent::Copper => n_("Copper"),
            Accent::Coral => n_("Coral"),
            Accent::Blue => n_("Blue"),
            Accent::Violet => n_("Violet"),
            Accent::Green => n_("Green"),
            Accent::Amber => n_("Amber"),
            Accent::Pink => n_("Pink"),
        }
    }

    /// The accent the theme derives its ramp from: a deeper shade on light panels and a brighter one on dark ones.
    /// These are the seeds of the saved accents; Copper's come from the app icon (#c2672b,
    /// assets/app-icon/texturecraft.svg).
    pub fn seeds(self) -> AccentSeeds {
        let (light, dark) = match self {
            Accent::Copper => (0xae5419, 0xe58a4e),
            Accent::Coral => (0xd9472f, 0xf06a52),
            Accent::Blue => (0x2563eb, 0x5b96ff),
            Accent::Violet => (0x7146dc, 0xa98bff),
            Accent::Green => (0x16955a, 0x3fcf8e),
            Accent::Amber => (0xb06d06, 0xf5b544),
            Accent::Pink => (0xcc3672, 0xf36aa3),
        };
        let rgba = |hex: u32| Rgba([(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255]);
        AccentSeeds { light: rgba(light), dark: rgba(dark) }
    }
}

<<<<<<< HEAD
=======
const fn hex(s: u32) -> Color32 {
    Color32::from_rgb((s >> 16) as u8, (s >> 8) as u8, s as u8)
}

// Match egui's built-in modal backdrop opacity
const DIALOG_BACKDROP_ALPHA: u8 = 100;

/// Colors and metrics used across the UI, fetched each frame with [`Tokens::get`]. Never
/// hard-code a colour elsewhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    /// Light lettering on dark faces (false for the light brightness levels).
    pub dark: bool,
    /// The window's frame: menu bar, status bar and the margins around the cards.
    pub chrome: Color32,
    /// Card faces: dock panels, tool bar, tool shelf, rail.
    pub panel: Color32,
    /// Insets on a card: list rows, output templates.
    pub row: Color32,
    pub row_hover: Color32,
    /// Selected rows: the panel tinted towards the accent.
    pub row_selected: Color32,
    /// Hairlines inside cards.
    pub separator: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_strong: Color32,
    /// What is on, chosen or focused.
    pub accent: Color32,
    /// Buttons filled with the accent (white lettering).
    pub accent_strong: Color32,
    /// Accent-tinted fills: selected buttons and text, drop targets.
    pub accent_dim: Color32,
    /// Text fields.
    pub field: Color32,
    pub field_border: Color32,
    /// Flat button faces.
    pub button: Color32,
    /// Slider rails and outlines that must show on a card.
    pub button_border: Color32,
    /// The well behind an active tool or a toggled button (accent-tinted).
    pub tool_active: Color32,
    pub danger: Color32,
    /// Warnings and the mask-view marker.
    pub warning: Color32,
    /// The 3D and 2D views' background (the middle of the renderer's studio backdrop): a dark,
    /// faintly cool slate in every brightness, so colors are judged against the same ground.
    pub viewport: Color32,
    /// Lettering drawn over the views (always on their dark slate).
    pub viewport_text: Color32,
    /// The accent drawn over the views (its dark-panel shade, whatever the brightness).
    pub viewport_accent: Color32,
    /// The veil over the interface behind an open dialog, which waits for the dialog's answer.
    pub backdrop: Color32,
    pub radius: u8,
}

impl Default for Tokens {
    fn default() -> Self {
        Tokens::for_brightness(Brightness::default()).with_accent(Accent::default())
    }
}

impl Tokens {
    /// The greys of brightness `b` (VectorCraft's values, mapped onto these names); the accent
    /// colours are placeholders until [`Tokens::with_accent`].
    pub fn for_brightness(b: Brightness) -> Self {
        let base = Tokens {
            dark: true,
            chrome: hex(0x0b0d12),
            panel: hex(0x181b22),
            row: hex(0x13161c),
            row_hover: hex(0x262b35),
            row_selected: hex(0x3a2a2c),
            separator: hex(0x232832),
            text: hex(0xdfe4ec),
            text_dim: hex(0x969faf),
            text_strong: hex(0xffffff),
            accent: hex(0xe58a4e),
            accent_strong: hex(0xc2672b),
            accent_dim: hex(0x5a3e30),
            field: hex(0x0f1116),
            field_border: hex(0x2c323e),
            button: hex(0x282d37),
            button_border: hex(0x4a5363),
            tool_active: hex(0x2f3541),
            danger: hex(0xe0554a),
            warning: hex(0xe0b040),
            viewport: hex(0x272b31),
            viewport_text: hex(0x9aa1ad),
            viewport_accent: hex(0xe58a4e),
            backdrop: Color32::from_black_alpha(DIALOG_BACKDROP_ALPHA),
            radius: 5,
        };
        let light = Tokens { dark: false, text: hex(0x1b1f27), text_strong: hex(0x000000), danger: hex(0xc8372d), warning: hex(0x8f5f00), ..base };
        match b {
            Brightness::Dark => base,
            Brightness::MediumDark => Tokens {
                chrome: hex(0x1b1f27),
                panel: hex(0x272c36),
                row: hex(0x21262f),
                row_hover: hex(0x353c49),
                separator: hex(0x323946),
                text: hex(0xe4e9f1),
                text_dim: hex(0x99a2b2),
                field: hex(0x1a1e26),
                field_border: hex(0x3a414e),
                button: hex(0x39404d),
                button_border: hex(0x5a6476),
                tool_active: hex(0x3d4553),
                ..base
            },
            Brightness::MediumLight => Tokens {
                chrome: hex(0xc4cad4),
                panel: hex(0xd3d8e0),
                row: hex(0xc9cfd8),
                row_hover: hex(0xc5ccd6),
                separator: hex(0xbcc3ce),
                text_dim: hex(0x4a5160),
                field: hex(0xe9ecf1),
                field_border: hex(0x9aa2b0),
                button: hex(0xc9d0da),
                button_border: hex(0x8a93a2),
                tool_active: hex(0xb6bec9),
                ..light
            },
            Brightness::Light => Tokens {
                chrome: hex(0xe6e9ee),
                panel: hex(0xf3f5f8),
                row: hex(0xe9ecf1),
                row_hover: hex(0xe3e7ed),
                separator: hex(0xdde1e8),
                text_dim: hex(0x58606e),
                field: hex(0xffffff),
                field_border: hex(0xc3c9d3),
                button: hex(0xe3e7ed),
                button_border: hex(0xa4abb8),
                tool_active: hex(0xd5dbe3),
                ..light
            },
        }
    }

    /// These tokens with `accent`: the accent, buttons filled with it, and selected rows, active
    /// tools and selections (the panel tinted towards it).
    pub fn with_accent(self, accent: Accent) -> Self {
        let (a, strong) = accent.colors(self.dark);
        let tint = |k: f32| {
            let mix = |p: u8, q: u8| (f32::from(p) + (f32::from(q) - f32::from(p)) * k).round() as u8;
            Color32::from_rgb(mix(self.panel.r(), a.r()), mix(self.panel.g(), a.g()), mix(self.panel.b(), a.b()))
        };
        Tokens {
            accent: a,
            accent_strong: strong,
            accent_dim: tint(0.4),
            row_selected: tint(if self.dark { 0.24 } else { 0.2 }),
            tool_active: tint(if self.dark { 0.3 } else { 0.24 }),
            viewport_accent: accent.colors(true).0,
            ..self
        }
    }

    /// The tokens [`apply`] installed (the defaults before the first frame).
    pub fn get(ctx: &egui::Context) -> Tokens {
        ctx.data(|d| d.get_temp::<Tokens>(egui::Id::NULL)).unwrap_or_default()
    }

    pub fn cr(&self) -> CornerRadius {
        CornerRadius::same(self.radius)
    }
}

/// The corner radius of floating windows and menus.
pub const CARD_RADIUS: u8 = 8;

/// The window-frame gap between neighbouring cards and dock groups (the dock's own gap).
pub const GUTTER: i8 = 6;

/// The tool bar, the tool shelf, the rail and side panels are cards: `body` drawn `padding` inside
/// the panel colour, `margin` of the window's frame colour around it. Square like the dock's
/// groups, so the frame reads as one set of tiles with even gutters.
pub fn card<R>(ui: &mut egui::Ui, t: &Tokens, margin: egui::Margin, padding: egui::Margin, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(t.chrome)
        .inner_margin(margin)
        .show(ui, |ui| {
            egui::Frame::NONE
                .fill(t.panel)
                .inner_margin(padding)
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    body(ui)
                })
                .inner
        })
        .inner
}

>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
/// Interface text in the semibold weight: headings and window titles.
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(craft::ui::fonts::SEMIBOLD.into()))
}

/// An axis arrow's shaft as the symmetry manipulator and the projection gizmos draw it: its width, the dark halo under it and the halo's extra width (points at the default size)
pub const SHAFT_WIDTH: f32 = 2.2;
pub const SHAFT_HALO: Color32 = Color32::from_black_alpha(128);
pub const SHAFT_HALO_EXTRA_WIDTH: f32 = 3.0;

/// The axes' letters, as the Axis switches and the 3D fields' tags show them
pub const AXIS_NAMES: [&str; 3] = ["X", "Y", "Z"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_brightness_names_a_built_in_theme() {
        for b in Brightness::ALL {
            let (id, _) = b.theme();
            assert!(["craft.vectorcraft-modern", "craft.vectorcraft-modern-medium"].contains(&id.as_str()), "{b:?}: {id}");
        }
    }

    #[test]
    fn settings_round_trip_and_unknown_values_load_the_defaults() {
        for b in Brightness::ALL {
            let json = serde_json::to_value(b).unwrap();
            assert_eq!(serde_json::from_value::<Brightness>(json).unwrap(), b);
        }
        for a in Accent::ALL {
            let json = serde_json::to_value(a).unwrap();
            assert_eq!(serde_json::from_value::<Accent>(json).unwrap(), a);
        }
        assert_eq!(serde_json::to_value(Brightness::MediumDark).unwrap(), "mediumDark");
        assert_eq!(serde_json::from_value::<Brightness>("sepia".into()).unwrap(), Brightness::MediumDark);
        assert_eq!(serde_json::from_value::<Accent>("teal".into()).unwrap(), Accent::Copper);
    }
}
