use nalgebra_glm::Vec2;

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    input::MouseButton,
    render::{assets::FontId, text::Font, RenderContext},
    ui::{
        icon::{draw_icon, Icon},
        pointer::Pointer,
        style::{Border, Look, Style, STYLE},
        widget::{with_font, MsgQueue, UpdateCx, Widget},
    },
};

const TEXT_PAD: Vec2 = Vec2::new(6.0, 6.0);

pub struct Dropdown<Msg> {
    rect: Rectangle,
    label: String,
    options: Vec<(String, Msg)>,
    open: bool,
    selected: Option<usize>,
    is_hovered: bool,
    hovered_option: Option<usize>,
    font_id: FontId,
    row_h: f32,
    normal: Look,
    hovered: Look,
}

impl<Msg: Clone + 'static> Dropdown<Msg> {
    pub fn new(
        label: impl Into<String>,
        width: f32,
        options: Vec<(impl Into<String>, Msg)>,
        font: FontId,
        renderer: &RenderContext,
    ) -> Self {
        let options = options.into_iter().map(|(s, m)| (s.into(), m)).collect();
        Self::measured(
            label.into(),
            width,
            options,
            font,
            &renderer.get_font_from_id(font),
        )
    }

    fn measured(
        label: String,
        width: f32,
        options: Vec<(String, Msg)>,
        font_id: FontId,
        font: &Font,
    ) -> Self {
        let row_h = row_height(font);
        let (normal, hovered) = looks(&STYLE);
        Self {
            rect: Rectangle::new(0.0, 0.0, width, row_h),
            label,
            options,
            open: false,
            selected: None,
            is_hovered: false,
            hovered_option: None,
            font_id,
            row_h,
            normal,
            hovered,
        }
    }

    pub fn selected(mut self, idx: Option<usize>) -> Self {
        self.selected = idx;
        self
    }

    pub fn use_style(mut self, style: &Style) -> Self {
        (self.normal, self.hovered) = looks(style);
        self
    }

    fn header_look(&self) -> Look {
        if self.is_hovered && !self.open {
            self.hovered
        } else {
            self.normal
        }
    }

    fn header_rect(&self) -> Rectangle {
        self.rect
    }

    fn option_rect(&self, i: usize) -> Rectangle {
        Rectangle::new(
            self.rect.pos.x,
            self.rect.pos.y + self.row_h * (i + 1) as f32,
            self.rect.size.x,
            self.row_h,
        )
    }

    fn arrow_rect(&self) -> Rectangle {
        Rectangle::new(
            self.rect.pos.x + self.rect.size.x - self.row_h,
            self.rect.pos.y,
            self.row_h,
            self.row_h,
        )
    }

    fn menu_rect(&self) -> Rectangle {
        Rectangle::new(
            self.rect.pos.x,
            self.rect.pos.y + self.row_h,
            self.rect.size.x,
            self.row_h * self.options.len() as f32,
        )
    }

    fn shown_label(&self) -> &str {
        self.selected
            .and_then(|i| self.options.get(i))
            .map_or(&self.label, |(s, _)| s)
    }

    fn option_under(&self, pointer: Pointer) -> Option<usize> {
        (0..self.options.len()).find(|&i| pointer.over(&self.option_rect(i)))
    }

    fn handle_overlay(&mut self, pointer: Pointer, msgq: &mut MsgQueue<Msg>) {
        let input = pointer.input();
        self.hovered_option = self.open.then(|| self.option_under(pointer)).flatten();
        if !self.open || !input.mouse_clicked(MouseButton::Left) || input.is_click_consumed() {
            return;
        }
        if let Some(i) = self.hovered_option {
            self.selected = Some(i);
            msgq.push(self.options[i].1.clone());
        }
        if pointer.over(&self.menu_rect()) || pointer.over(&self.header_rect()) {
            input.consume_click();
        }
        self.open = false;
    }

    fn handle(&mut self, pointer: Pointer) {
        self.is_hovered = pointer.over(&self.header_rect());
        if self.is_hovered && pointer.input().take_click() {
            self.open = !self.open;
        }
    }
}

