use std::{cell::Cell, marker::PhantomData, rc::Rc};

use nalgebra_glm::Vec2;

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::{Input, MouseButton},
    ui::{
        bind::Bound,
        style::{Look, Style, STYLE},
        widget::{MsgQueue, Widget},
    },
};

const TRACK: f32 = 4.0;

pub struct Slider<Msg> {
    rect: Rectangle,
    value: Bound<f32>, // normalized 0..1
    dragging: bool,
    was_down: bool,
    track: Look,
    knob: Look,
    _msg: PhantomData<Msg>,
}

impl<Msg> Slider<Msg> {
    pub fn new(size: Vec2, value: Rc<Cell<f32>>) -> Self {
        let (track, knob) = looks(&STYLE);
        Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size,
            },
            value: value.into(),
            dragging: false,
            was_down: false,
            track,
            knob,
            _msg: PhantomData,
        }
    }

    pub fn use_style(mut self, style: &Style) -> Self {
        (self.track, self.knob) = looks(style);
        self
    }

    fn fraction_at(&self, pos: Vec2) -> f32 {
        (pos.x - self.rect.pos.x) / self.rect.size.x
    }

    fn knob_x(&self) -> f32 {
        self.rect.pos.x + self.value.unit() * self.rect.size.x
    }

    fn handle(&mut self, input: &Input, over: &dyn Fn(&Rectangle) -> bool) {
        let down = input.mouse_down(MouseButton::Left);
        let pressed = down && !self.was_down;
        self.was_down = down;

        let hovered = over(&self.rect);
        if pressed && hovered && !input.is_click_consumed() {
            self.dragging = true;
        }
        let clicked = hovered && input.take_click();
        if self.dragging || clicked {
            self.value.set_unit(self.fraction_at(input.mouse_pos));
        }
        if !down {
            self.dragging = false;
        }
    }
}

fn looks(style: &Style) -> (Look, Look) {
    let plain = |fill| Look {
        fill,
        text: style.text,
        border: None,
    };
    (plain(style.border), plain(style.accent))
}

impl<Msg: Clone + 'static> Widget<Msg> for Slider<Msg> {
    fn update(&mut self, app: &App, _msgq: &mut MsgQueue<Msg>) {
        self.handle(&app.input, &|r| app.mouse_over(r));
    }

    fn render(&self, app: &App) {
        let r = &app.renderer;
        let cy = self.rect.pos.y + self.rect.size.y * 0.5;
        r.fill_rect(
            Rectangle::new(self.rect.pos.x, cy - TRACK * 0.5, self.rect.size.x, TRACK),
            self.track.fill,
        );
        r.fill_rect(
            Rectangle::new(self.knob_x() - 3.0, cy - 8.0, 6.0, 16.0),
            self.knob.fill,
        );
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
    use crate::{
        input::test_events::{motion, mouse_down, mouse_up, run_tick},
        ui::test_util::{click_at, over},
    };
    use nalgebra_glm::vec2;
    use sdl2::mouse::MouseButton::Left;

    fn slider() -> (Slider<u32>, Rc<Cell<f32>>) {
        let value = Rc::new(Cell::new(0.5));
        let mut s = Slider::new(vec2(200.0, 20.0), value.clone());
        Widget::<u32>::layout(&mut s, vec2(100.0, 0.0));
        (s, value)
    }

    fn step(s: &mut Slider<u32>, input: &mut Input, events: &[sdl2::event::Event]) {
        run_tick(input, events);
        s.handle(input, &over(input));
    }

    #[test]
    fn it_is_the_size_it_was_made_with_wherever_it_goes() {
        let (s, _) = slider();
        assert_eq!(Widget::<u32>::size(&s), vec2(200.0, 20.0));
        assert_eq!(s.rect.pos, vec2(100.0, 0.0));
    }

    #[test]
    fn fraction_at_runs_zero_to_one_across_the_track() {
        let (s, _) = slider();
        assert_eq!(s.fraction_at(vec2(100.0, 0.0)), 0.0);
        assert_eq!(s.fraction_at(vec2(150.0, 0.0)), 0.25);
        assert_eq!(s.fraction_at(vec2(300.0, 0.0)), 1.0);
        assert_eq!(s.fraction_at(vec2(0.0, 0.0)), -0.5);
        assert_eq!(s.fraction_at(vec2(900.0, 0.0)), 4.0);
    }

    #[test]
    fn it_starts_from_the_default_style() {
        let (s, _) = slider();
        assert_eq!(s.track.fill, STYLE.border);
        assert_eq!(s.knob.fill, STYLE.accent);
    }

    #[test]
    fn the_knob_sits_at_the_value() {
        let (s, value) = slider();
        assert_eq!(s.knob_x(), 200.0);
        value.set(2.0);
        assert_eq!(s.knob_x(), 300.0);
    }

    #[test]
    fn pressing_and_dragging_follows_the_mouse_even_off_the_end() {
        let (mut s, value) = slider();
        let mut input = Input::default();
        step(
            &mut s,
            &mut input,
            &[motion(150, 10, 0, 0), mouse_down(Left, 150, 10)],
        );
        assert!(s.dragging);
        assert_eq!(value.get(), 0.25);

        step(&mut s, &mut input, &[motion(250, 80, 0, 0)]);
        assert_eq!(value.get(), 0.75);

        step(&mut s, &mut input, &[motion(500, 80, 0, 0)]);
        assert_eq!(value.get(), 1.0);

        step(
            &mut s,
            &mut input,
            &[motion(120, 80, 0, 0), mouse_up(Left, 120, 80)],
        );
        assert!(!s.dragging);
        assert_eq!(value.get(), 0.1);

        step(&mut s, &mut input, &[motion(250, 10, 0, 0)]);
        assert_eq!(value.get(), 0.1);
    }

    #[test]
    fn pressing_elsewhere_and_dragging_onto_it_does_nothing() {
        let (mut s, value) = slider();
        let mut input = Input::default();
        step(
            &mut s,
            &mut input,
            &[motion(10, 10, 0, 0), mouse_down(Left, 10, 10)],
        );
        step(&mut s, &mut input, &[motion(150, 10, 0, 0)]);
        assert!(!s.dragging);
        assert_eq!(value.get(), 0.5);
    }

    #[test]
    fn a_quick_click_jumps_to_where_it_landed_and_takes_the_click() {
        let (mut s, value) = slider();
        let input = click_at(250.0, 10.0);
        s.handle(&input, &over(&input));
        assert_eq!(value.get(), 0.75);
        assert!(input.is_click_consumed());
        assert!(!s.dragging);
    }

    #[test]
    fn a_click_something_else_took_is_ignored() {
        let (mut s, value) = slider();
        let input = click_at(250.0, 10.0);
        input.consume_click();
        s.handle(&input, &over(&input));
        assert_eq!(value.get(), 0.5);
    }
}
