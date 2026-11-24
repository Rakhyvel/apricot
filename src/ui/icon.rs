use std::f32::consts::{FRAC_PI_2, PI};

use nalgebra_glm::{vec2, Vec2, Vec4};

use crate::{geometry::rectangle::Rectangle, render::RenderContext};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    FastForward,
    SlowForward,
    ChevronDown,
    ChevronUp,
}

pub(crate) fn draw_icon(renderer: &RenderContext, icon: Icon, rect: &Rectangle, color: Vec4) {
    for part in icon.parts(rect) {
        part.draw(renderer, color);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum IconPart {
    Triangle {
        center: Vec2,
        radius: f32,
        rotation: f32,
    },
    Bar(Rectangle),
}

impl IconPart {
    fn draw(self, renderer: &RenderContext, color: Vec4) {
        match self {
            IconPart::Triangle {
                center,
                radius,
                rotation,
            } => renderer.fill_poly(center, 3, radius, rotation, color),
            IconPart::Bar(rect) => renderer.fill_rect(rect, color),
        }
    }
}

impl Icon {
    fn parts(self, rect: &Rectangle) -> impl Iterator<Item = IconPart> {
        let center = rect.pos + rect.size * 0.5;
        let s = rect.size.min();
        let parts = match self {
            Icon::Play => [Some(triangle(center, s * 0.35, 0.0)), None],
            Icon::Pause => {
                let (w, h) = (s * 0.21, s * 0.32);
                [-1.2, 0.2].map(|x| {
                    Some(IconPart::Bar(Rectangle::new(
                        center.x + w * x,
                        center.y - h,
                        w,
                        2.0 * h,
                    )))
                })
            }
            Icon::FastForward => double_triangle(center, s * 0.25, 0.0),
            Icon::SlowForward => double_triangle(center, s * 0.25, PI),
            Icon::ChevronDown => [Some(chevron(center, s, FRAC_PI_2)), None],
            Icon::ChevronUp => [Some(chevron(center, s, -FRAC_PI_2)), None],
        };
        parts.into_iter().flatten()
    }
}

fn triangle(center: Vec2, radius: f32, rotation: f32) -> IconPart {
    let dir = vec2(rotation.cos(), rotation.sin());
    IconPart::Triangle {
        center: center - dir * (radius * 0.25),
        radius,
        rotation,
    }
}

fn double_triangle(center: Vec2, radius: f32, rotation: f32) -> [Option<IconPart>; 2] {
    let dir = vec2(rotation.cos(), rotation.sin());
    [-0.6, 0.6].map(|side| Some(triangle(center + dir * (radius * side), radius, rotation)))
}

fn chevron(center: Vec2, s: f32, rotation: f32) -> IconPart {
    IconPart::Triangle {
        center,
        radius: s * 0.18,
        rotation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICONS: [Icon; 6] = [
        Icon::Play,
        Icon::Pause,
        Icon::FastForward,
        Icon::SlowForward,
        Icon::ChevronDown,
        Icon::ChevronUp,
    ];

    fn bounds(part: IconPart) -> Rectangle {
        match part {
            IconPart::Bar(rect) => rect,
            IconPart::Triangle {
                center,
                radius,
                rotation,
            } => {
                let corners = (0..3).map(|k| {
                    let a = rotation + k as f32 * std::f32::consts::TAU / 3.0;
                    center + vec2(a.cos(), a.sin()) * radius
                });
                let (lo, hi) = corners.fold(
                    (vec2(f32::MAX, f32::MAX), vec2(f32::MIN, f32::MIN)),
                    |(lo, hi), c| (nalgebra_glm::min2(&lo, &c), nalgebra_glm::max2(&hi, &c)),
                );
                Rectangle {
                    pos: lo,
                    size: hi - lo,
                }
            }
        }
    }

    fn icon_bounds(icon: Icon, rect: &Rectangle) -> Rectangle {
        let (lo, hi) = icon.parts(rect).map(bounds).fold(
            (vec2(f32::MAX, f32::MAX), vec2(f32::MIN, f32::MIN)),
            |(lo, hi), b| {
                (
                    nalgebra_glm::min2(&lo, &b.pos),
                    nalgebra_glm::max2(&hi, &(b.pos + b.size)),
                )
            },
        );
        Rectangle {
            pos: lo,
            size: hi - lo,
        }
    }

    #[test]
    fn every_icon_fits_inside_its_box_whatever_its_shape() {
        for size in [
            vec2(16.0, 16.0),
            vec2(36.0, 28.0),
            vec2(100.0, 20.0),
            vec2(20.0, 60.0),
        ] {
            let rect = Rectangle {
                pos: vec2(5.0, 7.0),
                size,
            };
            for icon in ICONS {
                let b = icon_bounds(icon, &rect);
                let inside = b.pos.x >= rect.pos.x - 1e-3
                    && b.pos.y >= rect.pos.y - 1e-3
                    && b.pos.x + b.size.x <= rect.pos.x + rect.size.x + 1e-3
                    && b.pos.y + b.size.y <= rect.pos.y + rect.size.y + 1e-3;
                assert!(inside, "{icon:?} spills out of a {size:?} box: {b:?}");
            }
        }
    }

    #[test]
    fn icons_grow_with_their_box() {
        for icon in ICONS {
            let small = icon_bounds(icon, &Rectangle::new(0.0, 0.0, 20.0, 20.0));
            let big = icon_bounds(icon, &Rectangle::new(0.0, 0.0, 40.0, 40.0));
            assert!((big.size - small.size * 2.0).abs().max() < 1e-3, "{icon:?}");
        }
    }

    #[test]
    fn button_icons_sit_in_the_middle_of_their_box() {
        let rect = Rectangle::new(10.0, 20.0, 36.0, 28.0);
        for icon in &ICONS[..4] {
            let b = icon_bounds(*icon, &rect);
            let middle = b.pos + b.size * 0.5;
            assert!(
                (middle - vec2(28.0, 34.0)).abs().max() < 1e-3,
                "{icon:?}: {middle:?}"
            );
        }
    }

    #[test]
    fn chevrons_are_one_triangle_on_the_middle_of_their_box() {
        let rect = Rectangle::new(10.0, 20.0, 36.0, 28.0);
        for icon in [Icon::ChevronDown, Icon::ChevronUp] {
            let parts: Vec<_> = icon.parts(&rect).collect();
            let [IconPart::Triangle { center, radius, .. }] = parts[..] else {
                panic!("{icon:?}: {parts:?}");
            };
            assert_eq!(center, vec2(28.0, 34.0));
            assert!((radius - 28.0 * 0.18).abs() < 1e-4);
        }
    }

    #[test]
    fn play_is_one_triangle_and_the_others_are_two_parts() {
        let rect = Rectangle::new(0.0, 0.0, 30.0, 30.0);
        let counts = ICONS.map(|icon| icon.parts(&rect).count());
        assert_eq!(counts, [1, 2, 2, 2, 1, 1]);
        assert!(Icon::Pause
            .parts(&rect)
            .all(|p| matches!(p, IconPart::Bar(_))));
    }

    #[test]
    fn every_triangle_points_the_way_its_icon_says() {
        let rect = Rectangle::new(0.0, 0.0, 30.0, 30.0);
        let rotations = |icon: Icon| {
            icon.parts(&rect)
                .map(|p| match p {
                    IconPart::Triangle { rotation, .. } => rotation,
                    IconPart::Bar(_) => f32::NAN,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(rotations(Icon::Play), [0.0]);
        assert_eq!(rotations(Icon::FastForward), [0.0, 0.0]);
        assert_eq!(rotations(Icon::SlowForward), [PI, PI]);
        assert_eq!(rotations(Icon::ChevronDown), [FRAC_PI_2]);
        assert_eq!(rotations(Icon::ChevronUp), [-FRAC_PI_2]);
    }
}
