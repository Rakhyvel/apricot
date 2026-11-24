use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use apricot::{
    app::{run, App, AppConfig, Scene, SceneCommand},
    container,
    error::Error,
    render::assets::FontId,
    ui::{
        recv_msgs, Align, Anchor, AnchorPoint, Button, Container, Dropdown, Flow, Icon, Label,
        Modal, ProgressBar, Rule, ScrollContainer, Shape, Slider, Toggle, Widget, STYLE,
    },
};
use nalgebra_glm::{vec2, vec4, Vec2, Vec4};

const PANEL_W: f32 = 340.0;
const LOG_LINES: usize = 40;

fn main() -> Result<(), Error> {
    run(
        AppConfig {
            title: "UI",
            window_size: vec2(1000, 700),
            ..Default::default()
        },
        Demo::new,
    )
}

#[derive(Debug, Clone)]
enum Msg {
    Clicked,
    Reset,
    TogglePlay,
    Slower,
    Faster,
    ToggleSound,
    ToggleMusic,
    Swatch(&'static str, Vec4),
    ShowAbout,
    CloseAbout,
    Quit,
}

type Text = Rc<RefCell<String>>;

fn text(s: impl Into<String>) -> Text {
    Rc::new(RefCell::new(s.into()))
}

struct Demo {
    panel: Anchor<Msg>,
    hud: Anchor<Msg>,
    about: Modal<Msg>,
    clicks: u32,
    clicks_text: Text,
    playing: bool,
    play_icon: Rc<Cell<Icon>>,
    speed: u32,
    speed_text: Text,
    slower_ok: Rc<Cell<bool>>,
    faster_ok: Rc<Cell<bool>>,
    progress: Rc<Cell<f32>>,
    sound: Rc<Cell<bool>>,
    music: Rc<Cell<bool>>,
    volume: Rc<Cell<f32>>,
    volume_text: Text,
    swatch: Rc<RefCell<Vec4>>,
    swatch_text: Text,
    log: Vec<String>,
    log_text: Text,
    fps_text: Text,
}

fn row(c: Container<Msg>) -> Container<Msg> {
    c.flow(Flow::Horizontal)
        .padding(Vec2::zeros())
        .cross_align(Align::Center)
}

impl Demo {
    fn new(app: &App) -> Result<Self, Error> {
        let font = app.renderer.builtins.font;
        let title_font = app.renderer.add_font_from_bytes(
            include_bytes!("../src/render/fonts/Not Jam Mono Clean 16.ttf"),
            "title",
            32,
            sdl2::ttf::FontStyle::NORMAL,
        )?;

        let mut demo = Self {
            panel: Anchor::new(
                Rule::horizontal(Vec4::zeros(), 0.0, 0.0),
                AnchorPoint::TopLeft,
            ),
            hud: Anchor::new(
                Rule::horizontal(Vec4::zeros(), 0.0, 0.0),
                AnchorPoint::BottomRight,
            ),
            about: Modal::new(Rule::horizontal(Vec4::zeros(), 0.0, 0.0)),
            clicks: 0,
            clicks_text: text("Clicked 0 times"),
            playing: true,
            play_icon: Rc::new(Cell::new(Icon::Pause)),
            speed: 1,
            speed_text: text("Speed 1x"),
            slower_ok: Rc::new(Cell::new(false)),
            faster_ok: Rc::new(Cell::new(true)),
            progress: Rc::new(Cell::new(0.0)),
            sound: Rc::new(Cell::new(true)),
            music: Rc::new(Cell::new(false)),
            volume: Rc::new(Cell::new(0.5)),
            volume_text: text(" 50%"),
            swatch: Rc::new(RefCell::new(STYLE.accent)),
            swatch_text: text("Accent text"),
            log: Vec::new(),
            log_text: text("Nothing yet"),
            fps_text: text("0 FPS"),
        };
        demo.panel = demo
            .build_panel(app, font, title_font)
            .margin(vec2(16.0, 16.0));
        demo.hud = demo.build_hud(app, font).margin(vec2(16.0, 16.0));
        demo.about = demo.build_about(app, font, title_font);
        demo.panel.reposition(app);
        demo.hud.reposition(app);
        demo.about.reposition(app);
        Ok(demo)
    }

