use nalgebra_glm::{Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    render::assets::MeshId,
    ui::widget::{MsgQueue, UpdateCx, Widget},
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Outline {
    Mesh(MeshId),
    Poly(u32),
}

pub struct Shape {
    rect: Rectangle,
    outline: Outline,
    rotation: f32,
    color: Vec4,
    radius: f32,
}

impl Shape {
    pub fn new(size: Vec2, mesh: MeshId, color: Vec4) -> Self {
        Self::with_outline(size, Outline::Mesh(mesh), color)
    }

    pub fn poly(size: Vec2, sides: u32, color: Vec4) -> Self {
        Self::with_outline(size, Outline::Poly(sides), color)
    }

    fn with_outline(size: Vec2, outline: Outline, color: Vec4) -> Self {
        Self {
            rect: Rectangle {
                pos: Vec2::zeros(),
                size,
            },
            outline,
            rotation: 0.0,
            color,
            radius: size.min() * 0.5,
        }
    }

    pub fn rotation(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    fn center(&self) -> Vec2 {
        self.rect.pos + self.rect.size * 0.5
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Shape {
    fn overlay_update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn render(&self, app: &App) {
        let r = &app.renderer;
        match self.outline {
            Outline::Mesh(mesh) => {
                r.fill_mesh(mesh, self.center(), self.radius, self.rotation, self.color)
            }
            Outline::Poly(sides) => {
                r.fill_poly(self.center(), sides, self.radius, self.rotation, self.color)
            }
        }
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
    use crate::registry::Handle;
    use crate::ui::test_util::place_at;
    use nalgebra_glm::{vec2, vec4};

    #[test]
    fn it_is_drawn_around_the_middle_of_its_box() {
        let mut s = Shape::poly(vec2(40.0, 20.0), 6, vec4(1.0, 1.0, 1.0, 1.0)).radius(8.0);
        place_at(&mut s, vec2(100.0, 50.0));
        assert_eq!(s.center(), vec2(120.0, 60.0));
        assert_eq!(Widget::<u32>::measure(&s), vec2(40.0, 20.0));
        assert_eq!(s.outline, Outline::Poly(6));
        assert_eq!(s.radius, 8.0);
    }

    #[test]
    fn it_fills_its_box_unrotated_unless_told_otherwise() {
        let s = Shape::poly(vec2(40.0, 20.0), 3, vec4(1.0, 1.0, 1.0, 1.0));
        assert_eq!(s.radius, 10.0);
        assert_eq!(s.rotation, 0.0);
    }

    #[test]
    fn a_mesh_shape_keeps_its_mesh() {
        let mesh = Handle::for_tests(3);
        let s = Shape::new(vec2(1.0, 1.0), mesh, vec4(0.0, 0.0, 0.0, 1.0)).rotation(0.5);
        assert_eq!(s.outline, Outline::Mesh(mesh));
        assert_eq!(s.rotation, 0.5);
    }
}
