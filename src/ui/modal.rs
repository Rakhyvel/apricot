use nalgebra_glm::{Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::{
        anchor::{Anchor, AnchorPoint},
        bind::Bound,
        widget::{window_size, MsgQueue, UpdateCx, Widget},
    },
};

pub struct Modal<Msg> {
    anchor: Anchor<Msg>,
    shown: Bound<bool>,
    backdrop: Option<Vec4>,
}

impl<Msg: Clone + 'static> Modal<Msg> {
    pub fn new(child: impl Widget<Msg> + 'static) -> Self {
        Self {
            anchor: Anchor::new(child, AnchorPoint::Center),
            shown: Bound::Fixed(false),
            backdrop: None,
        }
    }

    pub fn shown(mut self, shown: impl Into<Bound<bool>>) -> Self {
        self.shown = shown.into();
        self
    }

    pub fn backdrop(mut self, color: Vec4) -> Self {
        self.backdrop = Some(color);
        self
    }

    pub fn set_shown(&mut self, shown: bool) {
        self.shown.set(shown)
    }

    pub fn is_shown(&self) -> bool {
        self.shown.get()
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Modal<Msg> {
    fn overlay_update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        if self.is_shown() {
            self.anchor.overlay_update(cx, msgq);
        }
    }

    fn update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        if !self.is_shown() {
            return;
        }
        self.anchor.update(cx, msgq);
        cx.input.consume_click();
        cx.input.consume_wheel();
        cx.input.capture_pointer();
    }

    fn render(&self, app: &App) {
        if !self.is_shown() {
            return;
        }
        if let Some(color) = self.backdrop {
            let window = Rectangle {
                pos: Vec2::zeros(),
                size: window_size(app),
            };
            app.renderer.fill_rect(window, color);
        }
        self.anchor.render(app);
    }

    fn measure(&self) -> Vec2 {
        self.anchor.measure()
    }

    fn place(&mut self, area: Rectangle) {
        self.anchor.place(area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{
        test_util::{click_and_wheel_at, cx, log, taken, Probe, Stub},
        widget::{dispatch, place_in},
    };
    use nalgebra_glm::vec2;
    use std::{cell::Cell, rc::Rc};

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
    fn a_bound_shown_follows_its_source_both_ways() {
        let (stub, _) = Stub::new(10.0, 10.0);
        let src = Rc::new(Cell::new(false));
        let mut m = Modal::<u32>::new(stub).shown(src.clone());
        src.set(true);
        assert!(m.is_shown());
        m.set_shown(false);
        assert!(!src.get());
    }

    #[test]
    fn it_centers_its_child_in_the_window_even_while_hidden() {
        let (stub, pos) = Stub::new(200.0, 100.0);
        let mut m = Modal::<u32>::new(stub);
        place_in(vec2(800.0, 600.0), &mut m);
        assert_eq!(pos.get(), vec2(300.0, 250.0));
        assert_eq!(Widget::<u32>::measure(&m), vec2(200.0, 100.0));
    }
}
