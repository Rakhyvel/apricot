use std::{cell::Cell, f32::consts::PI, rc::Rc};

use nalgebra_glm::{vec2, vec4, Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::Input,
    render::{assets::FontId, RenderContext},
    ui::{
        msg::MsgQueue,
        style::Style,
        widget::{measure_text, with_font, Widget},
    },
};

const CLEAR: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.0);

/// A button with text
pub struct Button<Msg> {
    /// The rectangle defining the button's position and size
    rect: Rectangle,
    /// The text to be drawn for the button
    content: ButtonContent,
    icon_src: Option<Rc<Cell<Icon>>>,
    font: Option<FontId>,
    text_color: Vec4,
    inactive_text_color: Vec4,
    /// The background color of the button
    background_color: Vec4,
    inactive_background_color: Vec4,
    /// The background color of the button when hovered
    hovered_color: Vec4,
    hovered_text_color: Vec4,
    border: Option<(Vec4, f32)>,
    inactive_border: Option<(Vec4, f32)>,
    /// The message to send when the button is clicked (no message if None)
    on_click: Option<Msg>,
    /// Whether or not the button is active or nah
    active: bool,
    /// How to get the `active`
    active_src: Option<Rc<Cell<bool>>>,
    /// Whether the button is hovered or not
    hovered: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ButtonContent {
    Text(String),
    Icon(Icon), // TODO: An actual polygon mesh instead of these fixed icons
                // TODO: Image buttons
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    FastForward,
    SlowForward,
}

impl ButtonContent {
    pub fn draw(&self, rect: &Rectangle, color: Vec4, renderer: &RenderContext) {
        let center = rect.pos + rect.size * 0.5;
        let s = rect.size.x * 0.2;

        match self {
            ButtonContent::Text(str) => {
                let text_size = renderer.measure_text(str);
                let pos = (rect.pos + (rect.size - text_size) * 0.5).map(f32::floor);
                renderer.draw_text(pos, str, color);
            }
            ButtonContent::Icon(Icon::Play) => {
                renderer.fill_poly(center - vec2(2.5, 0.0), 3, 10.0, 0.0, color);
            }
            ButtonContent::Icon(Icon::Pause) => {
                let w = 6.0;
                let h = 9.0;
                renderer.fill_rect(
                    Rectangle::new(center.x - w * 1.2, center.y - h, w, 2.0 * h),
                    color,
                );
                renderer.fill_rect(
                    Rectangle::new(center.x + w * 0.2, center.y - h, w, 2.0 * h),
                    color,
                );
            }
            ButtonContent::Icon(Icon::FastForward) => {
                double_triangle(renderer, center, s, 0.0, color);
            }
            ButtonContent::Icon(Icon::SlowForward) => {
                double_triangle(renderer, center, s, PI, color);
            }
        }
    }
}

fn double_triangle(
    renderer: &RenderContext,
    center: Vec2,
    radius: f32,
    rotation: f32,
    color: Vec4,
) {
    let dir = vec2(rotation.cos(), rotation.sin());
    let back = dir * (radius * 0.25);
    for side in [-0.6, 0.6] {
        renderer.fill_poly(
            center + dir * (radius * side) - back,
            3,
            radius,
            rotation,
            color,
        );
    }
}

impl<Msg> Button<Msg> {
    /// Creates a textu button
    pub fn text(size: Vec2, label: impl Into<String>) -> Self {
        Self::with_content(size, ButtonContent::Text(label.into()))
    }

    pub fn fit(label: impl Into<String>, font: FontId, app: &App, pad: Vec2) -> Self {
        let label = label.into();
        let size = measure_text(&app.renderer, Some(font), &label) + pad * 2.0;
        let mut retval = Self::with_content(size, ButtonContent::Text(label));
        retval.font = Some(font);
        retval
    }

    pub fn icon(size: Vec2, icon: Icon) -> Self {
        Self::with_content(size, ButtonContent::Icon(icon))
    }

    pub fn icon_bound(size: Vec2, icon_src: Rc<Cell<Icon>>) -> Self {
        let mut retval = Self::with_content(size, ButtonContent::Icon(icon_src.get()));
        retval.icon_src = Some(icon_src);
        retval
    }

