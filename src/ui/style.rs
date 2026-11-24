use std::sync::LazyLock;

use nalgebra_glm::Vec4;

use crate::ui::oklch::oklch;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    // Backgrounds
    pub surface_deep: Vec4,
    pub surface: Vec4,
    pub surface_hover: Vec4,

    // Borders
    pub border_subtle: Vec4,
    pub border: Vec4,

    // Text
    pub text: Vec4,
    pub text_secondary: Vec4,
    pub text_disabled: Vec4,

    // Accents
    pub accent_surface: Vec4,
    pub accent_surface_hover: Vec4,
    pub accent: Vec4,
    pub accent_bright: Vec4,

    // Status colors
    pub positive: Vec4,
    pub warning: Vec4,
    pub negative: Vec4,
}

const C: f32 = 1.0;
const A_C: f32 = 0.8;
const H: f32 = 250.0;

#[rustfmt::skip]
pub static STYLE: LazyLock<Style> = LazyLock::new(|| Style {
    surface_deep:   oklch(0.16, 0.0020 * C, H, 0.96),
    surface:        oklch(0.18, 0.0075 * C, H, 0.96),
    surface_hover:  oklch(0.24, 0.0095 * C, H, 0.97),

    border_subtle:  oklch(0.33, 0.0070 * C, H, 1.0),
    border:         oklch(0.38, 0.0100 * C, H, 1.0),

    text:           oklch(0.95, 0.004 * C, H, 1.0),
    text_secondary: oklch(0.72, 0.008 * C, H, 1.0),
    text_disabled:  oklch(0.50, 0.006 * C, H, 1.0),

    accent_surface:       oklch(0.40, 0.110 * A_C, H, 0.97),
    accent_surface_hover: oklch(0.36, 0.130 * A_C, H, 0.98),
    accent:               oklch(0.62, 0.150 * A_C, H, 1.0),
    accent_bright:        oklch(0.80, 0.110 * A_C, H, 1.0),

    negative:       oklch(0.62, 0.170,  25.0, 1.0),
    warning:        oklch(0.70, 0.150,  85.0, 1.0),
    positive:       oklch(0.76, 0.130, 145.0, 1.0),
});

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Vec4) -> f32 {
        0.2126 * c.x + 0.7152 * c.y + 0.0722 * c.z
    }

    fn all(style: &Style) -> [Vec4; 15] {
        [
            style.surface_deep,
            style.surface,
            style.surface_hover,
            style.border_subtle,
            style.border,
            style.text,
            style.text_secondary,
            style.text_disabled,
            style.accent_surface,
            style.accent_surface_hover,
            style.accent,
            style.accent_bright,
            style.positive,
            style.warning,
            style.negative,
        ]
    }

    #[test]
    fn every_color_is_a_valid_rgba() {
        for c in all(&STYLE) {
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{c:?}");
        }
    }

    #[test]
    fn text_gets_dimmer_from_primary_to_disabled() {
        let s = &*STYLE;
        assert!(luminance(s.text) > luminance(s.text_secondary));
        assert!(luminance(s.text_secondary) > luminance(s.text_disabled));
    }

    #[test]
    fn surfaces_get_lighter_from_deep_to_hover() {
        let s = &*STYLE;
        assert!(luminance(s.surface_deep) < luminance(s.surface));
        assert!(luminance(s.surface) < luminance(s.surface_hover));
        assert!(luminance(s.text_disabled) > luminance(s.surface_hover));
    }

    #[test]
    fn status_colors_lean_toward_their_hue() {
        let s = &*STYLE;
        assert!(s.negative.x > s.negative.y && s.negative.x > s.negative.z);
        assert!(s.positive.y > s.positive.x && s.positive.y > s.positive.z);
        assert!(s.warning.x > s.warning.z && s.warning.y > s.warning.z);
    }
}
