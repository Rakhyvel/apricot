use nalgebra_glm::{Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::widget::{MsgQueue, Widget},
};

pub struct Rule {
    color: Vec4,
    rect: Rectangle,
}

impl Rule {
    pub fn horizontal(color: Vec4, thickness: f32, width: f32) -> Self {
        Self {
            color,
            rect: Rectangle::new(0.0, 0.0, width, thickness),
        }
    }

    pub fn vertical(color: Vec4, thickness: f32, height: f32) -> Self {
        Self {
            color,
            rect: Rectangle::new(0.0, 0.0, thickness, height),
        }
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Rule {
    fn update(&mut self, _app: &App, _msgq: &mut MsgQueue<Msg>) {}

    fn render(&self, app: &App) {
        app.renderer.fill_rect(self.rect, self.color);
    }

    fn size(&self) -> Vec2 {
        self.rect.size
    }

    fn layout(&mut self, pos: Vec2) {
        self.rect.pos = pos;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nalgebra_glm::vec2;

    #[test]
    fn a_horizontal_rule_is_as_wide_as_asked_and_as_tall_as_its_thickness() {
        let mut rule = Rule::horizontal(Vec4::zeros(), 2.0, 80.0);
        Widget::<u32>::layout(&mut rule, vec2(5.0, 6.0));
        assert_eq!(rule.rect, Rectangle::new(5.0, 6.0, 80.0, 2.0));
        assert_eq!(Widget::<u32>::size(&rule), vec2(80.0, 2.0));
    }

    #[test]
    fn a_vertical_rule_is_as_tall_as_asked_and_as_wide_as_its_thickness() {
        let mut rule = Rule::vertical(Vec4::zeros(), 3.0, 40.0);
        Widget::<u32>::layout(&mut rule, vec2(5.0, 6.0));
        assert_eq!(rule.rect, Rectangle::new(5.0, 6.0, 3.0, 40.0));
        assert_eq!(Widget::<u32>::size(&rule), vec2(3.0, 40.0));
    }
}