    fn build_panel(&self, app: &App, font: FontId, title_font: FontId) -> Anchor<Msg> {
        let label = |s: &str| Label::new(s, font, &app.renderer).color(STYLE.text);
        let bound =
            |t: &Text| Label::bound(t.clone(), font, &app.renderer).color(STYLE.text_secondary);
        let rule = || Rule::horizontal(STYLE.border_subtle, 1.0, PANEL_W);
        let pad = vec2(12.0, 6.0);

        let title = row(container![
            Shape::poly(vec2(28.0, 28.0), 6, 0.0, STYLE.accent, 12.0),
            Label::new("apricot ui", title_font, &app.renderer).color(STYLE.text),
        ])
        .gap(10.0);

        let clicker = row(container![
            Button::fit("Click me", font, app, pad)
                .use_style_accented(&STYLE)
                .on_click(Msg::Clicked),
            Button::fit("Reset", font, app, pad)
                .use_style(&STYLE)
                .on_click(Msg::Reset),
            bound(&self.clicks_text),
        ]);

        let icon = vec2(36.0, 28.0);
        let transport = row(container![
            Button::icon(icon, Icon::SlowForward)
                .use_style(&STYLE)
                .bound_active(self.slower_ok.clone())
                .on_click(Msg::Slower),
            Button::icon_bound(icon, self.play_icon.clone())
                .use_style_accented(&STYLE)
                .on_click(Msg::TogglePlay),
            Button::icon(icon, Icon::FastForward)
                .use_style(&STYLE)
                .bound_active(self.faster_ok.clone())
                .on_click(Msg::Faster),
            bound(&self.speed_text),
        ]);

        let progress = ProgressBar::new(vec2(PANEL_W, 12.0))
            .use_style(&STYLE)
            .bind(self.progress.clone());

        let sound = Toggle::new("Sound", font, &app.renderer)
            .use_style(&STYLE)
            .bind(self.sound.clone())
            .on_toggle(Msg::ToggleSound);
        let music = Toggle::new("Music", font, &app.renderer)
            .use_style(&STYLE)
            .bind(self.music.clone())
            .bound_active(self.sound.clone())
            .on_toggle(Msg::ToggleMusic);
        let toggles = row(container![sound, music]).gap(24.0);

        let volume = row(container![
            label("Volume"),
            Slider::new(vec2(200.0, 20.0), self.volume.clone()).use_style(&STYLE),
            bound(&self.volume_text),
        ])
        .gap(12.0);

        let swatches = vec![
            ("Accent", Msg::Swatch("Accent", STYLE.accent)),
            ("Positive", Msg::Swatch("Positive", STYLE.positive)),
            ("Warning", Msg::Swatch("Warning", STYLE.warning)),
            ("Negative", Msg::Swatch("Negative", STYLE.negative)),
        ];
        let swatch = row(container![
            Dropdown::new("Swatch", 160.0, swatches, font, &app.renderer)
                .use_style(&STYLE)
                .selected(Some(0)),
            Label::bound(self.swatch_text.clone(), font, &app.renderer)
                .bind_color(self.swatch.clone()),
        ])
        .gap(12.0);

        let log =
            container![Label::bound(self.log_text.clone(), font, &app.renderer)
                .color(STYLE.text_secondary)]
            .padding(vec2(8.0, 6.0));
        let log = container![ScrollContainer::new(vec2(PANEL_W, 110.0), log)]
            .padding(Vec2::zeros())
            .background_color(STYLE.surface_deep)
            .border(STYLE.border_subtle, 1.0);

        let footer = row(container![
            Button::fit("About", font, app, pad)
                .use_style(&STYLE)
                .on_click(Msg::ShowAbout),
            Button::fit("Quit", font, app, pad)
                .use_style_link(&STYLE)
                .on_click(Msg::Quit),
        ]);

        let panel = container![
            title,
            rule(),
            clicker,
            transport,
            progress,
            rule(),
            toggles,
            volume,
            swatch,
            rule(),
            label("Event Log").color(STYLE.text_secondary),
            log,
            footer,
        ]
        .padding(vec2(16.0, 16.0))
        .gap(10.0)
        .background_color(STYLE.surface)
        .border(STYLE.border, 1.0);

        Anchor::new(panel, AnchorPoint::TopLeft)
    }

