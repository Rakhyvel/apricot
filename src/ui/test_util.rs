use std::{cell::Cell, rc::Rc};

use nalgebra_glm::{vec2, Vec2};
use sdl2::{
    event::Event,
    mouse::{MouseButton, MouseState},
};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::Input,
    ui::{msg::MsgQueue, widget::Widget},
};

pub(crate) struct Stub {
    size: Vec2,
    pos: Rc<Cell<Vec2>>,
}

impl Stub {
    pub(crate) fn new(w: f32, h: f32) -> (Self, Rc<Cell<Vec2>>) {
        let pos = Rc::new(Cell::new(Vec2::zeros()));
        (
            Self {
                size: vec2(w, h),
                pos: pos.clone(),
            },
            pos,
        )
    }

    pub(crate) fn boxed<Msg: Clone + 'static>(
        w: f32,
        h: f32,
    ) -> (Box<dyn Widget<Msg>>, Rc<Cell<Vec2>>) {
        let (stub, pos) = Self::new(w, h);
        (Box::new(stub), pos)
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Stub {
    fn update(&mut self, _app: &App, _msgq: &mut MsgQueue<Msg>) {}

    fn render(&self, _app: &App) {}

    fn size(&self) -> Vec2 {
        self.size
    }

    fn layout(&mut self, pos: Vec2) {
        self.pos.set(pos);
    }
}

pub(crate) fn tick(input: &mut Input, events: &[Event]) {
    input.begin_tick();
    for event in events {
        input.handle_event(event);
    }
    input.end_tick();
}

pub(crate) fn motion(x: f32, y: f32) -> Event {
    Event::MouseMotion {
        timestamp: 0,
        window_id: 0,
        which: 0,
        mousestate: MouseState::from_sdl_state(0),
        x: x as i32,
        y: y as i32,
        xrel: 0,
        yrel: 0,
    }
}

pub(crate) fn left_down(x: f32, y: f32) -> Event {
    Event::MouseButtonDown {
        timestamp: 0,
        window_id: 0,
        which: 0,
        mouse_btn: MouseButton::Left,
        clicks: 1,
        x: x as i32,
        y: y as i32,
    }
}

pub(crate) fn left_up(x: f32, y: f32) -> Event {
    Event::MouseButtonUp {
        timestamp: 0,
        window_id: 0,
        which: 0,
        mouse_btn: MouseButton::Left,
        clicks: 1,
        x: x as i32,
        y: y as i32,
    }
}

pub(crate) fn hover_at(x: f32, y: f32) -> Input {
    let mut input = Input::default();
    tick(&mut input, &[motion(x, y)]);
    input
}

pub(crate) fn click_at(x: f32, y: f32) -> Input {
    let mut input = Input::default();
    tick(&mut input, &[motion(x, y), left_down(x, y), left_up(x, y)]);
    input
}

pub(crate) fn over(input: &Input) -> impl Fn(&Rectangle) -> bool + '_ {
    move |r| r.contains_point(&input.mouse_pos)
}

pub(crate) fn msgs<Msg>(q: MsgQueue<Msg>) -> Vec<Msg> {
    q.into_iter().collect()
}
