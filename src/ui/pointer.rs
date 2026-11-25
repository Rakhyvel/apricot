use nalgebra_glm::Vec2;

use crate::{
    geometry::rectangle::Rectangle,
    input::{Input, MouseButton},
    ui::{bind::Bound, widget::MsgQueue},
};

/// Input handler for mouse pointer position and hovering
#[derive(Clone, Copy)]
pub struct Pointer<'a> {
    input: &'a Input,
    clip: Option<Rectangle>,
}

impl<'a> Pointer<'a> {
    pub(crate) fn new(input: &'a Input, clip: Option<Rectangle>) -> Self {
        Self { input, clip }
    }

    pub fn input(&self) -> &'a Input {
        self.input
    }

    pub fn pos(&self) -> Vec2 {
        self.input.mouse_pos
    }

    pub fn over(&self, rect: &Rectangle) -> bool {
        let pos = self.pos();
        !self.input.is_pointer_captured()
            && rect.contains_point(&pos)
            && self.clip.is_none_or(|clip| clip.contains_point(&pos))
    }
}

/// Input handler for mouse clicking
pub(crate) struct Press<Msg> {
    pub(crate) hovered: bool,
    pub(crate) active: Bound<bool>,
    pub(crate) msg: Option<Msg>,
}

impl<Msg> Press<Msg> {
    pub(crate) fn new() -> Self {
        Self {
            hovered: false,
            active: Bound::Fixed(true),
            msg: None,
        }
    }
}

impl<Msg: Clone> Press<Msg> {
    pub(crate) fn handle(&mut self, rect: &Rectangle, pointer: Pointer, msgq: &mut MsgQueue<Msg>) {
        self.hovered = pointer.over(rect);
        if self.hovered && pointer.input().take_click() && self.active.get() {
            if let Some(msg) = &self.msg {
                msgq.push(msg.clone());
            }
        }
    }
}

/// Input handler for mouse dragging
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Drag {
    dragging: bool,
    was_down: bool,
}

impl Drag {
    pub fn update(&mut self, rect: &Rectangle, pointer: Pointer) -> bool {
        let input = pointer.input();
        let down = input.mouse_down(MouseButton::Left);
        let pressed = down && !self.was_down;
        self.was_down = down;

        let hovered = pointer.over(rect);
        if pressed && hovered && !input.is_click_consumed() {
            self.dragging = true;
        }
        let clicked = hovered && input.take_click();
        let pulling = self.dragging || clicked;
        if !down {
            self.dragging = false;
        }
        pulling
    }

    pub fn is_dragging(&self) -> bool {
        self.dragging
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        input::test_events::{motion, mouse_down, mouse_up, run_tick},
        ui::test_util::{click_at, hover_at, msgs},
    };
    use sdl2::mouse::MouseButton::Left;

    const RECT: Rectangle = Rectangle {
        pos: Vec2::new(10.0, 10.0),
        size: Vec2::new(100.0, 30.0),
    };

    #[test]
    fn the_pointer_is_over_a_rectangle_it_is_inside() {
        let input = hover_at(50.0, 20.0);
        assert!(Pointer::new(&input, None).over(&RECT));
        let input = hover_at(150.0, 20.0);
        assert!(!Pointer::new(&input, None).over(&RECT));
    }

    #[test]
    fn nothing_is_under_a_captured_pointer() {
        let input = hover_at(50.0, 20.0);
        input.capture_pointer();
        assert!(!Pointer::new(&input, None).over(&RECT));
    }

    #[test]
    fn a_clip_hides_whatever_is_outside_it() {
        let input = hover_at(50.0, 20.0);
        let inside = Rectangle::new(0.0, 0.0, 60.0, 60.0);
        let outside = Rectangle::new(0.0, 0.0, 40.0, 60.0);
        assert!(Pointer::new(&input, Some(inside)).over(&RECT));
        assert!(!Pointer::new(&input, Some(outside)).over(&RECT));
    }

    fn press(p: &mut Press<u32>, input: &Input) -> Vec<u32> {
        let mut q = MsgQueue::new();
        p.handle(&RECT, Pointer::new(input, None), &mut q);
        msgs(q)
    }

    #[test]
    fn a_press_sends_its_message_when_clicked_and_takes_the_click() {
        let mut p = Press::new();
        p.msg = Some(7);
        let input = click_at(50.0, 20.0);
        assert_eq!(press(&mut p, &input), [7]);
        assert!(p.hovered && input.is_click_consumed());
    }

    #[test]
    fn a_press_without_a_message_or_while_inactive_still_takes_the_click() {
        let mut p = Press::<u32>::new();
        let input = click_at(50.0, 20.0);
        assert!(press(&mut p, &input).is_empty());
        assert!(input.is_click_consumed());

        p.msg = Some(7);
        p.active = Bound::Fixed(false);
        let input = click_at(50.0, 20.0);
        assert!(press(&mut p, &input).is_empty());
        assert!(input.is_click_consumed());
    }

    #[test]
    fn a_press_ignores_clicks_elsewhere_and_clicks_already_taken() {
        let mut p = Press::new();
        p.msg = Some(7);
        let input = click_at(150.0, 20.0);
        assert!(press(&mut p, &input).is_empty());
        assert!(!p.hovered && !input.is_click_consumed());

        let input = click_at(50.0, 20.0);
        input.consume_click();
        assert!(press(&mut p, &input).is_empty());
        assert!(p.hovered);
    }

    fn step(d: &mut Drag, input: &mut Input, events: &[sdl2::event::Event]) -> bool {
        run_tick(input, events);
        d.update(&RECT, Pointer::new(input, None))
    }

    #[test]
    fn a_drag_starts_on_a_press_inside_and_follows_until_release() {
        let mut d = Drag::default();
        let mut input = Input::default();
        assert!(step(
            &mut d,
            &mut input,
            &[motion(20, 20, 0, 0), mouse_down(Left, 20, 20)]
        ));
        assert!(d.is_dragging());
        assert!(step(&mut d, &mut input, &[motion(500, 300, 0, 0)]));
        assert!(step(&mut d, &mut input, &[mouse_up(Left, 500, 300)]));
        assert!(!d.is_dragging());
        assert!(!step(&mut d, &mut input, &[motion(20, 20, 0, 0)]));
    }

    #[test]
    fn a_press_that_starts_outside_never_drags() {
        let mut d = Drag::default();
        let mut input = Input::default();
        assert!(!step(
            &mut d,
            &mut input,
            &[motion(200, 20, 0, 0), mouse_down(Left, 200, 20)]
        ));
        assert!(!step(&mut d, &mut input, &[motion(20, 20, 0, 0)]));
        assert!(!d.is_dragging());
    }

    #[test]
    fn a_quick_click_pulls_once_and_takes_the_click() {
        let mut d = Drag::default();
        let input = click_at(20.0, 20.0);
        assert!(d.update(&RECT, Pointer::new(&input, None)));
        assert!(input.is_click_consumed());
        assert!(!d.is_dragging());
    }

    #[test]
    fn a_press_something_else_took_never_drags() {
        let mut d = Drag::default();
        let mut input = Input::default();
        run_tick(
            &mut input,
            &[motion(20, 20, 0, 0), mouse_down(Left, 20, 20)],
        );
        input.consume_click();
        assert!(!d.update(&RECT, Pointer::new(&input, None)));
        assert!(!d.is_dragging());
    }
}
