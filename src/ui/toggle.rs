use std::{cell::Cell, rc::Rc};

use nalgebra_glm::{vec2, Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::Input,
    render::{assets::FontId, text::Font, RenderContext},
    ui::{
        bind::Bound,
        style::{Border, Look, Style, STYLE},
        widget::{with_font, MsgQueue, Widget},
    },
};

const TRACK_W: f32 = 40.0;
const TRACK_H: f32 = 18.0;
const LABEL_GAP: f32 = 8.0;

pub struct Toggle<Msg> {
    rect: Rectangle,
    text_size: Vec2,
    label: String,
    state: Rc<Cell<bool>>, // what the switch shows
    active: Bound<bool>,   // whether it accepts clicks
    on_toggle: Option<Msg>,
    font_id: FontId,
    on: Look,
    off: Look,
    inactive_text: Vec4,
    hovered: bool,
}

impl<Msg> Toggle<Msg> {
    pub fn new(
        label: impl Into<String>,
        state: Rc<Cell<bool>>,
        font: FontId,
        renderer: &RenderContext,
    ) -> Self {
        Self::measured(label.into(), state, font, &renderer.get_font_from_id(font))
    }

    fn measured(label: String, state: Rc<Cell<bool>>, font_id: FontId, font: &Font) -> Self {
        let text_size = font.measure(&label);
        let (on, off, inactive_text) = looks(&STYLE);
        let mut retval = Self {
            rect: Rectangle::default(),
            text_size,
            label,
            hovered: false,
            state,
            active: Bound::Fixed(true),
            on_toggle: None,
            font_id,
            on,
            off,
            inactive_text,
        };
        retval.fit(text_size);
        retval
    }

    pub fn use_style(mut self, style: &Style) -> Self {
        (self.on, self.off, self.inactive_text) = looks(style);
        self
    }

    pub fn on_toggle(mut self, msg: Msg) -> Self {
        self.on_toggle = Some(msg);
        self
    }

    pub fn active(mut self, active: impl Into<Bound<bool>>) -> Self {
        self.active = active.into();
        self
    }

    fn fit(&mut self, text_size: Vec2) {
        self.text_size = text_size;
        let gap = if text_size.x > 0.0 { LABEL_GAP } else { 0.0 };
        self.rect.size = vec2(TRACK_W + gap + text_size.x, TRACK_H.max(text_size.y));
    }

    fn look(&self) -> Look {
        if self.state.get() {
            self.on
        } else {
            self.off
        }
    }

    fn text_color(&self) -> Vec4 {
        if self.active.get() {
            self.look().text
        } else {
            self.inactive_text
        }
    }

    fn track_rect(&self) -> Rectangle {
        Rectangle::new(
            self.rect.pos.x + self.rect.size.x - TRACK_W,
            self.rect.pos.y + (self.rect.size.y - TRACK_H) * 0.5,
            TRACK_W,
            TRACK_H,
        )
    }

    fn knob_rect(&self) -> Rectangle {
        let track = self.track_rect();
        let x = if self.state.get() {
            track.pos.x + TRACK_W - TRACK_H
        } else {
            track.pos.x
        };
        Rectangle::new(x, track.pos.y, TRACK_H, TRACK_H)
    }
}

fn looks(style: &Style) -> (Look, Look, Vec4) {
    let on = Look {
        fill: style.accent_surface,
        text: style.text,
        border: Some(Border::new(style.accent, 1.0)),
    };
    let off = Look {
        fill: style.surface,
        text: style.text,
        border: Some(Border::new(style.border, 1.0)),
    };
    (on, off, style.text_disabled)
}

