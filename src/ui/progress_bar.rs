use std::{cell::Cell, rc::Rc};

use nalgebra_glm::{vec4, Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::{msg::MsgQueue, style::Style, widget::Widget},
};

pub struct ProgressBar {
    rect: Rectangle,
    /// How filled the progress bar is, [0, 1]
    progress: Rc<Cell<f32>>,
    background_color: Vec4,
    fill_color: Vec4,
    border: Option<(Vec4, f32)>, // color, width TODO: border struct
    filled_border: Option<(Vec4, f32)>, // color, width TODO: border struct
}

impl ProgressBar {
    pub fn new(size: Vec2) -> Self {
        Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size,
            },
            progress: Rc::new(Cell::new(0.0)),
            background_color: vec4(1.0, 0.0, 1.0, 1.0),
            fill_color: vec4(1.0, 0.0, 1.0, 1.0),
            border: None,
            filled_border: None,
        }
    }

    pub fn use_style(mut self, style: &Style) -> Self {
        self.background_color = style.surface;
        self.fill_color = style.accent_surface;
        self.border = Some((style.border, 1.0));
        self.filled_border = Some((style.accent, 1.0));
        self
    }

    pub fn background_color(mut self, background_color: Vec4) -> Self {
        self.background_color = background_color;
        self
    }

    pub fn fill_color(mut self, fill_color: Vec4) -> Self {
        self.fill_color = fill_color;
        self
    }

    pub fn border(mut self, color: Vec4, width: f32) -> Self {
        self.border = Some((color, width));
        self
    }

    pub fn filled_border(mut self, color: Vec4, width: f32) -> Self {
        self.filled_border = Some((color, width));
        self
    }

    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Rc::new(Cell::new(progress));
        self
    }

    pub fn bind(mut self, progress: Rc<Cell<f32>>) -> Self {
        self.progress = progress;
        self
    }

    fn filled_rect(&self) -> Rectangle {
        let mut filled = self.rect;
        filled.size.x *= self.progress.get().clamp(0.0, 1.0);
        filled
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for ProgressBar {
    fn update(&mut self, _app: &App, _msgq: &mut MsgQueue<Msg>) {}

    fn render(&self, app: &App) {
        let r = &app.renderer;
        r.fill_rect(self.rect, self.background_color);
        if let Some((color, width)) = self.border {
            r.draw_rect(self.rect, width, color);
        }

        let filled = self.filled_rect();
        if filled.size.x <= 0.0 {
            return;
        }
        r.fill_rect(filled, self.fill_color);
        if let Some((color, width)) = self.filled_border {
            r.draw_rect(filled, width, color);
        }
    }

    fn size(&self) -> Vec2 {
        self.rect.size
    }

    fn layout(&mut self, pos: Vec2) {
        self.rect.pos = pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nalgebra_glm::vec2;

    fn bar(progress: f32) -> ProgressBar {
        let mut b = ProgressBar::new(vec2(200.0, 10.0)).progress(progress);
        Widget::<u32>::layout(&mut b, vec2(5.0, 6.0));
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
        let b = ProgressBar::new(vec2(100.0, 10.0)).bind(src.clone());
        assert_eq!(b.filled_rect().size.x, 50.0);
        src.set(0.1);
        assert!((b.filled_rect().size.x - 10.0).abs() < 1e-4);
    }

    #[test]
    fn setting_a_progress_after_binding_leaves_the_shared_cell_alone() {
        let src = Rc::new(Cell::new(0.5));
        let b = ProgressBar::new(vec2(100.0, 10.0))
            .bind(src.clone())
            .progress(0.3);
        assert_eq!(src.get(), 0.5);
        assert!((b.filled_rect().size.x - 30.0).abs() < 1e-4);
    }

    #[test]
    fn binding_after_setting_a_progress_follows_the_shared_cell() {
        let src = Rc::new(Cell::new(0.5));
        let b = ProgressBar::new(vec2(100.0, 10.0))
            .progress(0.3)
            .bind(src.clone());
        assert_eq!(src.get(), 0.5);
        assert_eq!(b.filled_rect().size.x, 50.0);
    }

    #[test]
    fn it_is_the_size_it_was_made() {
        assert_eq!(Widget::<u32>::size(&bar(0.5)), vec2(200.0, 10.0));
    }
}
