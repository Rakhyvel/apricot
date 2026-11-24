use nalgebra_glm::{vec2, Vec2};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::MouseButton,
    ui::{
        msg::MsgQueue,
        widget::{window_size, Widget},
    },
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
    child: Box<dyn Widget<Msg>>,
    anchor: AnchorPoint,
    margin: Vec2,
}

impl<Msg: Clone + 'static> Anchor<Msg> {
    pub fn new(child: impl Widget<Msg> + 'static, anchor: AnchorPoint) -> Self {
        let mut retval = Self {
            rect: Rectangle::default(),
            child: Box::new(child),
            anchor,
            margin: Vec2::zeros(),
        };
        retval.layout(retval.rect.pos);
        retval
    }

    pub fn margin(mut self, margin: Vec2) -> Self {
        self.margin = margin;
        self
    }

    pub fn set_child(&mut self, child: impl Widget<Msg> + 'static) {
        self.child = Box::new(child);
        self.layout(self.rect.pos);
    }

    /// Force layout to the correct anchored position immediately, without waiting for the next update().
    /// Call this after constructing or rebuilding an Anchor so the first render is in the right place.
    pub fn reposition(&mut self, app: &App) {
        self.place(window_size(app));
    }

    fn place(&mut self, window: Vec2) {
        self.rect.pos = self.anchor.place(window, self.child.size(), self.margin);
        self.child.layout(self.rect.pos);
        self.rect.size = self.child.size();
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Anchor<Msg> {
    fn overlay_update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>) {
        self.place(window_size(app));
        self.child.overlay_update(app, msgq);
    }

    fn update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>) {
        self.child.update(app, msgq);

        if app.input.mouse_clicked(MouseButton::Left) && app.mouse_over(&self.rect) {
            app.input.consume_click();
        }
    }

    fn render(&self, app: &App) {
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
    use crate::ui::test_util::Stub;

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
        anchor.place(WINDOW);
        assert_eq!(pos.get(), vec2(690.0, 530.0));
        assert_eq!(anchor.rect, Rectangle::new(690.0, 530.0, 100.0, 50.0));
        assert_eq!(Widget::<u32>::size(&anchor), SIZE);
    }

    #[test]
    fn a_parent_laying_it_out_does_not_move_it_off_its_anchor() {
        let (stub, pos) = Stub::new(SIZE.x, SIZE.y);
        let mut anchor = Anchor::<u32>::new(stub, AnchorPoint::Center);
        anchor.place(WINDOW);
        anchor.layout(vec2(3.0, 4.0));
        assert_eq!(pos.get(), vec2(350.0, 275.0));
    }

    #[test]
    fn a_new_child_is_put_where_the_old_one_was() {
        let (first, _) = Stub::new(SIZE.x, SIZE.y);
        let mut anchor = Anchor::<u32>::new(first, AnchorPoint::TopLeft).margin(MARGIN);
        anchor.place(WINDOW);
        let (second, pos) = Stub::new(5.0, 6.0);
        anchor.set_child(second);
        assert_eq!(pos.get(), MARGIN);
        assert_eq!(Widget::<u32>::size(&anchor), vec2(5.0, 6.0));
    }
}
