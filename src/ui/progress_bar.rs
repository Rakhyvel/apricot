use nalgebra_glm::{Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::{
        bind::Bound,
        style::{Border, Look, Style, STYLE},
        widget::{MsgQueue, UpdateCx, Widget},
    },
};

pub struct ProgressBar {
    rect: Rectangle,
    /// How filled the progress bar is, [0, 1]
    progress: Bound<f32>,
    empty: Look,
    filled: Look,
}

impl ProgressBar {
    pub fn new(size: Vec2) -> Self {
        let (empty, filled) = looks(&STYLE);
        Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size,
            },
            progress: Bound::Fixed(0.0),
            empty,
            filled,
        }
    }

    pub fn use_style(mut self, style: &Style) -> Self {
        (self.empty, self.filled) = looks(style);
        self
    }

    pub fn background_color(mut self, background_color: Vec4) -> Self {
        self.empty.fill = background_color;
        self
    }

    pub fn border(mut self, color: Vec4, width: f32) -> Self {
        self.empty.border = Some(Border::new(color, width));
        self
    }

    pub fn progress(mut self, progress: impl Into<Bound<f32>>) -> Self {
        self.progress = progress.into();
        self
    }

    fn filled_rect(&self) -> Rectangle {
        let mut filled = self.rect;
        filled.size.x *= self.progress.unit();
        filled
    }
}

fn looks(style: &Style) -> (Look, Look) {
    let empty = Look {
        fill: style.surface,
        text: style.text,
        border: Some(Border::new(style.border, 1.0)),
    };
    let filled = Look {
        fill: style.accent_surface,
        text: style.text,
        border: Some(Border::new(style.accent, 1.0)),
    };
    (empty, filled)
}

impl<Msg: Clone + 'static> Widget<Msg> for ProgressBar {
    fn overlay_update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn render(&self, app: &App) {
        let r = &app.renderer;
        self.empty.draw_box(r, self.rect);

        let filled = self.filled_rect();
        if filled.size.x <= 0.0 {
            return;
        }
        self.filled.draw_box(r, filled);
    }

    fn measure(&self) -> Vec2 {
        self.rect.size
    }

    fn place(&mut self, area: Rectangle) {
        self.rect.pos = area.pos;
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use super::*;
    use crate::ui::test_util::place_at;
    use nalgebra_glm::{vec2, vec4};

    fn bar(progress: f32) -> ProgressBar {
        let mut b = ProgressBar::new(vec2(200.0, 10.0)).progress(progress);
        place_at(&mut b, vec2(5.0, 6.0));
        b
    }

    #[test]
    fn the_fill_grows_from_the_left_with_progress() {
        assert_eq!(bar(0.0).filled_rect(), Rectangle::new(5.0, 6.0, 0.0, 10.0));
        assert_eq!(
            bar(0.25).filled_rect(),
            Rectangle::new(5.0, 6.0, 50.0, 10.0)
        );
        assert_eq!(
            bar(1.0).filled_rect(),
            Rectangle::new(5.0, 6.0, 200.0, 10.0)
        );
    }

    #[test]
    fn progress_outside_zero_to_one_is_clamped() {
        assert_eq!(bar(-1.0).filled_rect().size.x, 0.0);
        assert_eq!(bar(3.0).filled_rect().size.x, 200.0);
    }

    #[test]
    fn a_bound_bar_follows_its_source() {
        let src = Rc::new(Cell::new(0.5));
        let b = ProgressBar::new(vec2(100.0, 10.0)).progress(src.clone());
        assert_eq!(b.filled_rect().size.x, 50.0);
        src.set(0.1);
        assert!((b.filled_rect().size.x - 10.0).abs() < 1e-4);
    }

    #[test]
    fn a_fixed_progress_after_binding_leaves_the_shared_cell_alone() {
        let src = Rc::new(Cell::new(0.5));
        let b = ProgressBar::new(vec2(100.0, 10.0))
            .progress(src.clone())
            .progress(0.3);
        assert_eq!(src.get(), 0.5);
        assert!((b.filled_rect().size.x - 30.0).abs() < 1e-4);
    }

    #[test]
    fn binding_after_a_fixed_progress_follows_the_shared_cell() {
        let src = Rc::new(Cell::new(0.5));
        let b = ProgressBar::new(vec2(100.0, 10.0))
            .progress(0.3)
            .progress(src.clone());
        assert_eq!(src.get(), 0.5);
        assert_eq!(b.filled_rect().size.x, 50.0);
    }

    #[test]
    fn it_is_the_size_it_was_made() {
        assert_eq!(Widget::<u32>::measure(&bar(0.5)), vec2(200.0, 10.0));
    }

    #[test]
    fn it_starts_from_the_default_style_and_can_be_recolored() {
        let b = bar(0.5);
        assert_eq!(b.empty.fill, STYLE.surface);
        assert_eq!(b.filled.fill, STYLE.accent_surface);
        assert_eq!(b.filled.border, Some(Border::new(STYLE.accent, 1.0)));

        let red = vec4(1.0, 0.0, 0.0, 1.0);
        let b = bar(0.5).background_color(red).border(red, 2.0);
        assert_eq!(
            b.empty,
            Look {
                fill: red,
                text: STYLE.text,
                border: Some(Border::new(red, 2.0)),
            }
        );
    }
}