fn row_height(font: &Font) -> f32 {
    font.height() + TEXT_PAD.y * 2.0
}

fn looks(style: &Style) -> (Look, Look) {
    let border = Some(Border::new(style.border, 1.0));
    let normal = Look {
        fill: style.surface,
        text: style.text,
        border,
    };
    let hovered = Look {
        fill: style.surface_hover,
        text: style.text,
        border,
    };
    (normal, hovered)
}

impl<Msg: Clone + 'static> Widget<Msg> for Dropdown<Msg> {
    fn overlay_update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        self.handle_overlay(cx.pointer(), msgq);
    }

    fn update(&mut self, cx: &UpdateCx, _msgq: &mut MsgQueue<Msg>) {
        self.handle(cx.pointer());
    }

    fn render(&self, app: &App) {
        let r = &app.renderer;
        let header = self.header_rect();

        let look = self.header_look();
        look.draw_box(r, header);

        let arrow = if self.open {
            Icon::ChevronUp
        } else {
            Icon::ChevronDown
        };
        draw_icon(r, arrow, &self.arrow_rect(), look.text);

        with_font(r, Some(self.font_id), || {
            r.draw_text(header.pos + TEXT_PAD, self.shown_label(), look.text);
            if !self.open {
                return;
            }
            r.with_draw_layer(10, || {
                for (i, (label, _)) in self.options.iter().enumerate() {
                    let option_rect = self.option_rect(i);
                    let look = if self.hovered_option == Some(i) || self.selected == Some(i) {
                        self.hovered
                    } else {
                        self.normal
                    };
                    look.draw_box(r, option_rect);
                    r.draw_text(option_rect.pos + TEXT_PAD, label, look.text);
                }
            });
        });
    }

    fn measure(&self) -> Vec2 {
        // Only report header height to layout, dropdown overlaps when open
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
    use crate::{
        registry::Handle,
        render::text::{test_font, test_font_with_height},
        ui::test_util::{click_at, hover_at, msgs, pointer},
    };
    use nalgebra_glm::vec2;

    const ROW: f32 = 36.0;

    fn dropdown() -> Dropdown<u32> {
        let options = [("a", 10), ("b", 20), ("c", 30)]
            .map(|(s, m)| (s.to_string(), m))
            .to_vec();
        let font = test_font_with_height(Handle::for_tests(0), 24);
        let mut d = Dropdown::measured(
            "Pick".to_string(),
            100.0,
            options,
            Handle::for_tests(1),
            &font,
        );
        place_at(&mut d, vec2(0.0, 0.0));
        d
    }

    fn click(d: &mut Dropdown<u32>, x: f32, y: f32) -> (Vec<u32>, bool) {
        let input = click_at(x, y);
        let mut q = MsgQueue::new();
        d.handle_overlay(pointer(&input), &mut q);
        d.handle(pointer(&input));
        (msgs(q), input.is_click_consumed())
    }

    #[test]
    fn rows_are_one_line_of_the_font_with_padding_above_and_below() {
        assert_eq!(row_height(&test_font(Handle::for_tests(0))), 28.0);
        assert_eq!(
            row_height(&test_font_with_height(Handle::for_tests(0), 24)),
            ROW
        );
    }

    #[test]
    fn it_keeps_the_font_it_was_made_with() {
        assert_eq!(dropdown().font_id, Handle::for_tests(1));
    }

    #[test]
    fn it_only_reports_the_header_to_layout() {
        let d = dropdown();
        assert_eq!(Widget::<u32>::measure(&d), vec2(100.0, ROW));
    }

    #[test]
    fn options_stack_under_the_header() {
        let mut d = dropdown();
        place_at(&mut d, vec2(5.0, 50.0));
        assert_eq!(d.option_rect(0), Rectangle::new(5.0, 86.0, 100.0, ROW));
        assert_eq!(d.option_rect(2), Rectangle::new(5.0, 158.0, 100.0, ROW));
        assert_eq!(d.menu_rect(), Rectangle::new(5.0, 86.0, 100.0, ROW * 3.0));
    }

    #[test]
    fn the_arrow_sits_in_a_square_at_the_right_end_of_the_header() {
        let mut d = dropdown();
        place_at(&mut d, vec2(5.0, 50.0));
        assert_eq!(d.arrow_rect(), Rectangle::new(69.0, 50.0, ROW, ROW));
    }

    #[test]
    fn clicking_the_header_opens_it_and_takes_the_click() {
        let mut d = dropdown();
        assert_eq!(click(&mut d, 10.0, 10.0), (vec![], true));
        assert!(d.open);
    }

    #[test]
    fn clicking_the_header_again_closes_it() {
        let mut d = dropdown();
        click(&mut d, 10.0, 10.0);
        assert_eq!(click(&mut d, 10.0, 10.0), (vec![], true));
        assert!(!d.open);
    }

    #[test]
    fn picking_an_option_selects_it_sends_its_message_and_closes() {
        let mut d = dropdown();
        click(&mut d, 10.0, 10.0);
        assert_eq!(click(&mut d, 10.0, ROW * 2.5), (vec![20], true));
        assert!(!d.open);
        assert_eq!(d.selected, Some(1));
        assert_eq!(d.shown_label(), "b");
    }

    #[test]
    fn clicking_elsewhere_closes_it_and_lets_the_click_through() {
        let mut d = dropdown();
        click(&mut d, 10.0, 10.0);
        assert_eq!(click(&mut d, 300.0, 300.0), (vec![], false));
        assert!(!d.open);
        assert_eq!(d.selected, None);
    }

    #[test]
    fn options_ignore_clicks_while_closed() {
        let mut d = dropdown();
        assert_eq!(click(&mut d, 10.0, ROW * 1.5), (vec![], false));
        assert_eq!(d.selected, None);
    }

    #[test]
    fn a_click_something_else_took_leaves_it_alone() {
        let mut d = dropdown();
        click(&mut d, 10.0, 10.0);
        let input = click_at(10.0, ROW * 1.5);
        input.consume_click();
        let mut q = MsgQueue::new();
        d.handle_overlay(pointer(&input), &mut q);
        d.handle(pointer(&input));
        assert!(msgs(q).is_empty());
        assert!(d.open);
    }

    #[test]
    fn the_header_lights_up_on_hover_only_while_closed() {
        let mut d = dropdown();
        assert_eq!(d.normal.fill, STYLE.surface);
        assert_eq!(d.header_look(), d.normal);
        let input = hover_at(10.0, 10.0);
        d.handle(pointer(&input));
        assert_eq!(d.header_look(), d.hovered);
        assert_eq!(d.hovered.fill, STYLE.surface_hover);
        click(&mut d, 10.0, 10.0);
        assert_eq!(d.header_look(), d.normal);
    }

    #[test]
    fn only_an_open_menu_has_a_hovered_option_and_a_captured_pointer_has_none() {
        let mut d = dropdown();
        let mut q = MsgQueue::new();
        let input = hover_at(10.0, ROW * 2.5);
        d.handle_overlay(pointer(&input), &mut q);
        assert_eq!(d.hovered_option, None);

        click(&mut d, 10.0, 10.0);
        d.handle_overlay(pointer(&input), &mut q);
        assert_eq!(d.hovered_option, Some(1));

        input.capture_pointer();
        d.handle_overlay(pointer(&input), &mut q);
        assert_eq!(d.hovered_option, None);
        assert!(msgs(q).is_empty());
    }

    #[test]
    fn the_label_shows_until_something_is_selected() {
        let d = dropdown();
        assert_eq!(d.shown_label(), "Pick");
        assert_eq!(dropdown().selected(Some(2)).shown_label(), "c");
        assert_eq!(dropdown().selected(Some(9)).shown_label(), "Pick");
    }
}