    fn with_content(size: Vec2, content: ButtonContent) -> Self {
        Self {
            rect: Rectangle {
                pos: vec2(0.0, 0.0),
                size,
            },
            content,
            icon_src: None,
            font: None,
            text_color: vec4(1.0, 1.0, 1.0, 1.0),
            inactive_text_color: vec4(1.0, 1.0, 1.0, 1.0),
            background_color: vec4(1.0, 0.0, 1.0, 1.0),
            inactive_background_color: vec4(1.0, 0.0, 1.0, 1.0),
            hovered_color: vec4(1.0, 0.0, 1.0, 1.0),
            hovered_text_color: vec4(1.0, 0.0, 1.0, 1.0),
            border: None,
            inactive_border: None,
            on_click: None,
            active: true,
            active_src: None,
            hovered: false,
        }
    }

    pub fn font(mut self, font: FontId) -> Self {
        self.font = Some(font);
        self
    }

    pub fn background_color(mut self, background_color: Vec4) -> Self {
        self.background_color = background_color;
        self
    }

    pub fn hovered_color(mut self, hovered_color: Vec4) -> Self {
        self.hovered_color = hovered_color;
        self
    }

    pub fn use_style(mut self, style: &Style) -> Self {
        self.text_color = style.text;
        self.inactive_text_color = style.text_disabled;
        self.background_color = style.surface;
        self.inactive_background_color = style.surface_deep;
        self.border = Some((style.border, 1.0));
        self.inactive_border = Some((style.border_subtle, 1.0));
        self.hovered_color = style.surface_hover;
        self.hovered_text_color = style.text;
        self
    }

    pub fn use_style_accented(mut self, style: &Style) -> Self {
        self.text_color = style.text;
        self.inactive_text_color = style.text_disabled;
        self.background_color = style.accent_surface;
        self.inactive_background_color = style.surface_deep;
        self.border = Some((style.accent, 1.0));
        self.inactive_border = Some((style.border_subtle, 1.0));
        self.hovered_color = style.accent_surface_hover;
        self.hovered_text_color = style.text;
        self
    }

    pub fn use_style_link(mut self, style: &Style) -> Self {
        self.text_color = style.accent;
        self.inactive_text_color = style.text_disabled;
        self.background_color = CLEAR;
        self.inactive_background_color = CLEAR;
        self.hovered_color = CLEAR;
        self.hovered_text_color = style.accent_bright;
        self.border = None;
        self.inactive_border = None;
        self
    }

    pub fn use_style_if(self, style: &Style, condition: bool) -> Self {
        if !condition {
            return self;
        }
        self.use_style(style)
    }

    pub fn use_style_accented_if(self, style: &Style, condition: bool) -> Self {
        if !condition {
            return self;
        }
        self.use_style_accented(style)
    }

