use std::{cell::Cell, rc::Rc};

use nalgebra_glm::{vec2, Vec2};
use sdl2::mouse::MouseButton::Left;

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::{
        test_events::{motion, mouse_down, mouse_up, run_tick},
        Input,
    },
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

pub(crate) fn hover_at(x: f32, y: f32) -> Input {
    let mut input = Input::default();
    run_tick(&mut input, &[motion(x as i32, y as i32, 0, 0)]);
    input
}

pub(crate) fn click_at(x: f32, y: f32) -> Input {
    let (x, y) = (x as i32, y as i32);
    let mut input = Input::default();
    run_tick(
        &mut input,
        &[
            motion(x, y, 0, 0),
            mouse_down(Left, x, y),
            mouse_up(Left, x, y),
        ],
    );
    input
}

pub(crate) fn over(input: &Input) -> impl Fn(&Rectangle) -> bool + '_ {
    move |r| r.contains_point(&input.mouse_pos)
}

pub(crate) fn msgs<Msg>(q: MsgQueue<Msg>) -> Vec<Msg> {
    q.into_iter().collect()
}
