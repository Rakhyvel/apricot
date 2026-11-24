use nalgebra_glm::Vec2;

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::{msg::MsgQueue, widget::Widget},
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
        let mut retval = Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size,
            },
            child: Box::new(child),
            offset: Vec2::zeros(),
            content_size: Vec2::zeros(),
        };
        retval.layout(retval.rect.pos);
        retval
    }

    pub fn offset(&self) -> Vec2 {
        self.offset
    }

    fn max_offset(&self) -> f32 {
        (self.content_size.y - self.rect.size.y).max(0.0)
    }

    fn scroll_by(&mut self, notches: f32) {
        self.offset.y -= SCROLL_SENSITIVITY * notches;
        self.layout(self.rect.pos);
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for ScrollContainer<Msg> {
    fn overlay_update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>) {
        app.renderer.push_clip(self.rect);
        self.child.overlay_update(app, msgq);
        app.renderer.pop_clip();
    }

    fn update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>) {
        // TODO: Add scroll bar
        // Update child first, so that if it's another scroll container it gets the scroll first
        app.renderer.push_clip(self.rect);
        self.child.update(app, msgq);
        app.renderer.pop_clip();

        let input = &app.input;
        if input.mouse_wheel != 0.0 && !input.is_wheel_consumed() && app.mouse_over(&self.rect) {
            input.consume_wheel();
            self.scroll_by(input.mouse_wheel);
        }
    }

    fn render(&self, app: &App) {
        // TODO: Render the scroll bar
        app.renderer.push_clip(self.rect);
        self.child.render(app);
        app.renderer.pop_clip();
    }

    fn size(&self) -> Vec2 {
        self.rect.size
    }

    fn layout(&mut self, pos: Vec2) {
        self.rect.pos = pos;
        self.content_size = self.child.size();
        self.offset.y = self.offset.y.clamp(0.0, self.max_offset());
        self.child.layout(pos - self.offset);
        self.content_size = self.child.size();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_util::Stub;
    use nalgebra_glm::vec2;

    fn scroller(content_height: f32) -> (ScrollContainer<u32>, std::rc::Rc<std::cell::Cell<Vec2>>) {
        let (stub, pos) = Stub::new(50.0, content_height);
        let mut s = ScrollContainer::new(vec2(100.0, 100.0), stub);
        s.layout(vec2(10.0, 20.0));
        (s, pos)
    }

    #[test]
    fn it_starts_at_the_top() {
        let (s, pos) = scroller(300.0);
        assert_eq!(s.offset(), Vec2::zeros());
        assert_eq!(pos.get(), vec2(10.0, 20.0));
        assert_eq!(Widget::<u32>::size(&s), vec2(100.0, 100.0));
    }

    #[test]
    fn scrolling_down_moves_the_content_up() {
        let (mut s, pos) = scroller(300.0);
        s.scroll_by(-1.0);
        assert_eq!(s.offset(), vec2(0.0, SCROLL_SENSITIVITY));
        assert_eq!(pos.get(), vec2(10.0, 20.0 - SCROLL_SENSITIVITY));
    }

    #[test]
    fn scrolling_stops_at_both_ends() {
        let (mut s, pos) = scroller(300.0);
        s.scroll_by(-100.0);
        assert_eq!(s.offset().y, 200.0);
        assert_eq!(pos.get().y, -180.0);
        s.scroll_by(100.0);
        assert_eq!(s.offset().y, 0.0);
    }

    #[test]
    fn content_shorter_than_the_view_never_scrolls() {
        let (mut s, pos) = scroller(40.0);
        s.scroll_by(-3.0);
        assert_eq!(s.offset().y, 0.0);
        assert_eq!(pos.get(), vec2(10.0, 20.0));
    }
}
