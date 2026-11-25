use nalgebra_glm::{Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    render::{assets::FontId, text::Font, RenderContext},
    ui::{
        bind::{Bound, BoundText},
        style::STYLE,
        widget::{MsgQueue, UpdateCx, Widget},
    },
};

/// A bit of text
pub struct Label {
    rect: Rectangle,
    text: BoundText,
    color: Bound<Vec4>,
    font_id: FontId,
}

impl Label {
    /// Creates a label
    pub fn new(text: impl Into<BoundText>, font: FontId, renderer: &RenderContext) -> Self {
        Self::measured(text.into(), font, &renderer.get_font_from_id(font))
    }

    fn measured(text: BoundText, font_id: FontId, font: &Font) -> Self {
        Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size: font.measure(text.as_str()),
            },
            text,
            color: Bound::Fixed(STYLE.text),
            font_id,
        }
    }

    pub fn color(mut self, color: impl Into<Bound<Vec4>>) -> Self {
        self.color = color.into();
        self
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Label {
    fn overlay_update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn update(&mut self, cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {
        if self.text.refresh() {
            self.rect.size = cx.measure_text(self.font_id, self.text.as_str());
        }
    }

    fn render(&self, app: &App) {
        app.renderer.draw_text_in(
            self.font_id,
            self.rect.pos,
            self.text.as_str(),
            self.color.get(),
        );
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
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use super::*;
    use crate::{
        registry::Handle,
        render::text::test_font,
        ui::{
            test_util::{click_at, cx, hover_at, place_at, Stub},
            widget::{dispatch, handle},
            Container,
        },
    };
    use nalgebra_glm::{vec2, vec4};

    fn update(l: &mut Label) {
        let input = hover_at(0.0, 0.0);
        handle::<u32>(&cx(&input), l, &mut MsgQueue::new());
    }

    fn font() -> Font {
        test_font(Handle::for_tests(0))
    }

    fn label(text: impl Into<BoundText>) -> Label {
        Label::measured(text.into(), Handle::for_tests(1), &font())
    }

    #[test]
    fn a_new_label_starts_in_the_default_text_color() {
        assert_eq!(label("hi").color.get(), STYLE.text);
        let l = label("hi").color(vec4(1.0, 0.0, 0.0, 1.0));
        assert_eq!(l.color.get(), vec4(1.0, 0.0, 0.0, 1.0));
    }

    #[test]
    fn a_new_label_takes_up_room_for_its_text() {
        assert_eq!(Widget::<u32>::measure(&label("abc")), vec2(30.0, 16.0));
        assert_eq!(Widget::<u32>::measure(&label("a\nbc")), vec2(20.0, 36.0));
    }

    #[test]
    fn a_label_keeps_the_font_it_was_made_with() {
        assert_eq!(label("x").font_id, Handle::for_tests(1));
    }

    #[test]
    fn a_bound_label_is_sized_to_its_text_and_resized_when_it_changes() {
        let src = Rc::new(RefCell::new("ab".to_string()));
        let mut l = label(src.clone());
        assert_eq!(l.text.as_str(), "ab");
        assert_eq!(Widget::<u32>::measure(&l), vec2(20.0, 16.0));
        *src.borrow_mut() = "abcd".into();
        assert_eq!(Widget::<u32>::measure(&l), vec2(20.0, 16.0));
        update(&mut l);
        assert_eq!(l.text.as_str(), "abcd");
        assert_eq!(Widget::<u32>::measure(&l), vec2(40.0, 16.0));
        *src.borrow_mut() = "a\nbc".into();
        update(&mut l);
        assert_eq!(Widget::<u32>::measure(&l), vec2(20.0, 36.0));
    }

    #[test]
    fn a_root_container_moves_a_bound_labels_siblings_when_its_text_grows() {
        let src = Rc::new(RefCell::new("ab".to_string()));
        let (stub, pos) = Stub::new(10.0, 10.0);
        let mut c: Container<u32> = crate::container![label(src.clone()), stub];
        let input = click_at(500.0, 500.0);
        dispatch(&cx(&input), &mut c);
        assert_eq!(pos.get(), vec2(8.0, 32.0));
        *src.borrow_mut() = "a\nbc".into();
        dispatch(&cx(&input), &mut c);
        assert_eq!(pos.get(), vec2(8.0, 52.0));
    }

    #[test]
    fn a_fixed_label_keeps_its_size_through_updates() {
        let mut l = label("abc");
        update(&mut l);
        assert_eq!(Widget::<u32>::measure(&l), vec2(30.0, 16.0));
    }

    #[test]
    fn a_bound_color_is_read_straight_from_its_source() {
        let src = Rc::new(Cell::new(vec4(0.0, 1.0, 0.0, 1.0)));
        let l = label("x").color(src.clone());
        assert_eq!(l.color.get(), vec4(0.0, 1.0, 0.0, 1.0));
        src.set(vec4(0.0, 0.0, 1.0, 0.5));
        assert_eq!(l.color.get(), vec4(0.0, 0.0, 1.0, 0.5));
    }

    #[test]
    fn placing_moves_it() {
        let mut l = label("x");
        place_at(&mut l, vec2(3.0, 4.0));
        assert_eq!(l.rect.pos, vec2(3.0, 4.0));
        assert_eq!(l.rect.size, vec2(10.0, 16.0));
    }
}
