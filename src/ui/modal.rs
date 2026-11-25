use nalgebra_glm::{Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::{
        anchor::AnchorPoint,
        widget::{window_size, MsgQueue, UpdateCx, Widget},
    },
};

pub struct Modal<Msg> {
    rect: Rectangle,
    child: Box<dyn Widget<Msg>>,
    shown: bool,
    backdrop: Option<Vec4>,
}

impl<Msg: Clone + 'static> Modal<Msg> {
    pub fn new(child: impl Widget<Msg> + 'static) -> Self {
        let mut retval = Self {
            rect: Rectangle::default(),
            child: Box::new(child),
            shown: false,
            backdrop: None,
        };
        retval.layout(retval.rect.pos);
        retval
    }

    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    pub fn backdrop(mut self, color: Vec4) -> Self {
        self.backdrop = Some(color);
        self
    }

    pub fn set_shown(&mut self, shown: bool) {
        self.shown = shown
    }

    pub fn is_shown(&self) -> bool {
        self.shown
    }

    /// Force layout to the correct centered position immediately, without waiting for the next update().
    /// Call this after constructing or rebuilding a Modal so the first render is in the right place.
    pub fn reposition(&mut self, app: &App) {
        self.place(window_size(app));
    }

    fn place(&mut self, window: Vec2) {
        self.rect.pos = AnchorPoint::Center.place(window, self.child.size(), Vec2::zeros());
        self.child.layout(self.rect.pos);
        self.rect.size = self.child.size();
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Modal<Msg> {
    fn overlay_update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        if !self.shown {
            return;
        }
        self.place(cx.window);
        self.child.overlay_update(cx, msgq);
        self.child.update(cx, msgq);
        cx.input.consume_click();
        cx.input.consume_wheel();
        cx.input.capture_pointer();
    }

    fn update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn render(&self, app: &App) {
        if !self.shown {
            return;
        }
        if let Some(color) = self.backdrop {
            let window = Rectangle {
                pos: Vec2::zeros(),
                size: window_size(app),
            };
            app.renderer.fill_rect(window, color);
        }
        self.child.render(app);
    }

    fn size(&self) -> Vec2 {
        self.rect.size
    }

    fn layout(&mut self, _pos: Vec2) {
        self.child.layout(self.rect.pos);
        self.rect.size = self.child.size();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{
        test_util::{click_and_wheel_at, cx, log, taken, Probe, Stub},
        widget::dispatch,
    };
    use nalgebra_glm::vec2;

    const EVERYWHERE: Rectangle = Rectangle {
        pos: Vec2::new(0.0, 0.0),
        size: Vec2::new(800.0, 600.0),
    };

    #[test]
    fn a_shown_modal_hides_the_pointer_from_everything_dispatched_after_it() {
        let log = log();
        let mut modal = Modal::<u32>::new(Probe::new("inside", EVERYWHERE, &log)).shown(true);
        let mut behind = Probe::new("behind", EVERYWHERE, &log);
        let input = click_and_wheel_at(10.0, 10.0, 1);
        let cx = cx(&input);
        dispatch(&cx, &mut modal);
        dispatch::<u32>(&cx, &mut behind);
        assert_eq!(
            taken(&log),
            [
                "overlay inside",
                "update inside",
                "hover inside",
                "click inside",
                "overlay behind",
                "update behind",
            ]
        );
    }

    #[test]
    fn a_shown_modal_takes_the_click_and_the_wheel_even_off_its_child() {
        let (stub, _) = Stub::new(200.0, 100.0);
        let mut modal = Modal::<u32>::new(stub).shown(true);
        let input = click_and_wheel_at(5.0, 5.0, 1);
        dispatch(&cx(&input), &mut modal);
        assert!(input.is_click_consumed());
        assert!(input.is_wheel_consumed());
        assert!(input.is_pointer_captured());
        assert_eq!(modal.rect.pos, vec2(300.0, 250.0));
    }

    #[test]
    fn a_hidden_modal_leaves_everything_alone() {
        let log = log();
        let mut modal = Modal::<u32>::new(Probe::new("inside", EVERYWHERE, &log));
        let input = click_and_wheel_at(5.0, 5.0, 1);
        dispatch(&cx(&input), &mut modal);
        assert!(taken(&log).is_empty());
        assert!(!input.is_click_consumed());
        assert!(!input.is_wheel_consumed());
        assert!(!input.is_pointer_captured());
    }

    #[test]
    fn it_starts_hidden_and_can_be_shown_and_hidden() {
        let (stub, _) = Stub::new(10.0, 10.0);
        let mut m = Modal::<u32>::new(stub);
        assert!(!m.is_shown());
        m.set_shown(true);
        assert!(m.is_shown());
        let m = m.shown(false);
        assert!(!m.is_shown());
    }

    #[test]
    fn placing_centers_the_child_in_the_window() {
        let (stub, pos) = Stub::new(200.0, 100.0);
        let mut m = Modal::<u32>::new(stub).shown(true);
        m.place(vec2(800.0, 600.0));
        assert_eq!(pos.get(), vec2(300.0, 250.0));
        assert_eq!(m.rect, Rectangle::new(300.0, 250.0, 200.0, 100.0));
    }

    #[test]
    fn a_parent_laying_it_out_does_not_move_it_off_center() {
        let (stub, pos) = Stub::new(200.0, 100.0);
        let mut m = Modal::<u32>::new(stub);
        m.place(vec2(800.0, 600.0));
        m.layout(vec2(1.0, 1.0));
        assert_eq!(pos.get(), vec2(300.0, 250.0));
        assert_eq!(Widget::<u32>::size(&m), vec2(200.0, 100.0));
    }
}
