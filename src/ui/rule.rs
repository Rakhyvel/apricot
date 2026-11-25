use nalgebra_glm::{vec2, Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::{
        style::STYLE,
        widget::{MsgQueue, UpdateCx, Widget},
    },
};

pub struct Rule {
    color: Vec4,
    rect: Rectangle,
    axis: Axis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    Horizontal,
    Vertical,
}

impl Rule {
    pub fn horizontal(width: f32) -> Self {
        Self::new(vec2(width, 1.0), Axis::Horizontal)
    }

    pub fn vertical(height: f32) -> Self {
        Self::new(vec2(1.0, height), Axis::Vertical)
    }

    fn new(size: Vec2, axis: Axis) -> Self {
        Self {
            color: STYLE.border,
            rect: Rectangle {
                pos: Vec2::zeros(),
                size,
            },
            axis,
        }
    }

    pub fn thickness(mut self, thickness: f32) -> Self {
        match self.axis {
            Axis::Horizontal => self.rect.size.y = thickness,
            Axis::Vertical => self.rect.size.x = thickness,
        }
        self
    }

    pub fn color(mut self, color: Vec4) -> Self {
        self.color = color;
        self
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Rule {
    fn overlay_update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn render(&self, app: &App) {
        app.renderer.fill_rect(self.rect, self.color);
    }

    fn measure(&self) -> Vec2 {
        self.rect.size
    }

    fn place(&mut self, area: Rectangle) {
        self.rect.pos = area.pos;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_util::place_at;
    use nalgebra_glm::vec4;

    #[test]
    fn a_new_rule_is_one_pixel_thick_in_the_default_border_color() {
        let rule = Rule::horizontal(80.0);
        assert_eq!(Widget::<u32>::measure(&rule), vec2(80.0, 1.0));
        assert_eq!(rule.color, STYLE.border);
        assert_eq!(
            Widget::<u32>::measure(&Rule::vertical(40.0)),
            vec2(1.0, 40.0)
        );
    }

    #[test]
    fn a_horizontal_rule_is_as_wide_as_asked_and_as_tall_as_its_thickness() {
        let mut rule = Rule::horizontal(80.0).thickness(2.0);
        place_at(&mut rule, vec2(5.0, 6.0));
        assert_eq!(rule.rect, Rectangle::new(5.0, 6.0, 80.0, 2.0));
        assert_eq!(Widget::<u32>::measure(&rule), vec2(80.0, 2.0));
    }

    #[test]
    fn a_vertical_rule_is_as_tall_as_asked_and_as_wide_as_its_thickness() {
        let red = vec4(1.0, 0.0, 0.0, 1.0);
        let mut rule = Rule::vertical(40.0).thickness(3.0).color(red);
        place_at(&mut rule, vec2(5.0, 6.0));
        assert_eq!(rule.rect, Rectangle::new(5.0, 6.0, 3.0, 40.0));
        assert_eq!(Widget::<u32>::measure(&rule), vec2(3.0, 40.0));
        assert_eq!(rule.color, red);
    }
}
