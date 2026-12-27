//! Small vector vocabulary shared by the articulated fox and the native notebook.
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder,
    Pixmap, Point, RadialGradient, Rect, Shader, SpreadMode, Stroke, Transform,
};

pub type Hue = u32;

/// An unadorned 0xRRGGBB is opaque. Use the high byte for translucent layers.
pub fn alpha(rgb: Hue, opacity: f32) -> Hue {
    ((opacity * 255.).round().clamp(1., 255.) as u32) << 24 | (rgb & 0xffffff)
}
pub fn color(h: Hue) -> Color {
    let a = (h >> 24) as u8;
    Color::from_rgba8(
        (h >> 16) as u8,
        (h >> 8) as u8,
        h as u8,
        if a == 0 { 255 } else { a },
    )
}
pub fn mix(a: Hue, b: Hue, t: f32) -> Hue {
    let channel = |s: u32| {
        let x = ((a >> s) & 255) as f32;
        let y = ((b >> s) & 255) as f32;
        (x + (y - x) * t.clamp(0., 1.)).round() as Hue
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

pub struct Curve(PathBuilder);
pub fn path(x: f32, y: f32) -> Curve {
    let mut b = PathBuilder::new();
    b.move_to(x, y);
    Curve(b)
}
impl Curve {
    pub fn l(mut self, x: f32, y: f32) -> Self {
        self.0.line_to(x, y);
        self
    }
    pub fn q(mut self, x: f32, y: f32, u: f32, v: f32) -> Self {
        self.0.quad_to(x, y, u, v);
        self
    }
    pub fn c(mut self, x: f32, y: f32, u: f32, v: f32, r: f32, s: f32) -> Self {
        self.0.cubic_to(x, y, u, v, r, s);
        self
    }
    pub fn z(mut self) -> Path {
        self.0.close();
        self.end()
    }
    pub fn end(self) -> Path {
        self.0
            .finish()
            .expect("finite path with at least two points")
    }
}
pub fn oval(x: f32, y: f32, rx: f32, ry: f32) -> Path {
    PathBuilder::from_oval(
        Rect::from_xywh(x - rx, y - ry, rx * 2., ry * 2.).expect("positive radii"),
    )
    .unwrap()
}
pub fn round(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let r = r.min(w * 0.5).min(h * 0.5);
    let b = r * 0.448;
    path(x + r, y)
        .l(x + w - r, y)
        .c(x + w - b, y, x + w, y + b, x + w, y + r)
        .l(x + w, y + h - r)
        .c(x + w, y + h - b, x + w - b, y + h, x + w - r, y + h)
        .l(x + r, y + h)
        .c(x + b, y + h, x, y + h - b, x, y + h - r)
        .l(x, y + r)
        .c(x, y + b, x + b, y, x + r, y)
        .z()
}

pub fn star(x: f32, y: f32, w: f32, h: f32) -> Path {
    let a = w * 0.24;
    let b = h * 0.24;
    path(x - a, y - b)
        .q(x, y - 1.66 * h, x + a, y - b)
        .q(x + w * 1.66, y, x + a, y + b)
        .q(x, y + 1.66 * h, x - a, y + b)
        .q(x - w * 1.66, y, x - a, y - b)
        .z()
}
pub struct Dye(Shader<'static>);
impl From<Hue> for Dye {
    fn from(h: Hue) -> Self {
        Self(Shader::SolidColor(color(h)))
    }
}
fn stops<const N: usize>(colors: [Hue; N]) -> Vec<GradientStop> {
    colors
        .into_iter()
        .enumerate()
        .map(|(i, c)| GradientStop::new(i as f32 / (N - 1) as f32, color(c)))
        .collect()
}
pub fn linear<const N: usize>(x: f32, y: f32, u: f32, v: f32, colors: [Hue; N]) -> Dye {
    Dye(LinearGradient::new(
        Point::from_xy(x, y),
        Point::from_xy(u, v),
        stops(colors),
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or_else(|| Shader::SolidColor(color(colors[0]))))
}
pub fn radial<const N: usize>(x: f32, y: f32, r: f32, colors: [Hue; N]) -> Dye {
    let p = Point::from_xy(x, y);
    Dye(RadialGradient::new(
        p,
        p,
        r,
        stops(colors),
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or_else(|| Shader::SolidColor(color(colors[0]))))
}
pub fn local(x: f32, y: f32, angle: f32, sx: f32, sy: f32) -> Transform {
    let (s, c) = angle.to_radians().sin_cos();
    Transform::from_row(c * sx, s * sx, -s * sy, c * sy, x, y)
}
/// Rigid joint fills are rasterized lazily in bone-local space. Every joint
/// still receives its continuous world transform on every frame.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Joint {
    Ear,
    Head,
    Bangs,
    Iris,
    Toe,
    Hip,
    Scarf,
    Knot,
    Bell,
    Pin(u8),
    Ruff,
    Wire,
    Tail,
}
#[derive(Default)]
pub(crate) struct Parts {
    pub scale: f32,
    tiles: std::collections::HashMap<Joint, Pixmap>,
}
pub struct Canvas<'a> {
    pub image: &'a mut Pixmap,
    pub matrix: Transform,
    pub(crate) parts: Option<&'a mut Parts>,
}
impl<'a> Canvas<'a> {
    pub fn new(image: &'a mut Pixmap, scale: f32) -> Self {
        Self {
            image,
            matrix: Transform::from_scale(scale, scale),
            parts: None,
        }
    }
    pub(crate) fn joint(
        &mut self,
        key: Joint,
        rect: [f32; 4],
        paint: impl FnOnce(&mut Canvas<'_>),
    ) {
        self.flex(key, rect, paint, |_| [0., 0.]);
    }
    pub(crate) fn flex(
        &mut self,
        key: Joint,
        rect: [f32; 4],
        paint: impl FnOnce(&mut Canvas<'_>),
        offset: impl Fn(f32) -> [f32; 2],
    ) {
        let Some(parts) = &mut self.parts else {
            paint(self);
            return;
        };
        let res = (parts.scale * 1.52).clamp(1.0, 2.8);
        let [x, y, w, h] = rect;
        let tile = parts.tiles.entry(key).or_insert_with(|| {
            let mut tile = Pixmap::new((w * res).ceil() as u32, (h * res).ceil() as u32).unwrap();
            let mut layer = Canvas::new(&mut tile, res);
            layer.matrix = layer.matrix.pre_translate(-x, -y);
            paint(&mut layer);
            tile
        });
        let to_screen = self.matrix.pre_concat(local(x, y, 0., 1. / res, 1. / res));
        crate::composite::blit(self.image, tile, to_screen, |row| {
            let [dx, dy] = offset(y + (row + 0.5) / res);
            [dx * res, dy * res]
        });
    }
    pub fn at(&mut self, transform: Transform, draw: impl FnOnce(&mut Self)) {
        let saved = self.matrix;
        self.matrix = saved.pre_concat(transform);
        draw(self);
        self.matrix = saved;
    }
    pub fn fill(&mut self, shape: &Path, shade: impl Into<Dye>) {
        let paint = Paint {
            shader: shade.into().0,
            anti_alias: true,
            ..Paint::default()
        };
        self.image
            .fill_path(shape, &paint, FillRule::Winding, self.matrix, None);
    }
    pub fn stroke(&mut self, shape: &Path, shade: impl Into<Dye>, width: f32) {
        let paint = Paint {
            shader: shade.into().0,
            anti_alias: true,
            ..Paint::default()
        };
        let line = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        self.image
            .stroke_path(shape, &paint, &line, self.matrix, None);
    }
    pub fn art(&mut self, shape: &Path, shade: impl Into<Dye>, edge: Hue, width: f32) {
        self.fill(shape, shade);
        self.stroke(shape, edge, width);
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, shade: impl Into<Dye>) {
        self.fill(&oval(x, y, r, r), shade)
    }
    pub fn haze(&mut self, x: f32, y: f32, rx: f32, ry: f32, tint: Hue, intensity: f32) {
        if intensity < 0.005 {
            return;
        }
        self.at(local(x, y, 0., 1., ry / rx), |s| {
            s.dot(
                0.,
                0.,
                rx,
                radial(
                    0.,
                    0.,
                    rx,
                    [
                        alpha(tint, intensity),
                        alpha(tint, intensity * 0.55),
                        alpha(tint, 0.),
                    ],
                ),
            )
        });
    }
}
