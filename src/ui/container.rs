use nalgebra_glm::{vec2, Vec2, Vec4};

use crate::{
    app::App,
    geometry::rectangle::Rectangle,
    ui::{
        style::Border,
        widget::{MsgQueue, UpdateCx, Widget},
    },
};

/// How widgets are stacked
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Vertical,
    Horizontal,
}

/// How widgets are position on the flow-axis
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// pack at beginning, padding between children
    Start,
    /// pack together, centered in the available space
    Center,
    /// pack at end, padding between children
    End,
}

/// How widgets are position on the flow-axis
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    /// pack at beginning, padding between children
    Start,
    /// pack together, centered in the available space
    Center,
    /// pack at end, padding between children
    End,
    /// distribute leftover evenly, including the ends
    SpaceAround,
    /// distribute leftover evenly, flush to both ends
    SpaceBetween,
}

pub struct Container<Msg> {
    rect: Rectangle,
    children: Vec<Box<dyn Widget<Msg>>>,
    flow: Flow,
    /// Alignment on the main axis
    justify: Justify,
    /// Alignment on the perpendicular axis
    cross_align: Align,
    width: Extent,
    height: Extent,
    min_size: Vec2,
    padding: Vec2,
    gap: f32,
    background: Option<Vec4>,
    border: Option<Border>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Extent {
    Fit,
    Fixed(f32),
}

impl Extent {
    fn fixed(self) -> Option<f32> {
        match self {
            Extent::Fit => None,
            Extent::Fixed(size) => Some(size),
        }
    }

    fn resolve(self, content: f32, min: f32) -> f32 {
        match self {
            Extent::Fit => content.max(min),
            Extent::Fixed(size) => size,
        }
    }
}

impl<Msg: Clone + 'static> Container<Msg> {
    pub fn new(children: Vec<Box<dyn Widget<Msg>>>) -> Self {
        let mut retval = Self {
            rect: Rectangle::default(),
            children,
            flow: Flow::Vertical,
            justify: Justify::Start,
            cross_align: Align::Start,
            width: Extent::Fit,
            height: Extent::Fit,
            min_size: Vec2::zeros(),
            padding: vec2(8.0, 8.0),
            gap: 8.0,
            background: None,
            border: None,
        };
        retval.layout(retval.rect.pos);
        retval
    }

    pub fn flow(mut self, flow: Flow) -> Self {
        self.flow = flow;
        self.layout(self.rect.pos);
        self
    }

    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self.layout(self.rect.pos);
        self
    }

    pub fn cross_align(mut self, cross_align: Align) -> Self {
        self.cross_align = cross_align;
        self.layout(self.rect.pos);
        self
    }

    pub fn fixed_size(mut self, size: Vec2) -> Self {
        self.width = Extent::Fixed(size.x);
        self.height = Extent::Fixed(size.y);
        self.layout(self.rect.pos);
        self
    }

    pub fn fixed_width(mut self, width: f32) -> Self {
        self.width = Extent::Fixed(width);
        self.layout(self.rect.pos);
        self
    }

    pub fn fixed_height(mut self, height: f32) -> Self {
        self.height = Extent::Fixed(height);
        self.layout(self.rect.pos);
        self
    }

    pub fn min_size(mut self, min: Vec2) -> Self {
        self.min_size = min;
        self.layout(self.rect.pos);
        self
    }

    pub fn padding(mut self, padding: Vec2) -> Self {
        self.padding = padding;
        self.layout(self.rect.pos);
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self.layout(self.rect.pos);
        self
    }

    pub fn background_color(mut self, color: Vec4) -> Self {
        self.background = Some(color);
        self
    }

    pub fn border(mut self, color: Vec4, width: f32) -> Self {
        self.border = Some(Border::new(color, width));
        self
    }

    pub fn push(&mut self, child: impl Widget<Msg> + 'static) {
        self.children.push(Box::new(child));
        self.layout(self.rect.pos);
    }
}

#[macro_export]
macro_rules! container {
    ($($widget:expr),* $(,)?) => {
        $crate::ui::Container::new(vec![
            $(Box::new($widget) as Box<dyn $crate::ui::Widget<_>>),*
        ])
    }
}

