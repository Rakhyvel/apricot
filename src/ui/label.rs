use std::ops::Range;

use nalgebra_glm::{vec2, Vec2, Vec4};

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

    // I don't like this much...
    wrap_width: Option<f32>,
    lines: Vec<Range<usize>>,
    line_skip: f32, // [px]
}

impl Label {
    /// Creates a label
    pub fn new(text: impl Into<BoundText>, font: FontId, renderer: &RenderContext) -> Self {
        Self::measured(text.into(), font, &renderer.get_font_from_id(font))
    }

    fn measured(text: BoundText, font_id: FontId, font: &Font) -> Self {
        let mut label = Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size: font.measure(text.as_str()),
            },
            text,
            color: Bound::Fixed(STYLE.text),
            font_id,
            wrap_width: None,
            lines: Vec::new(),
            line_skip: font.line_skip(),
        };
        label.layout(|s| font.measure(s));
        label
    }

    pub fn color(mut self, color: impl Into<Bound<Vec4>>) -> Self {
        self.color = color.into();
        self
    }

    pub fn wrap(mut self, width: f32, renderer: &RenderContext) -> Self {
        self.wrap_width = Some(width);
        let font = renderer.get_font_from_id(self.font_id);
        self.layout(|s| font.measure(s));
        self
    }

    pub fn layout(&mut self, measure: impl Fn(&str) -> Vec2) {
        let text = self.text.as_str();
        let lines: Vec<&str> = match self.wrap_width {
            Some(width) => wrap(text, width, |s| measure(s).x),
            None => text.split('\n').collect(),
        };
        let width = lines.iter().map(|l| measure(l).x).fold(0.0, f32::max);
        let last_height = measure(lines.last().unwrap_or(&"")).y;
        self.rect.size = vec2(
            width,
            (lines.len().max(1) - 1) as f32 * self.line_skip + last_height,
        );
        self.lines = lines
            .iter()
            .map(|l| offset_in(text, l)..offset_in(text, l) + l.len())
            .collect()
    }
}

pub fn wrap<'a>(text: &'a str, max_w: f32, measure: impl Fn(&str) -> f32) -> Vec<&'a str> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line: Option<Range<usize>> = None;
        for word in paragraph.split_whitespace() {
            let start = offset_in(paragraph, word);
            let end = start + word.len();
            line = Some(match line {
                Some(line) if measure(&paragraph[line.start..end]) > max_w => {
                    lines.push(&paragraph[line]);
                    start..end
                }
                Some(line) => line.start..end,
                None => start..end,
            });
        }
        lines.push(line.map_or(&paragraph[..0], |line| &paragraph[line])); // keeps blank lines
    }
    lines
}

fn offset_in(outer: &str, inner: &str) -> usize {
    inner.as_ptr() as usize - outer.as_ptr() as usize
}

impl<Msg: Clone + 'static> Widget<Msg> for Label {
    fn overlay_update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn update(&mut self, cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {
        if self.text.refresh() {
            let font = self.font_id;
            self.layout(|s| cx.measure_text(font, s));
        }
    }

    fn render(&self, app: &App) {
        let text = self.text.as_str();
        for (i, line) in self.lines.iter().enumerate() {
            let pos = self.rect.pos + vec2(0.0, i as f32 * self.line_skip);
            app.renderer
                .draw_text_in(self.font_id, pos, &text[line.clone()], self.color.get());
        }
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

    #[test]
    fn wrapping_breaks_between_words_and_at_newlines() {
        let chars = |s: &str| s.len() as f32;
        assert_eq!(
            wrap("the quick brown fox", 10.0, chars),
            ["the quick", "brown fox"]
        );
        assert_eq!(wrap("a\n\nb c", 1.0, chars), ["a", "", "b", "c"]);
        assert_eq!(wrap("enormousword x", 4.0, chars), ["enormousword", "x"]);
    }

    #[test]
    fn a_wrapped_label_is_as_tall_as_its_lines_and_rewraps_when_its_text_changes() {
        let src = Rc::new(RefCell::new("ab cd ef".to_string()));
        let mut l = label(src.clone());
        l.wrap_width = Some(50.0);
        l.layout(|s| font().measure(s));
        assert_eq!(Widget::<u32>::measure(&l), vec2(50.0, 36.0));
        *src.borrow_mut() = "ab cd ef gh ij".into();
        update(&mut l);
        assert_eq!(Widget::<u32>::measure(&l), vec2(50.0, 56.0));
    }
}
