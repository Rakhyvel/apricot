use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use nalgebra_glm::{vec2, Vec2};
use sdl2::mouse::MouseButton::Left;

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::{
        test_events::{motion, mouse_down, mouse_up, run_tick, wheel},
        Input,
    },
    ui::{
        pointer::Pointer,
        widget::{MsgQueue, UpdateCx, Widget},
    },
};

pub(crate) struct Stub {
    size: Vec2,
    pos: Rc<Cell<Vec2>>,
    source: Option<Rc<Cell<Vec2>>>,
}

impl Stub {
    pub(crate) fn new(w: f32, h: f32) -> (Self, Rc<Cell<Vec2>>) {
        let pos = Rc::new(Cell::new(Vec2::zeros()));
        (
            Self {
                size: vec2(w, h),
                pos: pos.clone(),
                source: None,
            },
            pos,
        )
    }

    pub(crate) fn following(size: &Rc<Cell<Vec2>>) -> (Self, Rc<Cell<Vec2>>) {
        let (mut stub, pos) = Self::new(0.0, 0.0);
        stub.size = size.get();
        stub.source = Some(size.clone());
        (stub, pos)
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
    fn overlay_update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {
        if let Some(source) = &self.source {
            self.size = source.get();
        }
    }

    fn render(&self, _app: &App) {}

    fn measure(&self) -> Vec2 {
        self.size
    }

    fn place(&mut self, area: Rectangle) {
        self.pos.set(area.pos);
    }
}

pub(crate) type Log = Rc<RefCell<Vec<String>>>;

pub(crate) struct Probe {
    name: &'static str,
    area: Rectangle,
    log: Log,
}

impl Probe {
    pub(crate) fn new(name: &'static str, area: Rectangle, log: &Log) -> Self {
        Self {
            name,
            area,
            log: log.clone(),
        }
    }

    fn note(&self, what: &str) {
        self.log.borrow_mut().push(format!("{what} {}", self.name));
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Probe {
    fn overlay_update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {
        self.note("overlay");
    }

    fn update(&mut self, cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {
        self.note("update");
        let pointer = cx.pointer();
        if pointer.over(&self.area) {
            self.note("hover");
            if pointer.input().take_click() {
                self.note("click");
            }
        }
    }

    fn render(&self, _app: &App) {}

    fn measure(&self) -> Vec2 {
        self.area.size
    }

    fn place(&mut self, _area: Rectangle) {}
}

pub(crate) fn log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

pub(crate) fn taken(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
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

pub(crate) fn click_and_wheel_at(x: f32, y: f32, notches: i32) -> Input {
    let (x, y) = (x as i32, y as i32);
    let mut input = Input::default();
    run_tick(
        &mut input,
        &[
            motion(x, y, 0, 0),
            mouse_down(Left, x, y),
            mouse_up(Left, x, y),
            wheel(notches),
        ],
    );
    input
}

pub(crate) fn wheel_at(x: f32, y: f32, notches: i32) -> Input {
    let mut input = Input::default();
    run_tick(
        &mut input,
        &[motion(x as i32, y as i32, 0, 0), wheel(notches)],
    );
    input
}

pub(crate) fn pointer(input: &Input) -> Pointer<'_> {
    Pointer::new(input, None)
}

pub(crate) fn cx(input: &Input) -> UpdateCx<'_> {
    UpdateCx::headless(input, vec2(800.0, 600.0))
}

pub(crate) fn place_at(widget: &mut dyn Widget<u32>, pos: Vec2) {
    let size = widget.measure();
    widget.place(Rectangle { pos, size });
}

pub(crate) fn msgs<Msg>(q: MsgQueue<Msg>) -> Vec<Msg> {
    q.into_iter().collect()
}
