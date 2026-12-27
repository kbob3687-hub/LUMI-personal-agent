//! Native notebook. Paint vector backgrounds once, then use Windows text
//! shaping and real Edit controls for Chinese input, IME and password entry.
mod chart;
mod controls;
mod home;
mod letters;
mod pages;
mod scenery;
pub use controls::Panel;

use super::{
    desktop::LocalClock,
    surface::{Fonts, Label, Surface},
};
use lumi::{
    art,
    chat::Mode,
    habitat::World,
    ink::*,
    journal::Journal,
    motion::{Act, Pose},
};
use tiny_skia::Pixmap;
use windows_sys::Win32::Graphics::Gdi::*;

pub const WIDTH: f32 = 848.;
pub const HEIGHT: f32 = 596.;
const X: f32 = 196.;
const END: f32 = 818.;
const W: f32 = END - X;
const INK: Hue = 0x242642;
const MUTED: Hue = 0x61667f;
const SOFT: Hue = 0xe9ebf5;
const ACCENT: Hue = 0x5854a9;
const JADE: Hue = 0x167266;
const RED: Hue = 0xab3c52;
const PAPER: Hue = 0xf7f8fd;
const WHITE: Hue = 0xffffff;
const SINGLE: u32 = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Home,
    Chat,
    Memory,
    Atlas,
    Prediction,
    Models,
    Settings,
}
impl Page {
    pub const ALL: [Self; 7] = [
        Self::Home,
        Self::Chat,
        Self::Memory,
        Self::Atlas,
        Self::Prediction,
        Self::Models,
        Self::Settings,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "小屋",
            Self::Chat => "聊天",
            Self::Memory => "记忆",
            Self::Atlas => "星图",
            Self::Prediction => "预测",
            Self::Models => "模型",
            Self::Settings => "设置",
        }
    }
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Switch {
    Chatter,
    Quiet,
    Top,
    Perch,
    Pointer,
    Economy,
    Reduced,
    Full,
    Pass,
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Quick,
    Side,
    Go(Page),
    Play(Act),
    Toggle(Switch),
    Size(u8),
    More(bool),
    Chapter(usize),
    Letter(Option<usize>),
    Wear(lumi::letters::Pin),
    SaveNote,
    Erase(usize),
    ClearNotes,
    NotePage(i32),
    EditList,
    Authorize,
    Pause,
    Forget,
    Vote(bool),
    CancelList,
    Mode(Mode),
    Connect,
    Disconnect,
    Chat,
    Prompt(&'static str),
    ClearChat,
    LocalTurns,
    Metrics,
    Scroll(i32),
    Reset,
    Home,
    Hide,
    Quit,
    Cancel,
    Log,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    Chat,
    Note,
    Names,
    Endpoint,
    Model,
    Key,
}
#[derive(Clone, Debug)]
struct Field {
    id: Entry,
    area: [f32; 4],
    value: String,
    limit: usize,
    hint: &'static str,
}
#[derive(Clone, Debug)]
pub struct Message {
    pub name: String,
    pub text: String,
    pub user: bool,
}
impl Drop for Message {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.text.zeroize();
    }
}
#[derive(Default)]
pub struct State {
    pub page: Page,
    pub editing_list: bool,
    pub note_page: usize,
    pub chapter: Option<usize>,
    pub letter: Option<usize>,
    pub draft: Mode,
    pub mode: Mode,
    pub connected: String,
    pub messages: Vec<Message>,
    pub context: lumi::chat::LocalContext,
    pub scroll: usize,
    pub waiting: bool,
    pub pass: bool,
    pub hidden: bool,
    pub show_log: bool,
    pub metrics: bool,
    pub notice: String,
    pub error: bool,
    pub hover: Option<Op>,
    pub focus: Option<Op>,
}
impl State {
    pub fn goto(&mut self, page: Page) {
        self.page = page;
        self.editing_list = false;
        if page == Page::Atlas {
            self.chapter = None;
            self.letter = None;
        }
        self.show_log = false;
        self.metrics = false;
        self.draft = self.mode;
        self.hover = None;
        self.focus = None;
        self.notice.clear();
    }
    pub fn append(&mut self, name: &str, text: String, user: bool) {
        if self.messages.len() >= 40 {
            self.messages.remove(0);
        }
        self.messages.push(Message {
            name: name.into(),
            text,
            user,
        });
        self.scroll = 0;
    }
    pub fn reset_chat(&mut self) {
        self.messages.clear();
        self.context.clear();
        self.scroll = 0;
        self.waiting = false;
    }
    pub fn line_count(&self) -> usize {
        pages::transcript(&self.messages).len()
    }
}
pub struct View<'a> {
    pub data: &'a Journal,
    pub world: &'a World,
    pub frame: Pose,
    pub time: LocalClock,
    pub ui: &'a State,
}
struct Button {
    area: [f32; 4],
    op: Op,
}
impl Button {
    fn contains(&self, x: f32, y: f32) -> bool {
        let [l, t, w, h] = self.area;
        x >= l && x < l + w && y >= t && y < t + h
    }
}
#[derive(Default)]
struct Layout {
    buttons: Vec<Button>,
    fields: Vec<Field>,
    labels: Vec<Label>,
}
struct Paper<'a, 'b> {
    c: Canvas<'a>,
    layout: &'b mut Layout,
    state: &'b State,
}
#[derive(Clone, Copy)]
enum Style {
    Primary,
    Plain,
    Light,
    Quiet,
    Danger,
    Glass,
    White,
}
impl Paper<'_, '_> {
    fn label(
        &mut self,
        area: [f32; 4],
        text: impl Into<String>,
        size: f32,
        bold: bool,
        color: Hue,
        flags: u32,
    ) {
        self.layout.labels.push(Label {
            text: text.into(),
            box_: area,
            px: size,
            color,
            bold,
            flags,
        });
    }
    fn line(&mut self, area: [f32; 4], text: impl Into<String>, size: f32, bold: bool, color: Hue) {
        self.label(area, text, size, bold, color, SINGLE)
    }
    fn wrap(&mut self, area: [f32; 4], text: impl Into<String>, size: f32, bold: bool, color: Hue) {
        self.label(
            area,
            text,
            size,
            bold,
            color,
            DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS,
        )
    }
    fn block(&mut self, area: [f32; 4], r: f32, shade: impl Into<Dye>) {
        let [x, y, w, h] = area;
        self.c.fill(&round(x, y, w, h, r), shade)
    }
    fn divider(&mut self, y: f32) {
        self.c.stroke(&path(X, y).l(END, y).end(), 0xe1e4f1, 1.);
    }
    fn hit(&mut self, area: [f32; 4], op: Op) {
        self.layout.buttons.push(Button { area, op });
        if self.state.focus == Some(op) {
            let [x, y, w, h] = area;
            self.c
                .stroke(&round(x - 2.5, y - 2.5, w + 5., h + 5., 10.), 0x4487ec, 2.);
        }
    }
    fn button(&mut self, area: [f32; 4], op: Op, text: impl Into<String>, style: Style) {
        let hot = self.state.hover == Some(op);
        let [x, y, w, h] = area;
        let (bg, fg, border) = match style {
            Style::Primary => (if hot { 0x454092 } else { ACCENT }, WHITE, None),
            Style::Light => (if hot { 0xdddffa } else { 0xeaeafb }, ACCENT, None),
            Style::Plain => (if hot { 0xf2f2ff } else { WHITE }, INK, Some(0xd9deec)),
            Style::Quiet => (if hot { 0xe8ebff } else { 0 }, ACCENT, None),
            Style::Danger => (if hot { 0xffdae1 } else { 0xfdebf0 }, RED, None),
            Style::Glass => (
                alpha(WHITE, if hot { 0.32 } else { 0.16 }),
                WHITE,
                Some(alpha(WHITE, 0.37)),
            ),
            Style::White => (if hot { 0xeeedff } else { 0xfffcf7 }, 0x3c3873, None),
        };
        let b = round(x, y, w, h, if h > 34. { 11. } else { 8. });
        if bg != 0 {
            self.c.fill(&b, bg);
        }
        if let Some(col) = border {
            self.c.stroke(&b, col, 1.);
        }
        self.label(
            area,
            text,
            if h < 32. { 13. } else { 14. },
            matches!(style, Style::Primary | Style::White),
            fg,
            SINGLE | DT_CENTER,
        );
        self.hit(area, op);
    }
    fn field(
        &mut self,
        id: Entry,
        area: [f32; 4],
        hint: &'static str,
        value: impl Into<String>,
        limit: usize,
    ) {
        let [x, y, w, h] = area;
        self.c.art(&round(x, y, w, h, 10.), WHITE, 0xcdd2e6, 1.3);
        self.layout.fields.push(Field {
            id,
            area: [x + 12., y + (h - 24.) / 2. + 1., w - 24., 24.],
            hint,
            value: value.into(),
            limit,
        });
    }
    fn heading(&mut self, title: &str, intro: &str) {
        self.line([X, 23., W, 40.], title, 25., true, INK);
        self.line([X, 66., W, 24.], intro, 14., false, MUTED);
        self.divider(105.);
    }
    fn switch(&mut self, x: f32, y: f32, w: f32, label: &str, op: Switch, on: bool) {
        let hot = self.state.hover == Some(Op::Toggle(op));
        self.line(
            [x, y, w - 55., 38.],
            label,
            14.,
            false,
            if hot { ACCENT } else { INK },
        );
        let color = if on {
            if hot { 0x3c388d } else { ACCENT }
        } else if hot {
            0xa8aecb
        } else {
            0xc3c7d9
        };
        self.block([x + w - 41., y + 7., 41., 24.], 12., color);
        self.c
            .dot(x + w - if on { 12. } else { 29. }, y + 19., 9., WHITE);
        self.hit([x, y, w, 38.], Op::Toggle(op));
    }
    fn nav(&mut self, v: &View<'_>) {
        self.block([0., 0., 166., HEIGHT], 0., WHITE);
        self.block([165., 0., 1., HEIGHT], 0., 0xe4e6f2);
        let icon_pose = Pose {
            head_roll: -6.,
            energy: 0.95,
            tail_side: 1.,
            ..Default::default()
        };
        self.c.at(local(42., 53., 0., 0.224, 0.224), |s| {
            art::badge(s, icon_pose, 0., 30.)
        });
        self.line([70., 26., 90., 38.], "LUMI", 24., true, INK);
        for (i, page) in Page::ALL.iter().enumerate() {
            let x = 12.;
            let y = 90. + i as f32 * 47.;
            let op = Op::Go(*page);
            let active = self.state.page == *page;
            let col = if active { ACCENT } else { MUTED };
            let rect = [x, y, 142., 43.];
            if active || self.state.hover == Some(op) {
                self.block(rect, 12., if active { 0xececff } else { PAPER });
            }
            scenery::glyph(&mut self.c, *page, 41., y + 21., col);
            self.line([63., y, 84., 43.], page.name(), 15., active, col);
            self.hit(rect, op);
        }
        self.c
            .stroke(&path(23., 484.).l(141., 484.).end(), SOFT, 1.);
        let a = v.data.learning.access();
        for (i, (title, on)) in [
            (self.state.mode.name(), self.state.mode == Mode::Offline),
            (
                if a.active() {
                    "学习中"
                } else if a.configured() {
                    "学习暂停"
                } else {
                    "学习关闭"
                },
                !a.active(),
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = 503. + i as f32 * 27.;
            self.c
                .dot(31., y + 11., 3.7, if *on { 0x239487 } else { 0xd58a34 });
            self.line(
                [44., y, 110., 22.],
                *title,
                13.,
                false,
                if *on { JADE } else { 0x865120 },
            );
        }
    }
}

/// The small animated region contains no controls or text. The sky remains
/// fixed while the portrait follows the exact same pose as the desktop fox.
struct Portrait {
    renderer: art::Renderer,
    backdrop: Pixmap,
    frame: Pixmap,
    left: i32,
    top: i32,
    size: f32,
}
impl Portrait {
    fn new(source: &Pixmap, scale: f32) -> Self {
        let size = 0.765 * scale;
        let left = (646. * scale - art::FOOT_X * size).round() as i32;
        let top = (237. * scale - art::FOOT_Y * size).round() as i32;
        let width = (art::WIDTH * size).ceil() as u32;
        let height = (top + (art::HEIGHT * size).ceil() as i32) as u32;
        let rect = tiny_skia::IntRect::from_xywh(left, 0, width, height).unwrap();
        let backdrop = source.clone_rect(rect).unwrap();
        let frame = backdrop.clone();
        Self {
            renderer: Default::default(),
            backdrop,
            frame,
            left,
            top,
            size,
        }
    }
    fn paint(&mut self, destination: &mut Surface, pose: Pose) {
        use tiny_skia::{PixmapPaint, Transform};
        let layer = self.renderer.paint(pose, self.size);
        self.frame.data_mut().copy_from_slice(self.backdrop.data());
        self.frame.draw_pixmap(
            0,
            self.top,
            layer.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        destination.copy_at(&self.frame, self.left as usize);
    }
}
fn compose(
    surface: &mut Surface,
    fonts: &mut Fonts,
    scale: f32,
    v: &View<'_>,
    portrait: &mut Option<Portrait>,
) -> Layout {
    let mut image =
        Pixmap::new(surface.width as u32, surface.height as u32).expect("validated DIB dimensions");
    image.fill(color(PAPER));
    let mut layout = Layout::default();
    let mut paper = Paper {
        c: Canvas::new(&mut image, scale),
        state: v.ui,
        layout: &mut layout,
    };
    if v.ui.page == Page::Home && !v.ui.show_log {
        home::draw(&mut paper, v);
    } else {
        match v.ui.page {
            Page::Home => home::log(&mut paper, v),
            Page::Chat => pages::chat(&mut paper, v),
            Page::Memory => pages::memory(&mut paper, v),
            Page::Atlas => chart::draw(&mut paper, v),
            Page::Prediction => pages::prediction(&mut paper, v),
            Page::Models => pages::models(&mut paper, v),
            Page::Settings => pages::settings(&mut paper, v),
        }
    }
    paper.nav(v);
    if !v.ui.notice.is_empty() {
        // Display feedback in the rail, never on top of an input or action.
        paper.wrap(
            [17., 427., 136., 56.],
            &v.ui.notice,
            12.,
            true,
            if v.ui.error { RED } else { JADE },
        );
    }
    surface.copy(&image);
    if v.ui.page == Page::Home && !v.ui.show_log {
        let mut current = Portrait::new(&image, scale);
        if let Some(previous) = portrait.take() {
            current.renderer = previous.renderer;
        }
        current.paint(surface, v.frame);
        *portrait = Some(current);
    } else {
        *portrait = None;
    }
    fonts.paint(surface.dc, scale, &layout.labels);
    layout
}

#[cfg(test)]
mod studio {
    use super::*;
    use lumi::{
        habitat::Environment,
        motion::{Animator, Signal},
    };
    #[test]
    fn all_pages_are_renderable_and_buttons_are_reachable() {
        let save = std::env::var_os("LUMI_STUDIO").is_some();
        if save {
            std::fs::create_dir_all(".qa").unwrap();
        }
        let mut data = Journal::default();
        let env = Environment::default();
        let mut world = World::new(env, 71);
        for _ in 0..20 {
            world.tick(&mut data.life, env, 0.3);
        }
        let mut rig = Animator::new(71);
        let mut frame = Pose::default();
        for i in 0..45 {
            frame = rig.frame(
                Signal {
                    time: i as f32 / 60.,
                    ..Default::default()
                },
                1. / 60.,
            );
        }
        let mut ui = State::default();
        let mut fonts = Fonts::default();
        for i in 0..33 {
            ui.goto(
                [
                    Page::Home,
                    Page::Chat,
                    Page::Memory,
                    Page::Prediction,
                    Page::Models,
                    Page::Settings,
                ][i.min(5)],
            );
            match i {
                19..=32 => {
                    use lumi::letters::{LETTERS, Pin};
                    ui.goto(Page::Atlas);
                    data = Journal::default();
                    let idx = match i {
                        31 => 1,
                        32 => 5,
                        _ => i - 19,
                    };
                    ui.letter = Some(idx);
                    let seen = match i {
                        31 => 0,
                        32 => 11,
                        _ => idx,
                    };
                    data.life.awake_seconds = f64::from(LETTERS[seen].hours) * 3600. + 949.;
                    if i == 32 {
                        data.life.pin = Pin::Keep(idx as u8);
                    }
                }
                17 | 18 => {
                    data.learning
                        .authorize("a.exe,b.exe,c.exe,d.exe,e.exe,f.exe")
                        .unwrap();
                    if i == 18 {
                        let mut random = 9012u32;
                        let mut slot = 0;
                        for k in 0..430 {
                            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
                            slot = (slot
                                + 1
                                + if random >> 24 < 80 {
                                    ((random >> 11) % 4 + 1) as usize
                                } else {
                                    0
                                })
                                % 6;
                            for n in 0..3 {
                                data.learning.poll((k * 3 + n) as f64, 3, |_| Some(slot));
                            }
                        }
                    }
                    ui.mode = Mode::Offline;
                    ui.reset_chat();
                    ui.goto(Page::Prediction);
                    ui.metrics = true;
                }
                6 => {
                    ui.goto(Page::Prediction);
                    ui.editing_list = true;
                }
                7 => {
                    ui.goto(Page::Prediction);
                    data.learning
                        .authorize("app1.exe,app2.exe,app3.exe,app4.exe,app5.exe")
                        .unwrap();
                    for t in 0..193 {
                        data.learning.poll(t as f64, 2, |_| Some((t / 3) % 5));
                    }
                }
                8 => {
                    data.learning.forget();
                    ui.goto(Page::Models);
                    ui.draft = Mode::Cloud;
                }
                9 => {
                    ui.goto(Page::Chat);
                    ui.append("你", "讲个故事".into(), true);
                    ui.append("LUMI","有颗星星总赶不上天黑。我把它藏进尾巴，它就有了一小块随时都能亮起来的夜空。".into(),false);
                }
                10 => {
                    ui.goto(Page::Memory);
                    for k in 0..4 {
                        data.notes
                            .remember(
                                &format!("第 {} 条{}", k, "在雨后闻到桂花香".repeat(15))
                                    .chars()
                                    .take(120)
                                    .collect::<String>(),
                            )
                            .unwrap();
                    }
                }
                11 => {
                    ui.goto(Page::Home);
                    ui.show_log = true;
                }
                12 => ui.goto(Page::Home),
                13 => ui.goto(Page::Atlas),
                14 => {
                    ui.goto(Page::Atlas);
                    ui.chapter = Some(5);
                }
                15 | 16 => {
                    ui.mode = Mode::Local;
                    ui.goto(Page::Chat);
                    if i == 16 {
                        let provider = lumi::chat::Provider::new(
                            Mode::Local,
                            "http://127.0.0.1:11434/v1",
                            "test",
                            Default::default(),
                        )
                        .unwrap();
                        ui.context.enable(&provider);
                        ui.context.completed(&provider, "问", "答");
                    }
                }
                _ => (),
            }
            let v = View {
                data: &data,
                world: &world,
                frame,
                time: LocalClock {
                    hour: if i == 12 { 12 } else { 20 },
                    minute: 16,
                    weekend: false,
                },
                ui: &ui,
            };
            for scale in [0.9, 1., 1.5] {
                let mut surface = Surface::new(
                    (WIDTH * scale).round() as i32,
                    (HEIGHT * scale).round() as i32,
                )
                .unwrap();
                let mut portrait = None;
                let layout = compose(&mut surface, &mut fonts, scale, &v, &mut portrait);
                assert_eq!(portrait.is_some(), ui.page == Page::Home && !ui.show_log);
                if let Some(mut layer) = portrait {
                    let initial = layer.frame.clone();
                    layer.paint(
                        &mut surface,
                        Pose {
                            sleep: 1.,
                            lie: 1.,
                            tail_side: 1.,
                            ..frame
                        },
                    );
                    assert_ne!(initial.data(), layer.frame.data());
                    layer.paint(&mut surface, frame);
                    assert_eq!(initial.data(), layer.frame.data());
                }
                assert!(layout.buttons.len() >= 6);
                if let Some(idx) = ui.letter {
                    let wear = Op::Wear(lumi::letters::Pin::Keep(idx as u8));
                    assert_eq!(layout.buttons.iter().any(|b| b.op == wear), i != 31);
                    assert_eq!(
                        layout
                            .buttons
                            .iter()
                            .filter(|b| matches!(b.op, Op::Letter(Some(_))))
                            .count(),
                        lumi::letters::LETTERS.len()
                    );
                }
                for (n, b) in layout.buttons.iter().enumerate() {
                    let [l, t, w, h] = b.area;
                    assert!(
                        l >= 0. && t >= 0. && l + w <= WIDTH && t + h <= HEIGHT,
                        "button {:?}",
                        b.op
                    );
                    for other in layout.buttons.iter().skip(n + 1) {
                        assert!(
                            !other.contains(l + w / 2., t + h / 2.),
                            "overlap {:?} {:?}",
                            b.op,
                            other.op
                        );
                    }
                }
                if save && (scale == 1. || matches!(i, 0 | 7 | 13 | 19 | 31)) {
                    let input: Vec<_> = layout
                        .fields
                        .iter()
                        .map(|field| Label {
                            text: if field.value.is_empty() {
                                field.hint.to_owned()
                            } else {
                                field.value.clone()
                            },
                            box_: field.area,
                            px: 15.,
                            color: 0x878ba0,
                            bold: false,
                            flags: SINGLE,
                        })
                        .collect();
                    fonts.paint(surface.dc, scale, &input);
                    surface
                        .png(
                            std::path::Path::new(&format!(".qa/page-{i}-{scale}.png")),
                            true,
                        )
                        .unwrap();
                }
            }
        }
    }
}
