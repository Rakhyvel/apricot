use nalgebra_glm::{vec2, Vec2};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::MouseButton,
    ui::pointer::Pointer,
    ui::widget::{MsgQueue, UpdateCx, Widget},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorPoint {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl AnchorPoint {
    /// Get the screen fractions from an anchor point
    fn fractions(self) -> Vec2 {
        use AnchorPoint::*;
        let x = match self {
            TopLeft | CenterLeft | BottomLeft => 0.0,
            TopCenter | Center | BottomCenter => 0.5,
            TopRight | CenterRight | BottomRight => 1.0,
        };
        let y = match self {
            TopLeft | TopCenter | TopRight => 0.0,
            CenterLeft | Center | CenterRight => 0.5,
            BottomLeft | BottomCenter | BottomRight => 1.0,
        };
        vec2(x, y)
    }

    /// Get where you'd need to put a rectangle with `size` and `margin`, on a `window`
    pub fn place(self, window: Vec2, size: Vec2, margin: Vec2) -> Vec2 {
        let f = self.fractions();
        let inward = vec2(1.0 - 2.0 * f.x, 1.0 - 2.0 * f.y);
        (window - size).component_mul(&f) + margin.component_mul(&inward)
    }
}

pub struct Anchor<Msg> {
    rect: Rectangle,
    area: Rectangle,
    child: Box<dyn Widget<Msg>>,
    anchor: AnchorPoint,
    margin: Vec2,
}

impl<Msg: Clone + 'static> Anchor<Msg> {
    pub fn new(child: impl Widget<Msg> + 'static, anchor: AnchorPoint) -> Self {
        Self {
            rect: Rectangle::default(),
            area: Rectangle::default(),
            child: Box::new(child),
            anchor,
            margin: Vec2::zeros(),
        }
    }

    pub fn margin(mut self, margin: Vec2) -> Self {
        self.margin = margin;
        self
    }

    pub fn set_child(&mut self, child: impl Widget<Msg> + 'static) {
        self.child = Box::new(child);
        self.place(self.area);
    }

    fn swallow_click(&self, pointer: Pointer) {
        if pointer.input().mouse_clicked(MouseButton::Left) && pointer.over(&self.rect) {
            pointer.input().consume_click();
        }
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Anchor<Msg> {
    fn overlay_update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        self.child.overlay_update(cx, msgq);
    }

    fn update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        self.child.update(cx, msgq);
        self.swallow_click(cx.pointer());
    }

    fn render(&self, app: &App) {
        self.child.render(app);
    }

    fn measure(&self) -> Vec2 {
        self.child.measure() + self.margin * 2.0
    }

    fn place(&mut self, area: Rectangle) {
        let size = self.child.measure();
        self.area = area;
        self.rect = Rectangle {
            pos: area.pos + self.anchor.place(area.size, size, self.margin),
            size,
        };
        self.child.place(self.rect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{
        test_util::{click_at, cx, Stub},
        widget::dispatch,
        widget::place_in,
    };

    fn clicked_anchor_at(x: f32, y: f32) -> bool {
        let (stub, _) = Stub::new(SIZE.x, SIZE.y);
        let mut anchor = Anchor::<u32>::new(stub, AnchorPoint::TopLeft).margin(MARGIN);
        place_in(WINDOW, &mut anchor);
        let input = click_at(x, y);
        dispatch(&cx(&input), &mut anchor);
        input.is_click_consumed()
    }

    #[test]
    fn it_swallows_clicks_on_its_own_area_and_lets_the_rest_through() {
        assert!(clicked_anchor_at(20.0, 30.0));
        assert!(clicked_anchor_at(109.0, 69.0));
        assert!(!clicked_anchor_at(5.0, 5.0));
        assert!(!clicked_anchor_at(300.0, 300.0));
    }

    const WINDOW: Vec2 = Vec2::new(800.0, 600.0);
    const SIZE: Vec2 = Vec2::new(100.0, 50.0);
    const MARGIN: Vec2 = Vec2::new(10.0, 20.0);

    #[test]
    fn every_point_lands_where_it_says_with_the_margin_pushing_inward() {
        use AnchorPoint::*;
        let cases = [
            (TopLeft, vec2(10.0, 20.0)),
            (TopCenter, vec2(350.0, 20.0)),
            (TopRight, vec2(690.0, 20.0)),
            (CenterLeft, vec2(10.0, 275.0)),
            (Center, vec2(350.0, 275.0)),
            (CenterRight, vec2(690.0, 275.0)),
            (BottomLeft, vec2(10.0, 530.0)),
            (BottomCenter, vec2(350.0, 530.0)),
            (BottomRight, vec2(690.0, 530.0)),
        ];
        for (point, expected) in cases {
            assert_eq!(point.place(WINDOW, SIZE, MARGIN), expected, "{point:?}");
        }
    }

    #[test]
    fn placing_moves_the_child_and_takes_its_size() {
        let (stub, pos) = Stub::new(SIZE.x, SIZE.y);
        let mut anchor = Anchor::<u32>::new(stub, AnchorPoint::BottomRight).margin(MARGIN);
        place_in(WINDOW, &mut anchor);
        assert_eq!(pos.get(), vec2(690.0, 530.0));
        assert_eq!(anchor.rect, Rectangle::new(690.0, 530.0, 100.0, 50.0));
    }

    #[test]
    fn it_anchors_inside_whatever_area_it_is_given() {
        let (stub, pos) = Stub::new(SIZE.x, SIZE.y);
        let mut anchor = Anchor::<u32>::new(stub, AnchorPoint::Center);
        anchor.place(Rectangle::new(100.0, 200.0, 300.0, 150.0));
        assert_eq!(pos.get(), vec2(200.0, 250.0));
    }

    #[test]
    fn its_margin_is_room_around_the_child_wherever_it_is_anchored() {
        use AnchorPoint::*;
        for point in [TopLeft, Center, BottomRight] {
            let (stub, pos) = Stub::new(SIZE.x, SIZE.y);
            let mut anchor = Anchor::<u32>::new(stub, point).margin(MARGIN);
            let size = Widget::<u32>::measure(&anchor);
            assert_eq!(size, vec2(120.0, 90.0));
            anchor.place(Rectangle {
                pos: vec2(5.0, 5.0),
                size,
            });
            assert_eq!(pos.get(), vec2(15.0, 25.0), "{point:?}");
        }
    }

    #[test]
    fn a_new_child_is_anchored_in_the_same_area() {
        let (first, _) = Stub::new(SIZE.x, SIZE.y);
        let mut anchor = Anchor::<u32>::new(first, AnchorPoint::BottomRight).margin(MARGIN);
        place_in(WINDOW, &mut anchor);
        let (second, pos) = Stub::new(5.0, 6.0);
        anchor.set_child(second);
        assert_eq!(pos.get(), WINDOW - vec2(5.0, 6.0) - MARGIN);
        assert_eq!(anchor.rect.size, vec2(5.0, 6.0));
    }
}
