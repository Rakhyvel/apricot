use nalgebra_glm::{vec4, Vec4};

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
