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

impl Flow {
    fn split<T>(self, x: T, y: T) -> (T, T) {
        match self {
            Flow::Vertical => (y, x),
            Flow::Horizontal => (x, y),
        }
    }

    fn main(self, v: Vec2) -> f32 {
        self.split(v.x, v.y).0
    }

    fn cross(self, v: Vec2) -> f32 {
        self.split(v.x, v.y).1
    }

    fn compose(self, main: f32, cross: f32) -> Vec2 {
        let (x, y) = self.split(main, cross);
        vec2(x, y)
    }
}

impl Align {
    fn offset(self, room: f32, size: f32) -> f32 {
        match self {
            Align::Start => 0.0,
            Align::Center => room / 2.0 - size / 2.0,
            Align::End => room - size,
        }
    }
}

impl Justify {
    fn offsets(self, free: f32, count: usize, gap: f32) -> (f32, f32) {
        let n = count as f32;
        let leftover = (free - gap * (n - 1.0)).max(0.0);
        match self {
            Justify::Start => (0.0, gap),
            Justify::Center => (leftover / 2.0, gap),
            Justify::End => (leftover, gap),
            Justify::SpaceAround => {
                let s = (free / (n + 1.0)).max(0.0);
                (s, s)
            }
            Justify::SpaceBetween if count > 1 => (0.0, (free / (n - 1.0)).max(0.0)),
            Justify::SpaceBetween => (0.0, 0.0),
        }
    }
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
        Self {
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
        }
    }

    pub fn flow(mut self, flow: Flow) -> Self {
        self.flow = flow;
        self
    }

    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self
    }

    pub fn cross_align(mut self, cross_align: Align) -> Self {
        self.cross_align = cross_align;
        self
    }

    pub fn fixed_size(mut self, size: Vec2) -> Self {
        self.width = Extent::Fixed(size.x);
        self.height = Extent::Fixed(size.y);
        self
    }

    pub fn fixed_width(mut self, width: f32) -> Self {
        self.width = Extent::Fixed(width);
        self
    }

    pub fn fixed_height(mut self, height: f32) -> Self {
        self.height = Extent::Fixed(height);
        self
    }

    pub fn min_size(mut self, min: Vec2) -> Self {
        self.min_size = min;
        self
    }

    pub fn padding(mut self, padding: Vec2) -> Self {
        self.padding = padding;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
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
    }

    fn sizes(&self) -> Vec<Vec2> {
        self.children.iter().map(|child| child.measure()).collect()
    }

    fn measure_from(&self, sizes: &[Vec2]) -> Vec2 {
        let flow = self.flow;
        let gaps = sizes.len().saturating_sub(1) as f32 * self.gap;
        let main = sizes.iter().map(|s| flow.main(*s)).sum::<f32>() + gaps;
        let cross = sizes.iter().map(|s| flow.cross(*s)).fold(0.0, f32::max);
        let content = flow.compose(main, cross) + self.padding * 2.0;
        vec2(
            self.width.resolve(content.x, self.min_size.x),
            self.height.resolve(content.y, self.min_size.y),
        )
    }

    fn spacing(&self, sizes: &[Vec2]) -> (f32, f32) {
        let flow = self.flow;
        let (main_extent, _) = flow.split(self.width, self.height);
        match main_extent.fixed() {
            Some(fixed) => {
                let used = sizes.iter().map(|s| flow.main(*s)).sum::<f32>();
                let free = fixed - flow.main(self.padding) * 2.0 - used;
                self.justify.offsets(free, sizes.len(), self.gap)
            }
            None => (0.0, self.gap),
        }
    }

    fn cross_room(&self, sizes: &[Vec2]) -> f32 {
        let flow = self.flow;
        let (_, cross_extent) = flow.split(self.width, self.height);
        let widest = sizes.iter().map(|s| flow.cross(*s)).fold(0.0, f32::max);
        cross_extent
            .fixed()
            .map_or(widest, |c| c - flow.cross(self.padding) * 2.0)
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

    fn measure(&self) -> Vec2 {
        self.measure_from(&self.sizes())
    }

    fn place(&mut self, area: Rectangle) {
        let sizes = self.sizes();
        self.rect = Rectangle {
            pos: area.pos,
            size: self.measure_from(&sizes),
        };
        let (lead, between) = self.spacing(&sizes);
        let room = self.cross_room(&sizes);
        let (flow, align) = (self.flow, self.cross_align);
        let inner = area.pos + self.padding;
        let mut main = lead;
        for (child, size) in self.children.iter_mut().zip(sizes) {
            let cross = align.offset(room, flow.cross(size));
            child.place(Rectangle {
                pos: inner + flow.compose(main, cross),
                size,
            });
            main += between + flow.main(size);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use super::*;
    use crate::ui::{
        rule::Rule,
        test_util::{click_at, cx, log, place_at, taken, Probe, Stub},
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

    fn placed(mut c: Container<u32>) -> Container<u32> {
        place_at(&mut c, Vec2::zeros());
        c
    }

    #[test]
    fn a_flow_splits_a_vector_into_its_main_and_cross_parts() {
        let v = vec2(3.0, 7.0);
        assert_eq!(
            (Flow::Vertical.main(v), Flow::Vertical.cross(v)),
            (7.0, 3.0)
        );
        assert_eq!(
            (Flow::Horizontal.main(v), Flow::Horizontal.cross(v)),
            (3.0, 7.0)
        );
        assert_eq!(Flow::Vertical.compose(7.0, 3.0), v);
        assert_eq!(Flow::Horizontal.compose(3.0, 7.0), v);
    }

    #[test]
    fn justify_offsets_split_the_free_space_into_a_lead_and_a_gap() {
        let cases = [
            (Justify::Start, (0.0, 4.0)),
            (Justify::Center, (21.0, 4.0)),
            (Justify::End, (42.0, 4.0)),
            (Justify::SpaceAround, (12.5, 12.5)),
            (Justify::SpaceBetween, (0.0, 25.0)),
        ];
        for (justify, expected) in cases {
            assert_eq!(justify.offsets(50.0, 3, 4.0), expected, "{justify:?}");
        }
    }

    #[test]
    fn justify_offsets_never_go_negative_when_the_children_overflow() {
        assert_eq!(Justify::Center.offsets(5.0, 3, 4.0), (0.0, 4.0));
        assert_eq!(Justify::End.offsets(5.0, 3, 4.0), (0.0, 4.0));
        assert_eq!(Justify::SpaceAround.offsets(-10.0, 3, 4.0), (0.0, 0.0));
        assert_eq!(Justify::SpaceBetween.offsets(-10.0, 3, 4.0), (0.0, 0.0));
    }

    #[test]
    fn space_between_a_single_child_has_no_gap() {
        assert_eq!(Justify::SpaceBetween.offsets(10.0, 1, 4.0), (0.0, 0.0));
    }

    #[test]
    fn building_one_places_nothing_until_it_is_placed() {
        let (children, pos) = stubs(&THREE);
        let c = Container::new(children).gap(2.0);
        assert_eq!(at(&pos), [Vec2::zeros(); 3]);
        assert_eq!(c.measure(), vec2(76.0, 80.0));
    }

    const THREE: [(f32, f32); 3] = [(40.0, 10.0), (20.0, 30.0), (60.0, 20.0)];

    #[test]
    fn vertical_stacks_down_with_gaps_and_wraps_its_children() {
        let (children, pos) = stubs(&THREE);
        let c = placed(Container::new(children));
        assert_eq!(at(&pos), [vec2(8.0, 8.0), vec2(8.0, 26.0), vec2(8.0, 64.0)]);
        assert_eq!(c.measure(), vec2(76.0, 92.0));
        assert_eq!(c.rect, Rectangle::new(0.0, 0.0, 76.0, 92.0));
    }

    #[test]
    fn horizontal_stacks_across() {
        let (children, pos) = stubs(&THREE);
        let c = placed(
            Container::new(children)
                .flow(Flow::Horizontal)
                .padding(vec2(2.0, 4.0))
                .gap(5.0),
        );
        assert_eq!(at(&pos), [vec2(2.0, 4.0), vec2(47.0, 4.0), vec2(72.0, 4.0)]);
        assert_eq!(c.measure(), vec2(134.0, 38.0));
    }

    #[test]
    fn placing_it_somewhere_else_moves_every_child_with_it() {
        let (children, pos) = stubs(&THREE);
        let mut c = Container::new(children);
        c.place(Rectangle::new(100.0, 200.0, 1.0, 1.0));
        assert_eq!(
            at(&pos),
            [vec2(108.0, 208.0), vec2(108.0, 226.0), vec2(108.0, 264.0)]
        );
        assert_eq!(c.rect.pos, vec2(100.0, 200.0));
    }

    #[test]
    fn cross_align_lines_children_up_against_the_widest() {
        let (children, pos) = stubs(&THREE);
        placed(Container::new(children).cross_align(Align::Center));
        assert_eq!(
            at(&pos).iter().map(|p| p.x).collect::<Vec<_>>(),
            [18.0, 28.0, 8.0]
        );

        let (children, pos) = stubs(&THREE);
        placed(Container::new(children).cross_align(Align::End));
        assert_eq!(
            at(&pos).iter().map(|p| p.x).collect::<Vec<_>>(),
            [28.0, 48.0, 8.0]
        );
    }

    #[test]
    fn cross_align_uses_the_fixed_width_when_there_is_one() {
        let (children, pos) = stubs(&THREE);
        let c = placed(
            Container::new(children)
                .fixed_width(116.0)
                .cross_align(Align::End),
        );
        assert_eq!(
            at(&pos).iter().map(|p| p.x).collect::<Vec<_>>(),
            [68.0, 88.0, 48.0]
        );
        assert_eq!(c.measure(), vec2(116.0, 92.0));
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
        placed(
            Container::new(children)
                .flow(flow)
                .padding(along(flow, 5.0, 3.0))
                .gap(4.0)
                .fixed_size(along(flow, 100.0, 50.0))
                .justify(justify),
        );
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
        let mut c = Container::new(children)
            .flow(Flow::Horizontal)
            .padding(vec2(2.0, 4.0))
            .gap(5.0)
            .cross_align(align);
        if let Some(height) = fixed_height {
            c = c.fixed_height(height);
            assert_eq!(c.measure(), vec2(134.0, height));
        }
        placed(c);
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
        placed(
            Container::new(children)
                .flow(Flow::Horizontal)
                .fixed_height(50.0)
                .justify(Justify::End),
        );
        assert_eq!(at(&pos)[0].x, 8.0);
    }

    #[test]
    fn space_between_with_one_child_puts_it_at_the_start() {
        let (children, pos) = stubs(&[(10.0, 10.0)]);
        placed(
            Container::new(children)
                .padding(Vec2::zeros())
                .fixed_size(vec2(10.0, 100.0))
                .justify(Justify::SpaceBetween),
        );
        assert_eq!(at(&pos), [vec2(0.0, 0.0)]);
    }

    #[test]
    fn min_size_only_ever_grows_it() {
        let (children, _) = stubs(&THREE);
        let c = Container::new(children).min_size(vec2(200.0, 10.0));
        assert_eq!(c.measure(), vec2(200.0, 92.0));
    }

    #[test]
    fn fixed_sizes_stay_put() {
        let (children, _) = stubs(&THREE);
        let c = Container::new(children).fixed_size(vec2(5.0, 6.0));
        assert_eq!(c.measure(), vec2(5.0, 6.0));
        let (children, _) = stubs(&THREE);
        let c = Container::new(children).fixed_height(6.0);
        assert_eq!(c.measure(), vec2(76.0, 6.0));
    }

    #[test]
    fn an_empty_container_is_just_its_padding() {
        let c: Container<u32> = Container::new(vec![]);
        assert!(c.children.is_empty());
        assert_eq!(c.measure(), vec2(16.0, 16.0));
    }

    #[test]
    fn a_pushed_child_goes_after_the_others() {
        let (children, _) = stubs(&THREE);
        let mut c = Container::new(children);
        let (stub, pos) = Stub::new(10.0, 10.0);
        c.push(stub);
        let c = placed(c);
        assert_eq!(c.children.len(), 4);
        assert_eq!(pos.get(), vec2(8.0, 92.0));
        assert_eq!(c.measure(), vec2(76.0, 110.0));
    }

    #[test]
    fn the_macro_boxes_mixed_widgets() {
        let (stub, pos) = Stub::new(10.0, 10.0);
        let c: Container<u32> = placed(crate::container![
            Rule::horizontal(50.0).thickness(2.0),
            stub
        ]);

        assert_eq!(c.children.len(), 2);
        assert_eq!(pos.get(), vec2(8.0, 18.0));
        assert_eq!(c.measure(), vec2(66.0, 36.0));
    }
}