    pub fn on_click(mut self, msg: Msg) -> Self {
        self.on_click = Some(msg);
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn bound_active(mut self, active_src: Rc<Cell<bool>>) -> Self {
        self.active_src = Some(active_src);
        self
    }

    fn colors(&self) -> (Vec4, Vec4, Option<(Vec4, f32)>) {
        if !self.active {
            (
                self.inactive_background_color,
                self.inactive_text_color,
                self.inactive_border,
            )
        } else if self.hovered {
            (self.hovered_color, self.hovered_text_color, self.border)
        } else {
            (self.background_color, self.text_color, self.border)
        }
    }
}

impl<Msg: Clone> Button<Msg> {
    fn handle(
        &mut self,
        input: &Input,
        over: &dyn Fn(&Rectangle) -> bool,
        msgq: &mut MsgQueue<Msg>,
    ) {
        if let Some(src) = &self.active_src {
            self.active = src.get();
        }
        if let Some(src) = &self.icon_src {
            self.content = ButtonContent::Icon(src.get());
        }

        self.hovered = over(&self.rect);

        if self.hovered && input.take_click() && self.active {
            if let Some(msg) = &self.on_click {
                msgq.push(msg.clone());
            }
        }
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Button<Msg> {
    fn update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>) {
        self.handle(&app.input, &|r| app.mouse_over(r), msgq);
    }

    fn render(&self, app: &App) {
        let r = &app.renderer;
        let (background_color, content_color, border) = self.colors();
        r.fill_rect(self.rect, background_color);
        if let Some((border_color, border_size)) = border {
            r.draw_rect(self.rect, border_size, border_color);
        }
        with_font(r, self.font, || {
            self.content.draw(&self.rect, content_color, r)
        });
    }

    fn size(&self) -> Vec2 {
        self.rect.size
    }

    fn layout(&mut self, pos: Vec2) {
        self.rect.pos = pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{
        style::STYLE,
        test_util::{click_at, hover_at, msgs, over},
    };

    fn button() -> Button<u32> {
        let mut b = Button::text(vec2(100.0, 30.0), "Go")
            .on_click(7)
            .use_style(&STYLE);
        b.layout(vec2(10.0, 10.0));
        b
    }

    fn press(b: &mut Button<u32>, input: &Input) -> Vec<u32> {
        let mut q = MsgQueue::new();
        b.handle(input, &over(input), &mut q);
        msgs(q)
    }

    #[test]
    fn clicking_it_sends_its_message_and_takes_the_click() {
        let mut b = button();
        let input = click_at(50.0, 20.0);
        assert_eq!(press(&mut b, &input), [7]);
        assert!(input.is_click_consumed());
    }

    #[test]
    fn clicking_somewhere_else_does_nothing() {
        let mut b = button();
        let input = click_at(150.0, 20.0);
        assert!(press(&mut b, &input).is_empty());
        assert!(!input.is_click_consumed());
        assert!(!b.hovered);
    }

    #[test]
    fn a_click_something_else_took_is_ignored() {
        let mut b = button();
        let input = click_at(50.0, 20.0);
        input.consume_click();
        assert!(press(&mut b, &input).is_empty());
    }

    #[test]
    fn an_inactive_button_swallows_the_click_without_sending() {
        let mut b = button().active(false);
        let input = click_at(50.0, 20.0);
        assert!(press(&mut b, &input).is_empty());
        assert!(input.is_click_consumed());
    }

    #[test]
    fn a_button_without_a_message_still_takes_the_click() {
        let mut b: Button<u32> = Button::text(vec2(100.0, 30.0), "Go");
        let input = click_at(5.0, 5.0);
        assert!(press(&mut b, &input).is_empty());
        assert!(input.is_click_consumed());
    }

    #[test]
    fn bound_active_follows_its_source() {
        let src = Rc::new(Cell::new(false));
        let mut b = button().bound_active(src.clone());
        assert!(press(&mut b, &click_at(50.0, 20.0)).is_empty());
        src.set(true);
        assert_eq!(press(&mut b, &click_at(50.0, 20.0)), [7]);
    }

    #[test]
    fn a_bound_icon_follows_its_source() {
        let src = Rc::new(Cell::new(Icon::Play));
        let mut b: Button<u32> = Button::icon_bound(vec2(30.0, 30.0), src.clone());
        assert_eq!(b.content, ButtonContent::Icon(Icon::Play));
        src.set(Icon::Pause);
        press(&mut b, &hover_at(500.0, 500.0));
        assert_eq!(b.content, ButtonContent::Icon(Icon::Pause));
    }

    #[test]
    fn colors_follow_hover_and_active() {
        let mut b = button();
        assert_eq!(
            b.colors(),
            (STYLE.surface, STYLE.text, Some((STYLE.border, 1.0)))
        );

        press(&mut b, &hover_at(50.0, 20.0));
        assert!(b.hovered);
        assert_eq!(b.colors().0, STYLE.surface_hover);

        let b = b.active(false);
        assert_eq!(
            b.colors(),
            (
                STYLE.surface_deep,
                STYLE.text_disabled,
                Some((STYLE.border_subtle, 1.0))
            )
        );
    }

    #[test]
    fn style_variants_set_their_own_colors() {
        let accented = button().use_style_accented(&STYLE);
        assert_eq!(accented.colors().0, STYLE.accent_surface);
        assert_eq!(accented.colors().2, Some((STYLE.accent, 1.0)));

        let link = button().use_style_link(&STYLE);
        assert_eq!(link.colors(), (CLEAR, STYLE.accent, None));

        let skipped = button().use_style_accented_if(&STYLE, false);
        assert_eq!(skipped.colors().0, STYLE.surface);
        let plain: Button<u32> = Button::text(vec2(1.0, 1.0), "").use_style_if(&STYLE, true);
        assert_eq!(plain.colors().0, STYLE.surface);
    }

    #[test]
    fn layout_moves_it_without_resizing_it() {
        let mut b = button();
        b.layout(vec2(40.0, 2.0));
        assert_eq!(b.rect, Rectangle::new(40.0, 2.0, 100.0, 30.0));
        assert_eq!(Widget::<u32>::size(&b), vec2(100.0, 30.0));
    }
}
