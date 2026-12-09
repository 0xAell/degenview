//! The system palette: the accent and status colours, the window and control plates, and the
//! tones a status reads in.

use crate::ui::theme;
use eframe::egui::Color32;

/// `Color.accentColor` with the system default (blue) accent.
pub const ACCENT: Color32 = theme::SYSTEM_ACCENT;
pub const GREEN: Color32 = theme::UP;
pub const ORANGE: Color32 = theme::ORANGE;
pub const RED: Color32 = theme::DOWN;
/// `windowBackgroundColor`, behind cards and around sheets.
pub fn window() -> Color32 {
    theme::chrome()
}
/// `.separator` at the half opacity cards use.
pub fn hairline() -> Color32 {
    theme::ink(20)
}

/// `Color.primary.opacity(x)`.
pub fn primary(opacity: f32) -> Color32 {
    theme::ink((255.0 * opacity.clamp(0.0, 1.0)).round() as u8)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tone {
    Good,
    Warning,
    Bad,
    Neutral,
}

impl Tone {
    pub fn color(self) -> Color32 {
        match self {
            Self::Good => GREEN,
            Self::Warning => ORANGE,
            Self::Bad => RED,
            Self::Neutral => theme::text_secondary(),
        }
    }

    /// The tone as words on its own plate (a pill): a softened, lighter shade on dark windows and
    /// a deep one on light, so the label reads on the tint instead of glowing or washing out. The
    /// bare system colours are for dots and icons; text in them looks cheap.
    pub fn text(self) -> Color32 {
        match self {
            Self::Good => theme::gain_text(),
            Self::Warning => theme::pick(
                Color32::from_rgb(244, 190, 112),
                Color32::from_rgb(140, 84, 0),
            ),
            Self::Bad => theme::loss_text(),
            Self::Neutral => theme::text_secondary(),
        }
    }

    /// The tone as a small mark (a dot): a little calmer than the bare system colour, which is
    /// too hot for something that sits beside text all down a list.
    pub fn dot(self) -> Color32 {
        match self {
            Self::Good => theme::pick(
                Color32::from_rgb(99, 183, 171),
                Color32::from_rgb(27, 130, 118),
            ),
            Self::Warning => theme::pick(
                Color32::from_rgb(222, 176, 111),
                Color32::from_rgb(164, 108, 40),
            ),
            Self::Bad => theme::pick(
                Color32::from_rgb(230, 124, 125),
                Color32::from_rgb(188, 71, 76),
            ),
            Self::Neutral => theme::text_tertiary(),
        }
    }

    /// The plate behind a pill: a faint wash of the tone.
    pub fn fill(self) -> Color32 {
        let wash = theme::pick_value(0.13, 0.11);
        match self {
            Self::Neutral => theme::with_alpha(theme::text_secondary(), wash),
            tone => theme::with_alpha(tone.color(), wash),
        }
    }

    /// The hairline round a pill, so it keeps its shape on any card.
    pub fn edge(self) -> Color32 {
        theme::with_alpha(self.text(), theme::pick_value(0.26, 0.24))
    }
}

pub fn chart_series_palette() -> [Color32; crate::model::overlay::PALETTE.len()] {
    crate::model::overlay::PALETTE.map(|hex| {
        let color = crate::model::editor_theme::Rgba::hex(hex);
        Color32::from_rgb(color.r, color.g, color.b)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::editor_theme::{Rgba, contrast::contrast_ratio};

    #[test]
    fn categorical_colors_read_on_light_and_dark_charts() {
        let _restore = theme::RestoreDefaultTheme;
        let ctx = eframe::egui::Context::default();
        for mode in [theme::AppTheme::Dark, theme::AppTheme::Light] {
            theme::apply(&ctx, mode);
            let surface = theme::chart_surface();
            let bg = Rgba::new(surface.r(), surface.g(), surface.b(), 255);
            for color in chart_series_palette() {
                let ink = Rgba::new(color.r(), color.g(), color.b(), 255);
                assert!(contrast_ratio(ink, bg) >= 3.0, "{mode:?}: {ink:?}");
            }
        }
    }
}
