use std::sync::LazyLock;

use nalgebra_glm::{vec4, Vec4};

use crate::{geometry::rectangle::Rectangle, render::RenderContext};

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

pub(crate) const CLEAR: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Border {
    pub color: Vec4,
    pub width: f32,
}

impl Border {
    pub fn new(color: Vec4, width: f32) -> Self {
        Self { color, width }
    }

    pub(crate) fn draw(self, renderer: &RenderContext, rect: Rectangle) {
        renderer.draw_rect(rect, self.width, self.color);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub fill: Vec4,
    pub text: Vec4,
    pub border: Option<Border>,
}

impl Look {
    pub(crate) fn draw_box(&self, renderer: &RenderContext, rect: Rectangle) {
        renderer.fill_rect(rect, self.fill);
        if let Some(border) = self.border {
            border.draw(renderer, rect);
        }
    }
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

pub fn oklch(l: f32, c: f32, h_deg: f32, alpha: f32) -> Vec4 {
    let h = h_deg.to_radians();
    let (a, b) = (c * h.cos(), c * h.sin());

    // OKLab to LMS
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_18 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (lc, mc, sc) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);

    // LMS to linear sRGB
    let r = 4.076_741_7 * lc - 3.307_711_6 * mc + 0.230_969_94 * sc;
    let g = -1.268_438 * lc + 2.609_757_4 * mc - 0.341_319_38 * sc;
    let bl = -0.004_196_086_3 * lc - 0.703_418_6 * mc + 1.707_614_7 * sc;

    vec4(encode(r), encode(g), encode(bl), alpha)
}

fn encode(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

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

    fn assert_close(a: Vec4, b: Vec4) {
        assert!((a - b).abs().max() < 2e-3, "{a:?} vs {b:?}");
    }

    #[test]
    fn zero_lightness_is_black_and_full_lightness_is_white() {
        assert_close(oklch(0.0, 0.0, 0.0, 1.0), vec4(0.0, 0.0, 0.0, 1.0));
        assert_close(oklch(1.0, 0.0, 123.0, 1.0), vec4(1.0, 1.0, 1.0, 1.0));
    }

    #[test]
    fn no_chroma_is_grey_whatever_the_hue() {
        for h in [0.0, 90.0, 200.0, 359.0] {
            let c = oklch(0.6, 0.0, h, 1.0);
            assert_close(c, vec4(c.x, c.x, c.x, 1.0));
        }
    }

    #[test]
    fn known_srgb_primaries_come_back_out() {
        assert_close(
            oklch(0.627_955, 0.257_683, 29.233_9, 1.0),
            vec4(1.0, 0.0, 0.0, 1.0),
        );
        assert_close(
            oklch(0.866_440, 0.294_827, 142.495_3, 1.0),
            vec4(0.0, 1.0, 0.0, 1.0),
        );
        assert_close(
            oklch(0.452_014, 0.313_214, 264.052, 1.0),
            vec4(0.0, 0.0, 1.0, 1.0),
        );
    }

    #[test]
    fn alpha_passes_straight_through() {
        assert_eq!(oklch(0.5, 0.1, 40.0, 0.25).w, 0.25);
    }

    #[test]
    fn out_of_gamut_colors_are_clamped() {
        let c = oklch(0.9, 0.5, 30.0, 1.0);
        assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn encoding_is_linear_near_black_and_a_power_curve_above() {
        assert_eq!(encode(0.002), 0.002 * 12.92);
        assert!((encode(0.5) - 0.735_357).abs() < 1e-5);
        assert_eq!(encode(-1.0), 0.0);
        assert_eq!(encode(2.0), encode(1.0));
    }
}