impl<Msg: Clone> Toggle<Msg> {
    fn handle(
        &mut self,
        input: &Input,
        over: &dyn Fn(&Rectangle) -> bool,
        msgq: &mut MsgQueue<Msg>,
    ) {
        self.hovered = over(&self.rect);
        if self.hovered && input.take_click() && self.active.get() {
            if let Some(msg) = &self.on_toggle {
                msgq.push(msg.clone());
            }
        }
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Toggle<Msg> {
    fn update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>) {
        self.handle(&app.input, &|r| app.mouse_over(r), msgq);
    }

    fn render(&self, app: &App) {
        let r = &app.renderer;
        let text_color = self.text_color();

        let text_pos =
            self.rect.pos + vec2(0.0, ((self.rect.size.y - self.text_size.y) * 0.5).floor());
        with_font(r, Some(self.font_id), || {
            r.draw_text(text_pos, &self.label, text_color)
        });

        self.look().draw_box(r, self.track_rect());
        r.fill_rect(self.knob_rect(), text_color);
    }

    fn size(&self) -> Vec2 {
        self.rect.size
    }

    fn layout(&mut self, pos: Vec2) {
        self.rect.pos = pos;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        registry::Handle,
        render::text::test_font,
        ui::test_util::{click_at, msgs, over},
    };

    fn measured(label: &str, state: Rc<Cell<bool>>) -> Toggle<u32> {
        Toggle::measured(
            label.to_string(),
            state,
            Handle::for_tests(1),
            &test_font(Handle::for_tests(0)),
        )
    }

    fn toggle() -> (Toggle<u32>, Rc<Cell<bool>>) {
        let state = Rc::new(Cell::new(false));
        let mut t = measured("Sound", state.clone()).on_toggle(1);
        t.layout(vec2(10.0, 10.0));
        (t, state)
    }

    fn click(t: &mut Toggle<u32>, x: f32, y: f32) -> (Vec<u32>, bool) {
        let input = click_at(x, y);
        let mut q = MsgQueue::new();
        t.handle(&input, &over(&input), &mut q);
        (msgs(q), input.is_click_consumed())
    }

    #[test]
    fn a_new_toggle_takes_up_room_for_its_label_then_the_track() {
        let (t, _) = toggle();
        assert_eq!(Widget::<u32>::size(&t), vec2(98.0, TRACK_H));
        assert_eq!(t.track_rect(), Rectangle::new(68.0, 10.0, TRACK_W, TRACK_H));
        assert_eq!(t.font_id, Handle::for_tests(1));
    }

    #[test]
    fn a_label_taller_than_the_track_centers_the_track_beside_it() {
        let (mut t, _) = toggle();
        t.fit(vec2(52.0, 30.0));
        assert_eq!(Widget::<u32>::size(&t), vec2(100.0, 30.0));
        assert_eq!(t.track_rect(), Rectangle::new(70.0, 16.0, TRACK_W, TRACK_H));
    }

    #[test]
    fn an_empty_label_is_just_the_track() {
        let t = measured("", Rc::new(Cell::new(false)));
        assert_eq!(Widget::<u32>::size(&t), vec2(TRACK_W, TRACK_H));
    }

    #[test]
    fn the_knob_slides_over_when_the_state_is_on() {
        let (t, state) = toggle();
        assert_eq!(t.knob_rect().pos.x, 68.0);
        state.set(true);
        assert_eq!(t.knob_rect().pos.x, 68.0 + TRACK_W - TRACK_H);
    }

    #[test]
    fn its_track_follows_the_state_from_the_default_style() {
        let (t, state) = toggle();
        assert_eq!(t.look().fill, STYLE.surface);
        assert_eq!(t.look().border, Some(Border::new(STYLE.border, 1.0)));
        state.set(true);
        assert_eq!(t.look().fill, STYLE.accent_surface);
        assert_eq!(t.look().border, Some(Border::new(STYLE.accent, 1.0)));
    }

    #[test]
    fn clicking_anywhere_on_it_sends_its_message_without_flipping_the_state() {
        let (mut t, state) = toggle();
        assert_eq!(click(&mut t, 20.0, 20.0), (vec![1], true));
        assert_eq!(click(&mut t, 90.0, 20.0), (vec![1], true));
        assert!(!state.get());
    }

    #[test]
    fn clicking_off_it_does_nothing() {
        let (mut t, _) = toggle();
        assert_eq!(click(&mut t, 200.0, 20.0), (vec![], false));
    }

    #[test]
    fn an_inactive_toggle_swallows_the_click_without_sending() {
        let (t, _) = toggle();
        let mut t = t.active(false);
        assert_eq!(click(&mut t, 20.0, 20.0), (vec![], true));
    }

    #[test]
    fn a_bound_active_follows_its_source() {
        let src = Rc::new(Cell::new(false));
        let (t, _) = toggle();
        let mut t = t.active(src.clone());
        assert_eq!(click(&mut t, 20.0, 20.0).0, []);
        assert_eq!(t.text_color(), STYLE.text_disabled);
        src.set(true);
        assert_eq!(click(&mut t, 20.0, 20.0).0, [1]);
        assert_eq!(t.text_color(), STYLE.text);
    }
}
