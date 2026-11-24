use nalgebra_glm::{vec2, Vec2};

use crate::{
    app::App,
    render::{assets::FontId, RenderContext},
    ui::msg::MsgQueue,
};

pub trait Widget<Msg: Clone + 'static> {
    /// Runs before update(). Overlay widgets (e.g. open dropdowns) use this to claim clicks
    /// before siblings process them. Default is a no-op.
    fn overlay_update(&mut self, _app: &App, _msgq: &mut MsgQueue<Msg>) {}

    /// Updates the Widget's internal state, and collects any messages into the queue
    fn update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>);

    /// Renders the widget to the screen
    fn render(&self, app: &App);

    /// Returns the on-screen size of the widget
    fn size(&self) -> Vec2;

    /// Updates the position of the widget relative to its parent
    fn layout(&mut self, pos: Vec2);
}

impl<Msg: Clone + 'static, W: Widget<Msg> + ?Sized> Widget<Msg> for Box<W> {
    fn overlay_update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>) {
        self.as_mut().overlay_update(app, msgq);
    }

    fn update(&mut self, app: &App, msgq: &mut MsgQueue<Msg>) {
        self.as_mut().update(app, msgq);
    }

    fn render(&self, app: &App) {
        self.as_ref().render(app);
    }

    fn size(&self) -> Vec2 {
        self.as_ref().size()
    }

    fn layout(&mut self, pos: Vec2) {
        self.as_mut().layout(pos);
    }
}

pub fn recv_msgs<Msg: Clone + 'static>(app: &App, widget: &mut impl Widget<Msg>) -> MsgQueue<Msg> {
    let mut msgq = MsgQueue::new();
    widget.overlay_update(app, &mut msgq);
    widget.update(app, &mut msgq);
    msgq
}

pub(crate) fn window_size(app: &App) -> Vec2 {
    vec2(app.window_size.x as f32, app.window_size.y as f32)
}

pub(crate) fn measure_text(renderer: &RenderContext, font: Option<FontId>, text: &str) -> Vec2 {
    match font {
        Some(id) => renderer.get_font_from_id(id).measure(text),
        None => renderer.measure_text(text),
    }
}

pub(crate) fn with_font(renderer: &RenderContext, font: Option<FontId>, draw: impl FnOnce()) {
    let Some(font) = font else {
        return draw();
    };
    let old = renderer.get_current_font_id();
    renderer.set_font(font);
    draw();
    renderer.set_font(old);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_util::Stub;

    #[test]
    fn a_boxed_widget_passes_layout_and_size_through() {
        let (stub, pos) = Stub::new(30.0, 10.0);
        let mut boxed: Box<dyn Widget<u32>> = Box::new(stub);
        boxed.layout(vec2(4.0, 5.0));
        assert_eq!(pos.get(), vec2(4.0, 5.0));
        assert_eq!(Widget::<u32>::size(&boxed), vec2(30.0, 10.0));
    }
}
