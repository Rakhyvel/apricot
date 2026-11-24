use std::{cell::RefCell, rc::Rc};

use nalgebra_glm::{vec4, Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    render::assets::FontId,
    ui::{
        msg::MsgQueue,
        widget::{measure_text, with_font, Widget},
    },
};

/// A bit of text
pub struct Label {
    rect: Rectangle,
    source: Option<Rc<RefCell<String>>>,
    label: String,
    color: Vec4,
    color_source: Option<Rc<RefCell<Vec4>>>,
    font_id: Option<FontId>,
}

impl Label {
    /// Creates a label
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            rect: Rectangle::default(),
            source: None,
            label: label.into(),
            color: vec4(1.0, 1.0, 1.0, 1.0),
            color_source: None,
            font_id: None,
        }
    }

    pub fn bound(source: Rc<RefCell<String>>) -> Self {
        // ...to fall in love...
        let mut label = Self::new(source.borrow().clone());
        label.source = Some(source);
        label
    }

    // TODO: if you have to give a font after calling new(), should this just be passed to new()?
    pub fn font(mut self, font_id: FontId, app: &App) -> Self {
        self.font_id = Some(font_id);
        self.rect.size = measure_text(&app.renderer, self.font_id, &self.label);
        self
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
}

impl<Msg: Clone + 'static> Widget<Msg> for Label {
    fn update(&mut self, app: &App, _msgq: &mut MsgQueue<Msg>) {
        if self.sync() {
            self.rect.size = measure_text(&app.renderer, self.font_id, &self.label);
        }
    }

    fn render(&self, app: &App) {
        with_font(&app.renderer, self.font_id, || {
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
    use nalgebra_glm::vec2;

    #[test]
    fn a_plain_label_never_changes() {
        let mut l = Label::new("hi").color(vec4(1.0, 0.0, 0.0, 1.0));
        assert!(!l.sync());
        assert_eq!(l.text(), "hi");
        assert_eq!(l.color, vec4(1.0, 0.0, 0.0, 1.0));
    }

    #[test]
    fn a_bound_label_picks_up_new_text() {
        let src = Rc::new(RefCell::new("one".to_string()));
        let mut l = Label::bound(src.clone());
        assert_eq!(l.text(), "one");
        assert!(!l.sync());
        *src.borrow_mut() = "two".into();
        assert!(l.sync());
        assert_eq!(l.text(), "two");
        assert!(!l.sync());
    }

    #[test]
    fn a_bound_color_is_picked_up_every_time() {
        let src = Rc::new(RefCell::new(vec4(0.0, 1.0, 0.0, 1.0)));
        let mut l = Label::new("x").bind_color(src.clone());
        l.sync();
        assert_eq!(l.color, vec4(0.0, 1.0, 0.0, 1.0));
        *src.borrow_mut() = vec4(0.0, 0.0, 1.0, 0.5);
        assert!(!l.sync());
        assert_eq!(l.color, vec4(0.0, 0.0, 1.0, 0.5));
    }

    #[test]
    fn layout_moves_it() {
        let mut l = Label::new("x");
        Widget::<u32>::layout(&mut l, vec2(3.0, 4.0));
        assert_eq!(l.rect.pos, vec2(3.0, 4.0));
    }
}
