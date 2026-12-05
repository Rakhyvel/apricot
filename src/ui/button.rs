use nalgebra_glm::{vec2, Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    render::{assets::FontId, text::Font, RenderContext},
    ui::{
        bind::Bound,
        icon::{draw_icon, Icon},
        pointer::Press,
        style::{Border, Look, Style, CLEAR, STYLE},
        widget::{MsgQueue, UpdateCx, Widget},
    },
};

/// A button with text
pub struct Button<Msg> {
    /// The rectangle defining the button's position and size
    rect: Rectangle,
    /// The text to be drawn for the button
    content: ButtonContent,
    font: Option<FontId>,
    look: Bound<ButtonLook>,
    press: Press<Msg>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonLook {
    pub normal: Look,
    pub hovered: Look,
    pub inactive: Look,
}

impl ButtonLook {
    pub fn normal(style: &Style) -> Self {
        let border = Some(Border::new(style.border, 1.0));
        Self {
            normal: Look {
                fill: style.surface,
                text: style.text,
                border,
            },
            hovered: Look {
                fill: style.surface_hover,
                text: style.text,
                border,
            },
            inactive: Self::inactive(style),
        }
    }

    pub fn accented(style: &Style) -> Self {
        let border = Some(Border::new(style.accent, 1.0));
        Self {
            normal: Look {
                fill: style.accent_surface,
                text: style.text,
                border,
            },
            hovered: Look {
                fill: style.accent_surface_hover,
                text: style.text,
                border,
            },
            inactive: Self::inactive(style),
        }
    }

    pub fn link(style: &Style) -> Self {
        let text = |text| Look {
            fill: CLEAR,
            text,
            border: None,
        };
        Self {
            normal: text(style.accent),
            hovered: text(style.accent_bright),
            inactive: text(style.text_disabled),
        }
    }

