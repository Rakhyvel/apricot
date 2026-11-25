use nalgebra_glm::Vec2;

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::{
        pointer::Pointer,
        widget::{MsgQueue, UpdateCx, Widget},
    },
};

const SCROLL_SENSITIVITY: f32 = 50.0;

pub struct ScrollContainer<Msg> {
    rect: Rectangle,
    child: Box<dyn Widget<Msg>>,
    offset: Vec2,
    content_size: Vec2,
}

impl<Msg: Clone + 'static> ScrollContainer<Msg> {
    pub fn new(size: Vec2, child: impl Widget<Msg> + 'static) -> Self {
        Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size,
            },
            child: Box::new(child),
            offset: Vec2::zeros(),
            content_size: Vec2::zeros(),
        }
    }

    fn max_offset(&self) -> f32 {
        (self.content_size.y - self.rect.size.y).max(0.0)
    }

    fn scroll_by(&mut self, notches: f32) {
        self.offset.y -= SCROLL_SENSITIVITY * notches;
        self.place(self.rect);
    }

    fn handle_wheel(&mut self, pointer: Pointer) {
        let input = pointer.input();
        if input.mouse_wheel != 0.0 && !input.is_wheel_consumed() && pointer.over(&self.rect) {
            input.consume_wheel();
            self.scroll_by(input.mouse_wheel);
        }
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for ScrollContainer<Msg> {
    fn overlay_update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        let child = &mut self.child;
        cx.with_clip(self.rect, || child.overlay_update(cx, msgq));
    }

    fn update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        // TODO: Add scroll bar
        // Update child first, so that if it's another scroll container it gets the scroll first
        let child = &mut self.child;
        cx.with_clip(self.rect, || child.update(cx, msgq));
        self.handle_wheel(cx.pointer());
    }

    fn render(&self, app: &App) {
        // TODO: Render the scroll bar
        app.renderer.push_clip(self.rect);
        self.child.render(app);
        app.renderer.pop_clip();
    }

    fn measure(&self) -> Vec2 {
        self.rect.size
    }

    fn place(&mut self, area: Rectangle) {
        self.rect.pos = area.pos;
        self.content_size = self.child.measure();
        self.offset.y = self.offset.y.clamp(0.0, self.max_offset());
        self.child.place(Rectangle {
            pos: area.pos - self.offset,
            size: self.content_size,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{
        test_util::{click_at, cx, log, place_at, taken, wheel_at, Probe, Stub},
        widget::dispatch,
    };
    use nalgebra_glm::vec2;

    fn wheeled(s: &mut ScrollContainer<u32>, x: f32, y: f32, consumed: bool) -> bool {
        let input = wheel_at(x, y, -1);
        if consumed {
            input.consume_wheel();
        }
        dispatch(&cx(&input), s);
        input.is_wheel_consumed()
    }

    #[test]
    fn the_wheel_only_scrolls_it_over_the_view() {
        let (mut s, _) = scroller(300.0);
        assert!(!wheeled(&mut s, 500.0, 500.0, false));
        assert_eq!(s.offset.y, 0.0);
        assert!(wheeled(&mut s, 50.0, 50.0, false));
        assert_eq!(s.offset.y, SCROLL_SENSITIVITY);
    }

    #[test]
    fn a_wheel_something_else_took_leaves_it_alone() {
        let (mut s, _) = scroller(300.0);
        wheeled(&mut s, 50.0, 50.0, true);
        assert_eq!(s.offset.y, 0.0);
    }

    #[test]
    fn an_inner_scroller_gets_the_wheel_before_the_outer_one() {
        let (inner, _) = scroller(300.0);
        let mut outer = ScrollContainer::<u32>::new(vec2(100.0, 100.0), inner);
        place_at(&mut outer, vec2(10.0, 20.0));
        assert!(wheeled(&mut outer, 50.0, 50.0, false));
        assert_eq!(outer.offset.y, 0.0);
    }

    #[test]
    fn children_only_see_the_pointer_inside_the_view() {
        let log = log();
        let probes: crate::ui::Container<u32> = crate::container![
            Probe::new("in", Rectangle::new(10.0, 20.0, 50.0, 50.0), &log),
            Probe::new("out", Rectangle::new(10.0, 200.0, 50.0, 50.0), &log),
        ];
        let mut s = ScrollContainer::new(vec2(100.0, 100.0), probes);
        place_at(&mut s, vec2(10.0, 20.0));
        for (x, y) in [(20.0, 30.0), (20.0, 210.0)] {
            dispatch(&cx(&click_at(x, y)), &mut s);
        }
        let hovers: Vec<String> = taken(&log)
            .into_iter()
            .filter(|line| line.starts_with("hover"))
            .collect();
        assert_eq!(hovers, ["hover in"]);
    }

    fn scroller(content_height: f32) -> (ScrollContainer<u32>, std::rc::Rc<std::cell::Cell<Vec2>>) {
        let (stub, pos) = Stub::new(50.0, content_height);
        let mut s = ScrollContainer::new(vec2(100.0, 100.0), stub);
        place_at(&mut s, vec2(10.0, 20.0));
        (s, pos)
    }

    #[test]
    fn it_starts_at_the_top() {
        let (s, pos) = scroller(300.0);
        assert_eq!(s.offset, Vec2::zeros());
        assert_eq!(pos.get(), vec2(10.0, 20.0));
        assert_eq!(Widget::<u32>::measure(&s), vec2(100.0, 100.0));
    }

    #[test]
    fn scrolling_down_moves_the_content_up() {
        let (mut s, pos) = scroller(300.0);
        s.scroll_by(-1.0);
        assert_eq!(s.offset, vec2(0.0, SCROLL_SENSITIVITY));
        assert_eq!(pos.get(), vec2(10.0, 20.0 - SCROLL_SENSITIVITY));
    }

    #[test]
    fn scrolling_stops_at_both_ends() {
        let (mut s, pos) = scroller(300.0);
        s.scroll_by(-100.0);
        assert_eq!(s.offset.y, 200.0);
        assert_eq!(pos.get().y, -180.0);
        s.scroll_by(100.0);
        assert_eq!(s.offset.y, 0.0);
    }

    #[test]
    fn content_shorter_than_the_view_never_scrolls() {
        let (mut s, pos) = scroller(40.0);
        s.scroll_by(-3.0);
        assert_eq!(s.offset.y, 0.0);
        assert_eq!(pos.get(), vec2(10.0, 20.0));
    }
}