impl<Msg: Clone + 'static> Widget<Msg> for Container<Msg> {
    fn overlay_update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        for child in self.children.iter_mut().rev() {
            child.overlay_update(cx, msgq);
        }
    }

    fn update(&mut self, cx: &UpdateCx, msgq: &mut MsgQueue<Msg>) {
        for child in self.children.iter_mut().rev() {
            child.update(cx, msgq);
        }
    }

    fn render(&self, app: &App) {
        if let Some(color) = self.background {
            app.renderer.fill_rect(self.rect, color);
        }

        if let Some(border) = self.border {
            border.draw(&app.renderer, self.rect);
        }

        for child in self.children.iter() {
            child.render(app);
        }
    }

    fn size(&self) -> Vec2 {
        self.rect.size
    }

    fn layout(&mut self, pos: Vec2) {
        self.rect.pos = pos;

        // Offset children by padding
        let inner_pos = pos + self.padding;

        // Collect child sizes
        let child_sizes: Vec<Vec2> = self
            .children
            .iter_mut()
            .map(|child| {
                child.layout(Vec2::zeros());
                child.size()
            })
            .collect();

        let max_content_size = child_sizes
            .iter()
            .fold(Vec2::zeros(), |acc, s| nalgebra_glm::max2(&acc, s));
        let additive_content_size = child_sizes.iter().fold(Vec2::zeros(), |acc, s| acc + *s);

        let n = self.children.len() as f32;
        let (main_fixed, main_padding, additive_main) = match self.flow {
            Flow::Vertical => (self.height.fixed(), self.padding.y, additive_content_size.y),
            Flow::Horizontal => (self.width.fixed(), self.padding.x, additive_content_size.x),
        };
        let gap = self.gap;

        let (lead, between) = if let Some(main_fixed) = main_fixed {
            let main_size = main_fixed - main_padding * 2.0;
            let leftover = (main_size - additive_main - gap * (n - 1.0)).max(0.0);
            match self.justify {
                Justify::Start => (0.0, gap),
                Justify::Center => (leftover / 2.0, gap),
                Justify::End => (leftover, gap),
                Justify::SpaceAround => {
                    let s = ((main_size - additive_main) / (n + 1.0)).max(0.0);
                    (s, s)
                }
                Justify::SpaceBetween => {
                    if n > 1.0 {
                        (0.0, ((main_size - additive_main) / (n - 1.0)).max(0.0))
                    } else {
                        (0.0, 0.0)
                    }
                }
            }
        } else {
            (0.0, gap)
        };

        let mut main_offset = lead;

        for (child, child_size) in self.children.iter_mut().zip(child_sizes.iter()) {
            // Cross axis: how to position perpendicular to flow
            let cross_size_available = match self.flow {
                Flow::Vertical => self
                    .width
                    .fixed()
                    .map_or(max_content_size.x, |w| w - self.padding.x * 2.0),
                Flow::Horizontal => self
                    .height
                    .fixed()
                    .map_or(max_content_size.y, |h| h - self.padding.y * 2.0),
            };
            let cross_child_size = match self.flow {
                Flow::Vertical => child_size.x,
                Flow::Horizontal => child_size.y,
            };
            let cross_offset = match self.cross_align {
                Align::Start => 0.0,
                Align::Center => cross_size_available / 2.0 - cross_child_size / 2.0,
                Align::End => cross_size_available - cross_child_size,
            };

            // Compute child position from main + cross offsets
            let child_pos = match self.flow {
                Flow::Vertical => vec2(inner_pos.x + cross_offset, inner_pos.y + main_offset),
                Flow::Horizontal => vec2(inner_pos.x + main_offset, inner_pos.y + cross_offset),
            };
            child.layout(child_pos);

            // Advance main axis and accumulate working size
            match self.flow {
                Flow::Vertical => {
                    main_offset += between + child_size.y;
                }
                Flow::Horizontal => {
                    main_offset += between + child_size.x;
                }
            }
        }

        // Size ourselves from the children we just placed
        let gaps = (n - 1.0).max(0.0) * gap;
        let (main_extent, cross_extent) = match self.flow {
            Flow::Vertical => (additive_content_size.y + gaps, max_content_size.x),
            Flow::Horizontal => (additive_content_size.x + gaps, max_content_size.y),
        };

        let (extent_x, extent_y) = match self.flow {
            Flow::Vertical => (cross_extent, main_extent),
            Flow::Horizontal => (main_extent, cross_extent),
        };

        self.rect.size = vec2(
            self.width
                .resolve(extent_x + self.padding.x * 2.0, self.min_size.x),
            self.height
                .resolve(extent_y + self.padding.y * 2.0, self.min_size.y),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use super::*;
    use crate::ui::{
        rule::Rule,
        test_util::{click_at, cx, log, taken, Probe, Stub},
        widget::dispatch,
    };

    #[test]
    fn overlays_run_first_and_the_last_child_gets_the_click_first() {
        let log = log();
        let everywhere = Rectangle::new(0.0, 0.0, 800.0, 600.0);
        let inner: Container<u32> = crate::container![Probe::new("b", everywhere, &log)];
        let mut c: Container<u32> = crate::container![
            Probe::new("a", everywhere, &log),
            inner,
            Probe::new("c", everywhere, &log)
        ];
        let input = click_at(10.0, 10.0);
        dispatch(&cx(&input), &mut c);
        assert_eq!(
            taken(&log),
            [
                "overlay c",
                "overlay b",
                "overlay a",
                "update c",
                "hover c",
                "click c",
                "update b",
                "hover b",
                "update a",
                "hover a",
            ]
        );
    }

    type Positions = Vec<Rc<Cell<Vec2>>>;

    fn stubs(sizes: &[(f32, f32)]) -> (Vec<Box<dyn Widget<u32>>>, Positions) {
        sizes.iter().map(|&(w, h)| Stub::boxed(w, h)).unzip()
    }

    fn at(positions: &Positions) -> Vec<Vec2> {
        positions.iter().map(|p| p.get()).collect()
    }

    const THREE: [(f32, f32); 3] = [(40.0, 10.0), (20.0, 30.0), (60.0, 20.0)];

    #[test]
    fn vertical_stacks_down_with_gaps_and_wraps_its_children() {
        let (children, pos) = stubs(&THREE);
        let c = Container::new(children);
        assert_eq!(at(&pos), [vec2(8.0, 8.0), vec2(8.0, 26.0), vec2(8.0, 64.0)]);
        assert_eq!(c.size(), vec2(76.0, 92.0));
    }

    #[test]
    fn horizontal_stacks_across() {
        let (children, pos) = stubs(&THREE);
        let c = Container::new(children)
            .flow(Flow::Horizontal)
            .padding(vec2(2.0, 4.0))
            .gap(5.0);
        assert_eq!(at(&pos), [vec2(2.0, 4.0), vec2(47.0, 4.0), vec2(72.0, 4.0)]);
        assert_eq!(c.size(), vec2(134.0, 38.0));
    }

    #[test]
    fn laying_it_out_somewhere_else_moves_every_child_with_it() {
        let (children, pos) = stubs(&THREE);
        let mut c = Container::new(children);
        c.layout(vec2(100.0, 200.0));
        assert_eq!(
            at(&pos),
            [vec2(108.0, 208.0), vec2(108.0, 226.0), vec2(108.0, 264.0)]
        );
        assert_eq!(c.rect.pos, vec2(100.0, 200.0));
    }

    #[test]
    fn cross_align_lines_children_up_against_the_widest() {
        let (children, pos) = stubs(&THREE);
        Container::new(children).cross_align(Align::Center);
        assert_eq!(
            at(&pos).iter().map(|p| p.x).collect::<Vec<_>>(),
            [18.0, 28.0, 8.0]
        );

        let (children, pos) = stubs(&THREE);
        Container::new(children).cross_align(Align::End);
        assert_eq!(
            at(&pos).iter().map(|p| p.x).collect::<Vec<_>>(),
            [28.0, 48.0, 8.0]
        );
    }

    #[test]
    fn cross_align_uses_the_fixed_width_when_there_is_one() {
        let (children, pos) = stubs(&THREE);
        let c = Container::new(children)
            .fixed_width(116.0)
            .cross_align(Align::End);
        assert_eq!(
            at(&pos).iter().map(|p| p.x).collect::<Vec<_>>(),
            [68.0, 88.0, 48.0]
        );
        assert_eq!(c.size(), vec2(116.0, 92.0));
    }

    fn along(flow: Flow, main: f32, cross: f32) -> Vec2 {
        match flow {
            Flow::Vertical => vec2(cross, main),
            Flow::Horizontal => vec2(main, cross),
        }
    }

    fn justified(flow: Flow, justify: Justify) -> Vec<Vec2> {
        let sizes: Vec<(f32, f32)> = [10.0, 20.0, 30.0]
            .iter()
            .map(|&main| {
                let size = along(flow, main, 10.0);
                (size.x, size.y)
            })
            .collect();
        let (children, pos) = stubs(&sizes);
        Container::new(children)
            .flow(flow)
            .padding(along(flow, 5.0, 3.0))
            .gap(4.0)
            .fixed_size(along(flow, 100.0, 50.0))
            .justify(justify);
        at(&pos)
    }

    #[test]
    fn justify_spreads_children_along_a_fixed_main_axis() {
        let cases = [
            (Justify::Start, [5.0, 19.0, 43.0]),
            (Justify::Center, [16.0, 30.0, 54.0]),
            (Justify::End, [27.0, 41.0, 65.0]),
            (Justify::SpaceBetween, [5.0, 30.0, 65.0]),
            (Justify::SpaceAround, [12.5, 30.0, 57.5]),
        ];
        for flow in [Flow::Vertical, Flow::Horizontal] {
            for (justify, mains) in cases {
                let expected = mains.map(|m| along(flow, m, 3.0));
                assert_eq!(justified(flow, justify), expected, "{flow:?} {justify:?}");
            }
        }
    }

    fn cross_aligned(align: Align, fixed_height: Option<f32>) -> Vec<f32> {
        let (children, pos) = stubs(&THREE);
        let c = Container::new(children)
            .flow(Flow::Horizontal)
            .padding(vec2(2.0, 4.0))
            .gap(5.0)
            .cross_align(align);
        if let Some(height) = fixed_height {
            assert_eq!(c.fixed_height(height).size(), vec2(134.0, height));
        }
        at(&pos).iter().map(|p| p.y).collect()
    }

    #[test]
    fn horizontal_cross_align_lines_children_up_against_the_tallest() {
        assert_eq!(cross_aligned(Align::Start, None), [4.0, 4.0, 4.0]);
        assert_eq!(cross_aligned(Align::Center, None), [14.0, 4.0, 9.0]);
        assert_eq!(cross_aligned(Align::End, None), [24.0, 4.0, 14.0]);
    }

    #[test]
    fn horizontal_cross_align_uses_the_fixed_height_when_there_is_one() {
        assert_eq!(cross_aligned(Align::Start, Some(50.0)), [4.0, 4.0, 4.0]);
        assert_eq!(cross_aligned(Align::Center, Some(50.0)), [20.0, 10.0, 15.0]);
        assert_eq!(cross_aligned(Align::End, Some(50.0)), [36.0, 16.0, 26.0]);
    }

    #[test]
    fn justify_does_nothing_when_the_main_axis_wraps_its_children() {
        let (children, pos) = stubs(&[(10.0, 10.0), (10.0, 10.0)]);
        Container::new(children)
            .flow(Flow::Horizontal)
            .fixed_height(50.0)
            .justify(Justify::End);
        assert_eq!(at(&pos)[0].x, 8.0);
    }

    #[test]
    fn space_between_with_one_child_puts_it_at_the_start() {
        let (children, pos) = stubs(&[(10.0, 10.0)]);
        Container::new(children)
            .padding(Vec2::zeros())
            .fixed_size(vec2(10.0, 100.0))
            .justify(Justify::SpaceBetween);
        assert_eq!(at(&pos), [vec2(0.0, 0.0)]);
    }

    #[test]
    fn min_size_only_ever_grows_it() {
        let (children, _) = stubs(&THREE);
        let c = Container::new(children).min_size(vec2(200.0, 10.0));
        assert_eq!(c.size(), vec2(200.0, 92.0));
    }

    #[test]
    fn fixed_sizes_stay_put() {
        let (children, _) = stubs(&THREE);
        let c = Container::new(children).fixed_size(vec2(5.0, 6.0));
        assert_eq!(c.size(), vec2(5.0, 6.0));
        let (children, _) = stubs(&THREE);
        let c = Container::new(children).fixed_height(6.0);
        assert_eq!(c.size(), vec2(76.0, 6.0));
    }

    #[test]
    fn an_empty_container_is_just_its_padding() {
        let c: Container<u32> = Container::new(vec![]);
        assert!(c.children.is_empty());
        assert_eq!(c.size(), vec2(16.0, 16.0));
    }

    #[test]
    fn pushing_a_child_lays_it_out_after_the_others() {
        let (children, _) = stubs(&THREE);
        let mut c = Container::new(children);
        let (stub, pos) = Stub::new(10.0, 10.0);
        c.push(stub);
        assert_eq!(c.children.len(), 4);
        assert_eq!(pos.get(), vec2(8.0, 92.0));
        assert_eq!(c.size(), vec2(76.0, 110.0));
    }

    #[test]
    fn the_macro_boxes_mixed_widgets() {
        let (stub, pos) = Stub::new(10.0, 10.0);
        let c: Container<u32> = crate::container![Rule::horizontal(50.0).thickness(2.0), stub];

        assert_eq!(c.children.len(), 2);
        assert_eq!(pos.get(), vec2(8.0, 18.0));
        assert_eq!(c.size(), vec2(66.0, 36.0));
    }
}