    fn inactive(style: &Style) -> Look {
        Look {
            fill: style.surface_deep,
            text: style.text_disabled,
            border: Some(Border::new(style.border_subtle, 1.0)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum ButtonContent {
    Text(String),
    Icon(Bound<Icon>), // TODO: An actual polygon mesh instead of these fixed icons
                       // TODO: Image buttons
}

impl ButtonContent {
    fn draw(&self, rect: &Rectangle, font: FontId, color: Vec4, renderer: &RenderContext) {
        match self {
            ButtonContent::Text(str) => {
                let text_size = renderer.measure_text_in(font, str);
                let pos = (rect.pos + (rect.size - text_size) * 0.5).map(f32::floor);
                renderer.draw_text_in(font, pos, str, color);
            }
            ButtonContent::Icon(icon) => draw_icon(renderer, icon.get(), rect, color),
        }
    }
}

impl<Msg> Button<Msg> {
    /// Creates a textu button
    pub fn text(size: Vec2, label: impl Into<String>) -> Self {
        Self::with_content(size, ButtonContent::Text(label.into()))
    }

    pub fn fit(
        label: impl Into<String>,
        font: FontId,
        renderer: &RenderContext,
        pad: Vec2,
    ) -> Self {
        Self::fit_measured(label.into(), font, &renderer.get_font_from_id(font), pad)
    }

    fn fit_measured(label: String, font_id: FontId, font: &Font, pad: Vec2) -> Self {
        let size = font.measure(&label) + pad * 2.0;
        Self::with_content(size, ButtonContent::Text(label)).font(font_id)
    }

    pub fn icon(size: Vec2, icon: impl Into<Bound<Icon>>) -> Self {
        Self::with_content(size, ButtonContent::Icon(icon.into()))
    }

    fn with_content(size: Vec2, content: ButtonContent) -> Self {
        Self {
            rect: Rectangle {
                pos: vec2(0.0, 0.0),
                size,
            },
            content,
            font: None,
            look: Bound::Fixed(ButtonLook::normal(&STYLE)),
            press: Press::new(),
        }
    }

    pub fn font(mut self, font: FontId) -> Self {
        self.font = Some(font);
        self
    }

    pub fn on_click(mut self, msg: Msg) -> Self {
        self.press.msg = Some(msg);
        self
    }

    pub fn active(mut self, active: impl Into<Bound<bool>>) -> Self {
        self.press.active = active.into();
        self
    }

    pub fn look(mut self, look: impl Into<Bound<ButtonLook>>) -> Self {
        self.look = look.into();
        self
    }

    fn current_look(&self) -> Look {
        let look = self.look.get();
        if !self.press.active.get() {
            look.inactive
        } else if self.press.hovered {
            look.hovered
        } else {
            look.normal
        }
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Button<Msg> {
    fn overlay_update(&mut self, _cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {}

    fn update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        self.press.handle(&self.rect, cx.pointer(), msgq);
    }

    fn render(&self, app: &App) {
        let r = &app.renderer;
        let look = self.current_look();
        look.draw_box(r, self.rect);
        let font = self.font.unwrap_or_else(|| r.get_current_font_id());
        self.content.draw(&self.rect, font, look.text, r);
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
    use std::{cell::Cell, rc::Rc};

    use super::*;
    use crate::ui::test_util::place_at;
    use crate::{
        input::Input,
        registry::Handle,
        render::text::{test_font, test_font_with_height},
        ui::test_util::{click_at, hover_at, msgs, pointer},
    };

    fn button() -> Button<u32> {
        let mut b = Button::text(vec2(100.0, 30.0), "Go").on_click(7);
        place_at(&mut b, vec2(10.0, 10.0));
        b
    }

    fn press(b: &mut Button<u32>, input: &Input) -> Vec<u32> {
        let mut q = MsgQueue::new();
        b.press.handle(&b.rect, pointer(input), &mut q);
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
        assert!(!b.press.hovered);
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
    fn a_bound_active_follows_its_source() {
        let src = Rc::new(Cell::new(false));
        let mut b = button().active(src.clone());
        assert!(press(&mut b, &click_at(50.0, 20.0)).is_empty());
        assert_eq!(b.current_look(), ButtonLook::normal(&STYLE).inactive);
        src.set(true);
        assert_eq!(press(&mut b, &click_at(50.0, 20.0)), [7]);
    }

    #[test]
    fn a_bound_icon_follows_its_source() {
        let src = Rc::new(Cell::new(Icon::Play));
        let b: Button<u32> = Button::icon(vec2(30.0, 30.0), src.clone());
        let icon = |b: &Button<u32>| match &b.content {
            ButtonContent::Icon(icon) => icon.get(),
            ButtonContent::Text(_) => panic!("not an icon"),
        };
        assert_eq!(icon(&b), Icon::Play);
        src.set(Icon::Pause);
        assert_eq!(icon(&b), Icon::Pause);
        let fixed: Button<u32> = Button::icon(vec2(30.0, 30.0), Icon::FastForward);
        assert_eq!(icon(&fixed), Icon::FastForward);
    }

    #[test]
    fn a_fitted_button_is_its_label_plus_the_padding_on_both_sides() {
        let font = test_font(Handle::for_tests(0));
        let b: Button<u32> =
            Button::fit_measured("Go".into(), Handle::for_tests(1), &font, vec2(12.0, 6.0));
        assert_eq!(Widget::<u32>::measure(&b), vec2(44.0, 28.0));
        assert_eq!(b.font, Some(Handle::for_tests(1)));
        assert_eq!(b.content, ButtonContent::Text("Go".into()));
        let tall = test_font_with_height(Handle::for_tests(0), 24);
        let b: Button<u32> =
            Button::fit_measured("Go".into(), Handle::for_tests(1), &tall, Vec2::zeros());
        assert_eq!(Widget::<u32>::measure(&b), vec2(20.0, 24.0));
    }

    #[test]
    fn a_new_button_starts_from_the_default_style() {
        assert_eq!(button().look, Bound::Fixed(ButtonLook::normal(&STYLE)));
    }

    #[test]
    fn its_look_follows_hover_and_active() {
        let mut b = button();
        assert_eq!(
            b.current_look(),
            Look {
                fill: STYLE.surface,
                text: STYLE.text,
                border: Some(Border::new(STYLE.border, 1.0)),
            }
        );

        press(&mut b, &hover_at(50.0, 20.0));
        assert!(b.press.hovered);
        assert_eq!(b.current_look().fill, STYLE.surface_hover);

        let b = b.active(false);
        assert_eq!(
            b.current_look(),
            Look {
                fill: STYLE.surface_deep,
                text: STYLE.text_disabled,
                border: Some(Border::new(STYLE.border_subtle, 1.0)),
            }
        );
    }

    #[test]
    fn each_look_builds_its_states_from_the_style() {
        let accented = ButtonLook::accented(&STYLE);
        assert_eq!(accented.normal.fill, STYLE.accent_surface);
        assert_eq!(accented.hovered.fill, STYLE.accent_surface_hover);
        assert_eq!(accented.normal.border, Some(Border::new(STYLE.accent, 1.0)));
        assert_eq!(accented.inactive, ButtonLook::normal(&STYLE).inactive);

        let link = ButtonLook::link(&STYLE);
        assert_eq!(
            link.normal,
            Look {
                fill: CLEAR,
                text: STYLE.accent,
                border: None,
            }
        );
        assert_eq!(link.hovered.text, STYLE.accent_bright);
        assert_eq!(link.inactive.text, STYLE.text_disabled);
        assert_eq!(link.inactive.border, None);

        let b = button().look(link);
        assert_eq!(b.current_look(), link.normal);
    }

    #[test]
    fn placing_moves_it_without_resizing_it() {
        let mut b = button();
        place_at(&mut b, vec2(40.0, 2.0));
        assert_eq!(b.rect, Rectangle::new(40.0, 2.0, 100.0, 30.0));
        assert_eq!(Widget::<u32>::measure(&b), vec2(100.0, 30.0));
    }
}