    fn build_hud(&self, app: &App, font: FontId) -> Anchor<Msg> {
        let hud = row(container![
            Label::bound(self.fps_text.clone(), font, &app.renderer).color(STYLE.positive),
            Rule::vertical(STYLE.border, 1.0, 16.0),
            Label::new("<- Rule::vertical", font, &app.renderer).color(STYLE.text_secondary),
        ])
        .padding(vec2(10.0, 6.0))
        .background_color(STYLE.surface_deep)
        .border(STYLE.border_subtle, 1.0);
        Anchor::new(hud, AnchorPoint::BottomRight)
    }

    fn build_about(&self, app: &App, font: FontId, title_font: FontId) -> Modal<Msg> {
        // TODO: A paragraph formatter, I think I did one for delta-horizon
        let body = "Hey I'm a modal! I take over the scene,\n\
                    and block any clicks or hovers behind.\n\
                    me.";
        let content = container![
            Label::new("About", title_font, &app.renderer).color(STYLE.text),
            Label::new(body, font, &app.renderer).color(STYLE.text_secondary),
            Button::fit("Close", font, app, vec2(16.0, 6.0))
                .use_style_accented(&STYLE)
                .on_click(Msg::CloseAbout),
        ]
        .padding(vec2(24.0, 20.0))
        .gap(14.0)
        .cross_align(Align::Center)
        .background_color(STYLE.surface)
        .border(STYLE.accent, 1.0);
        Modal::new(content).backdrop(vec4(0.0, 0.0, 0.0, 0.55))
    }

    fn set_speed(&mut self, speed: u32) {
        self.speed = speed.clamp(1, 4);
        self.slower_ok.set(self.speed > 1);
        self.faster_ok.set(self.speed < 4);
        *self.speed_text.borrow_mut() = format!("Speed {}x", self.speed);
    }

    fn handle(&mut self, msg: Msg) -> SceneCommand {
        self.log.insert(0, format!("{msg:?}"));
        self.log.truncate(LOG_LINES);
        *self.log_text.borrow_mut() = self.log.join("\n");

        match msg {
            Msg::Clicked => self.clicks += 1,
            Msg::Reset => self.clicks = 0,
            Msg::TogglePlay => {
                self.playing = !self.playing;
                let icon = if self.playing {
                    Icon::Pause
                } else {
                    Icon::Play
                };
                self.play_icon.set(icon);
            }
            Msg::Slower => self.set_speed(self.speed - 1),
            Msg::Faster => self.set_speed(self.speed + 1),
            Msg::ToggleSound => self.sound.set(!self.sound.get()),
            Msg::ToggleMusic => self.music.set(!self.music.get()),
            Msg::Swatch(name, color) => {
                *self.swatch.borrow_mut() = color;
                *self.swatch_text.borrow_mut() = format!("{name} text");
            }
            Msg::ShowAbout => self.about.set_shown(true),
            Msg::CloseAbout => self.about.set_shown(false),
            Msg::Quit => return SceneCommand::Pop(1),
        }
        *self.clicks_text.borrow_mut() = match self.clicks {
            1 => "Clicked 1 time".to_string(),
            n => format!("Clicked {n} times"),
        };
        SceneCommand::None
    }
}

impl Scene for Demo {
    fn update(&mut self, app: &App) -> SceneCommand {
        *self.fps_text.borrow_mut() = format!("{} FPS", app.fps);
        *self.volume_text.borrow_mut() = format!("{:>3.0}%", self.volume.get() * 100.0);
        if self.playing {
            let p = self.progress.get() + app.dt.as_secs_f32() * 0.1 * self.speed as f32;
            self.progress.set(p % 1.0);
        }

        let mut msgs: Vec<Msg> = recv_msgs(app, &mut self.about).into_iter().collect();
        msgs.extend(recv_msgs(app, &mut self.panel));
        msgs.extend(recv_msgs(app, &mut self.hud));

        for msg in msgs {
            if let SceneCommand::Pop(n) = self.handle(msg) {
                return SceneCommand::Pop(n);
            }
        }
        SceneCommand::None
    }

    fn render(&mut self, app: &App) {
        app.renderer.clear(vec4(0.07, 0.08, 0.1, 1.0));
        self.panel.render(app);
        self.hud.render(app);
        self.about.render(app);
    }
}
