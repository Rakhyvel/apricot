use nalgebra_glm::Vec2;

use crate::{
    app::App,
    ui::widget::{handle, place_in, window_size, MsgQueue, UpdateCx, Widget},
};

pub struct Layers<Msg> {
    layers: Vec<Box<dyn Widget<Msg>>>,
}

impl<Msg: Clone + 'static> Layers<Msg> {
    pub fn new() -> Self {
        Self { layers: Vec::new() }
    }

    pub fn layer(mut self, layer: impl Widget<Msg> + 'static) -> Self {
        self.layers.push(Box::new(layer));
        self
    }

    pub fn update(&mut self, app: &App) -> MsgQueue<Msg> {
        self.dispatch(&UpdateCx::new(app))
    }

    pub fn layout(&mut self, app: &App) {
        self.place_in(window_size(app));
    }

    pub fn render(&self, app: &App) {
        for layer in &self.layers {
            layer.render(app);
        }
    }

    pub(crate) fn dispatch(&mut self, cx: &UpdateCx) -> MsgQueue<Msg> {
        let mut msgq = MsgQueue::new();
        for layer in self.layers.iter_mut().rev() {
            handle(cx, layer, &mut msgq);
        }
        self.place_in(cx.window);
        msgq
    }

    fn place_in(&mut self, window: Vec2) {
        for layer in &mut self.layers {
            place_in(window, layer);
        }
    }
}

impl<Msg: Clone + 'static> Default for Layers<Msg> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        geometry::rectangle::Rectangle,
        ui::{
            test_util::{click_at, cx, log, taken, Probe, Stub},
            Anchor, AnchorPoint, Modal,
        },
    };
    use nalgebra_glm::vec2;

    const EVERYWHERE: Rectangle = Rectangle {
        pos: Vec2::new(0.0, 0.0),
        size: Vec2::new(800.0, 600.0),
    };

    #[test]
    fn the_top_layer_gets_the_input_first_and_runs_its_overlays_before_the_next_layer() {
        let log = log();
        let mut layers = Layers::<u32>::new()
            .layer(Probe::new("bottom", EVERYWHERE, &log))
            .layer(Probe::new("top", EVERYWHERE, &log));
        dispatch_click(&mut layers);
        assert_eq!(
            taken(&log),
            [
                "overlay top",
                "update top",
                "hover top",
                "click top",
                "overlay bottom",
                "update bottom",
                "hover bottom",
            ]
        );
    }

    #[test]
    fn a_shown_modal_on_top_hides_the_pointer_from_every_layer_under_it() {
        let log = log();
        let mut layers = Layers::<u32>::new()
            .layer(Probe::new("bottom", EVERYWHERE, &log))
            .layer(Modal::new(Probe::new("inside", EVERYWHERE, &log)).shown(true));
        dispatch_click(&mut layers);
        assert_eq!(
            taken(&log),
            [
                "overlay inside",
                "update inside",
                "hover inside",
                "click inside",
                "overlay bottom",
                "update bottom",
            ]
        );
    }

    #[test]
    fn every_layer_is_placed_in_the_window_after_the_input() {
        let (low, low_pos) = Stub::new(10.0, 10.0);
        let (high, high_pos) = Stub::new(10.0, 10.0);
        let mut layers = Layers::<u32>::new()
            .layer(Anchor::new(low, AnchorPoint::BottomRight))
            .layer(Anchor::new(high, AnchorPoint::TopRight));
        dispatch_click(&mut layers);
        assert_eq!(low_pos.get(), vec2(790.0, 590.0));
        assert_eq!(high_pos.get(), vec2(790.0, 0.0));
    }

    fn dispatch_click(layers: &mut Layers<u32>) {
        let input = click_at(10.0, 10.0);
        layers.dispatch(&cx(&input));
    }
}
