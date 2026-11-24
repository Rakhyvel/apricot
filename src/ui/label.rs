use std::{cell::RefCell, rc::Rc};

use nalgebra_glm::{vec4, Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    render::{assets::FontId, text::Font, RenderContext},
    ui::{
        msg::MsgQueue,
        widget::{with_font, Widget},
    },
};

/// A bit of text
pub struct Label {
    rect: Rectangle,
    source: Option<Rc<RefCell<String>>>,
    label: String,
    color: Vec4,
    color_source: Option<Rc<RefCell<Vec4>>>,
    font_id: FontId,
}

impl Label {
    /// Creates a label
    pub fn new(label: impl Into<String>, font: FontId, renderer: &RenderContext) -> Self {
        Self::measured(label.into(), font, &renderer.get_font_from_id(font))
    }

    pub fn bound(source: Rc<RefCell<String>>, font: FontId, renderer: &RenderContext) -> Self {
        // ...to fall in love...
        Self::measured_bound(source, font, &renderer.get_font_from_id(font))
    }

    fn measured(label: String, font_id: FontId, font: &Font) -> Self {
        Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size: font.measure(&label),
            },
            source: None,
            label,
            color: vec4(1.0, 1.0, 1.0, 1.0),
            color_source: None,
            font_id,
        }
    }

    fn measured_bound(source: Rc<RefCell<String>>, font_id: FontId, font: &Font) -> Self {
        let mut label = Self::measured(source.borrow().clone(), font_id, font);
        label.source = Some(source);
        label
    }

    pub fn color(mut self, color: Vec4) -> Self {
        self.color = color;
        self
    }

    pub fn bind_color(mut self, color_source: Rc<RefCell<Vec4>>) -> Self {
        self.color_source = Some(color_source);
        self
    }

    pub fn text(&self) -> &str {
        &self.label
    }

    fn sync(&mut self) -> bool {
        if let Some(color_source) = &self.color_source {
            self.color = *color_source.borrow();
        }
        let Some(src) = &self.source else {
            return false;
        };
        let s = src.borrow();
        if *s == self.label {
            return false;
        }
        self.label.clone_from(&s);
        true
    }

    fn sync_and_refit(&mut self, font: &Font) {
        if self.sync() {
            self.rect.size = font.measure(&self.label);
        }
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Label {
    fn update(&mut self, app: &App, _msgq: &mut MsgQueue<Msg>) {
        self.sync_and_refit(&app.renderer.get_font_from_id(self.font_id));
    }

    fn render(&self, app: &App) {
        with_font(&app.renderer, Some(self.font_id), || {
            app.renderer
                .draw_text(self.rect.pos, &self.label, self.color)
        });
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
    use crate::{registry::Handle, render::text::test_font};
    use nalgebra_glm::vec2;

    fn font() -> Font {
        test_font(Handle::for_tests(0))
    }

    fn label(text: &str) -> Label {
        Label::measured(text.to_string(), Handle::for_tests(1), &font())
    }

    fn bound(src: &Rc<RefCell<String>>) -> Label {
        Label::measured_bound(src.clone(), Handle::for_tests(1), &font())
    }

    #[test]
    fn a_plain_label_never_changes() {
        let mut l = label("hi").color(vec4(1.0, 0.0, 0.0, 1.0));
        assert!(!l.sync());
        assert_eq!(l.text(), "hi");
        assert_eq!(l.color, vec4(1.0, 0.0, 0.0, 1.0));
    }

    #[test]
    fn a_new_label_takes_up_room_for_its_text() {
        assert_eq!(Widget::<u32>::size(&label("abc")), vec2(30.0, 16.0));
        assert_eq!(Widget::<u32>::size(&label("a\nbc")), vec2(20.0, 36.0));
    }

    #[test]
    fn a_label_keeps_the_font_it_was_made_with() {
        assert_eq!(label("x").font_id, Handle::for_tests(1));
    }

    #[test]
    fn a_bound_label_picks_up_new_text() {
        let src = Rc::new(RefCell::new("one".to_string()));
        let mut l = bound(&src);
        assert_eq!(l.text(), "one");
        assert!(!l.sync());
        *src.borrow_mut() = "two".into();
        assert!(l.sync());
        assert_eq!(l.text(), "two");
        assert!(!l.sync());
    }

    #[test]
    fn a_bound_label_is_sized_to_its_text_and_resized_when_it_changes() {
        let src = Rc::new(RefCell::new("ab".to_string()));
        let mut l = bound(&src);
        assert_eq!(Widget::<u32>::size(&l), vec2(20.0, 16.0));
        *src.borrow_mut() = "abcd".into();
        l.sync_and_refit(&font());
        assert_eq!(Widget::<u32>::size(&l), vec2(40.0, 16.0));
        l.sync_and_refit(&font());
        assert_eq!(Widget::<u32>::size(&l), vec2(40.0, 16.0));
    }

    #[test]
    fn a_bound_color_is_picked_up_every_time() {
        let src = Rc::new(RefCell::new(vec4(0.0, 1.0, 0.0, 1.0)));
        let mut l = label("x").bind_color(src.clone());
        l.sync();
        assert_eq!(l.color, vec4(0.0, 1.0, 0.0, 1.0));
        *src.borrow_mut() = vec4(0.0, 0.0, 1.0, 0.5);
        assert!(!l.sync());
        assert_eq!(l.color, vec4(0.0, 0.0, 1.0, 0.5));
    }

    #[test]
    fn layout_moves_it() {
        let mut l = label("x");
        Widget::<u32>::layout(&mut l, vec2(3.0, 4.0));
        assert_eq!(l.rect.pos, vec2(3.0, 4.0));
        assert_eq!(l.rect.size, vec2(10.0, 16.0));
    }
}
