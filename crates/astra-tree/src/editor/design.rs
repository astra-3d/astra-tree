//! The look that Astra Tree shares with Astra Terrain, where this file comes from: sizes of the
//! window's areas and the text styles between the theme's four. The colours of generators and
//! the mark of the application are its own.
use super::icons;
use astra::render::Border;
use astra::style::{EditorTones, Styles};
use astra::ui::PaintCx;
use astra::widgets::{Icon, TextCache};
use astra::{Color, FontWeight, Point, Rect, TextStyle};
use std::rc::Rc;
use tree_model::Kind;

/// How a kind of generator looks.
pub struct Appearance {
    pub icon: Icon,
    /// Its name in the library, and its cards' title bars.
    pub accent: Color,
    pub title: Color,
}
/// The look of a kind.
pub const fn look(kind: Kind) -> Appearance {
    let (icon, accent, title) = match kind {
        Kind::Tree => (icons::GROUND, 0xD3A979, 0x7A4E2A),
        Kind::Branch => (icons::BRANCH, 0xE2B071, 0x8A5226),
        Kind::Vine => (icons::VINE, 0xC9C16B, 0x68631F),
        Kind::Frond => (icons::FROND, 0x79D0C0, 0x1F6E62),
        Kind::Leaf => (icons::LEAF, 0x8BCE94, 0x3B744B),
        Kind::Blob => (icons::BLOB, 0xC3A6E8, 0x674A92),
        Kind::Canopy => (icons::CANOPY, 0xB5D65C, 0x55701C),
        Kind::Cap => (icons::CAP, 0xE3C08F, 0x7D5F34),
        Kind::Knot => (icons::KNOT, 0xE59A86, 0x85402F),
        Kind::Shell => (icons::SHELL, 0xA9C77A, 0x4E6A26),
        Kind::Fin => (icons::FIN, 0xF0B6C1, 0x8A3F52),
        Kind::Zone => (icons::ZONE, 0x8FC1F0, 0x2F5F92),
        Kind::Reference => (icons::REFERENCE, 0xB8C0CC, 0x4C5563),
        Kind::Mesh => (icons::MESH, 0xE6C15A, 0x7A5C10),
    };
    Appearance {
        icon,
        accent: Color::from_hex(accent),
        title: Color::from_hex(title),
    }
}
/// The colour of links, by which a generator grows on another.
pub const GROWTH: Color = Color::from_hex(0xA6DC69);

/// Sizes that differ between a wide window and a small one.
#[derive(Clone, Copy, PartialEq)]
pub struct Sizes {
    pub compact: bool,
    pub toolbar: f32,
    pub library: f32,
    pub details: f32,
    pub tree_row: f32,
    pub row: f32,
    pub section: f32,
    pub label: f32,
}
pub const WIDE: Sizes = Sizes {
    compact: false,
    toolbar: 46.,
    library: 248.,
    details: 352.,
    tree_row: 26.,
    row: 30.,
    section: 28.,
    label: 180.,
};
pub const COMPACT: Sizes = Sizes {
    compact: true,
    toolbar: 38.,
    library: 200.,
    details: 304.,
    tree_row: 24.,
    row: 26.,
    section: 26.,
    label: 158.,
};
/// Below this width the small sizes apply.
pub const ROOMY: f32 = 1500.;
pub const DOCK: f32 = 28.;
pub const STATUS: f32 = 24.;
pub const GAP: f32 = 4.;

/// Text styles: size, weight and line height.
#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    Small,
    Caption,
    Ui,
    Button,
    Strong,
    Menu,
    Brand,
}
impl Face {
    pub fn style(self, styles: &Styles) -> TextStyle {
        let (size, weight) = match self {
            Face::Small => (11., 450.),
            Face::Caption => (11., 550.),
            Face::Ui => (12., 450.),
            Face::Button => (12., 520.),
            Face::Strong => (12., 600.),
            Face::Menu => (13., 480.),
            Face::Brand => (13., 660.),
        };
        let body = styles.theme.typography.body.clone();
        body.with_size(size).with_weight(FontWeight::new(weight))
    }
}

/// Which part of a text stands at its x.
#[derive(Clone, Copy, PartialEq)]
pub enum At {
    Start,
    Middle,
    End,
}

/// Laid-out texts of a painted part, in the order they are drawn.
#[derive(Default)]
pub struct Texts {
    caches: Vec<TextCache>,
}
impl Texts {
    fn at(&mut self, slot: usize) -> &mut TextCache {
        if self.caches.len() <= slot {
            self.caches.resize_with(slot + 1, TextCache::default);
        }
        &mut self.caches[slot]
    }
}

/// Draws with the design's text styles and icons.
pub struct Pen<'a, 'b> {
    pub cx: &'a mut PaintCx<'b>,
    pub styles: Rc<Styles>,
    pub tones: EditorTones,
    texts: &'a mut Texts,
    next: usize,
}
impl<'a, 'b> Pen<'a, 'b> {
    pub fn new(cx: &'a mut PaintCx<'b>, texts: &'a mut Texts) -> Self {
        let styles = cx.styles();
        Self {
            tones: EditorTones::resolve(&styles),
            styles,
            cx,
            texts,
            next: 0,
        }
    }
    pub fn rect(&self) -> Rect {
        self.cx.rect()
    }
    pub fn ink(&self) -> Color {
        self.styles.palette.anchors.text
    }
    pub fn bright(&self) -> Color {
        self.styles.palette.text_strong
    }
    pub fn dim(&self) -> Color {
        self.styles.palette.anchors.text_muted
    }
    pub fn fill(&mut self, r: Rect, radius: f32, color: Color) {
        self.cx.list().fill_rounded_rect(r, radius, color);
    }
    pub fn frame(&mut self, r: Rect, radius: f32, fill: Color, edge: Color) {
        let border = Some(Border::new(1., edge));
        self.cx.list().rounded_rect(r, radius, fill, border);
    }
    pub fn separator(&mut self, x: f32, y: f32, height: f32) {
        let r = Rect::from_xywh(x, (y - height / 2.).round(), 1., height);
        self.cx.list().fill_rect(r, self.tones.divider);
    }
    pub fn dot(&mut self, x: f32, y: f32, radius: f32, color: Color) {
        let r = Rect::from_xywh(x - radius, y - radius, 2. * radius, 2. * radius);
        self.fill(r, radius, color);
    }
    /// The strip at the top of a dock, with its name on a tab of this width.
    pub fn dock(&mut self, r: Rect, name: &str, icon: Icon, tab: f32) {
        let tones = self.tones;
        let panel = self.styles.palette.anchors.surface;
        self.fill(r, 0., tones.recess);
        self.fill(Rect::from_xywh(r.x(), r.y(), tab, r.height()), 3., panel);
        self.fill(
            Rect::from_xywh(r.x() + 2., r.y(), tab - 4., 2.),
            0.,
            tones.line,
        );
        let y = r.y() + DOCK / 2.;
        let (ink, bright) = (self.ink(), self.bright());
        self.icon(icon, r.x() + 16., y, 16., ink);
        self.text(r.x() + 31., y, name, Face::Strong, bright);
    }
    /// `icon` centred on a point.
    pub fn icon(&mut self, icon: Icon, x: f32, y: f32, size: f32, color: Color) {
        let r = Rect::from_xywh(x - size / 2., y - size / 2., size, size);
        icon.paint(self.cx.list(), r, color);
    }
    /// Writes `text` with its middle on the line `y`. Returns its width.
    pub fn text(&mut self, x: f32, y: f32, text: &str, face: Face, color: Color) -> f32 {
        self.write((x, y), f32::INFINITY, text, face, color, At::Start)
    }
    pub fn text_at(&mut self, at: At, x: f32, y: f32, text: &str, face: Face, color: Color) -> f32 {
        self.write((x, y), f32::INFINITY, text, face, color, at)
    }
    /// Cut with an ellipsis where it does not fit in `width`.
    pub fn fit(&mut self, x: f32, y: f32, width: f32, text: &str, face: Face, color: Color) {
        self.write((x, y), width, text, face, color, At::Start);
    }
    fn write(
        &mut self,
        (x, y): (f32, f32),
        width: f32,
        text: &str,
        face: Face,
        color: Color,
        at: At,
    ) -> f32 {
        let style = face.style(&self.styles);
        let cache = self.texts.at(self.next);
        self.next += 1;
        let layout = if width.is_finite() {
            cache.get_elided(self.cx.fonts(), text, &style, width.max(0.))
        } else {
            cache.get(self.cx.fonts(), text, &style)
        };
        let wide = layout.size().width;
        let x = match at {
            At::Start => x,
            At::Middle => x - wide / 2.,
            At::End => x - wide,
        };
        // The specification puts the baseline 0.35 of the size below the middle.
        let baseline = y.round() + (style.size * 0.35).round();
        let origin = Point::new(x, baseline - layout.first_baseline());
        self.cx.list().text(origin, &layout, color);
        wide
    }
    /// The mark of the application: a conifer behind a round crown, 24 by 20.
    pub fn logo(&mut self, x: f32, y: f32) {
        const FAR: [(f32, f32); 9] = [
            (8., 1.),
            (13., 8.),
            (11., 8.),
            (15., 14.),
            (9.2, 14.),
            (9.2, 18.),
            (6.8, 18.),
            (6.8, 14.),
            (1., 14.),
        ];
        const STEM: [(f32, f32); 4] = [(16.2, 11.), (18., 11.), (18.4, 18.), (15.8, 18.)];
        self.polygon(Point::new(x, y), &FAR, Color::from_hex(0x4FA36A));
        self.polygon(Point::new(x, y), &STEM, Color::from_hex(0xD3A979));
        self.dot(x + 17., y + 7.5, 5., Color::from_hex(0xB9E67A));
    }
    /// Fills a small shape row by row.
    fn polygon(&mut self, at: Point, points: &[(f32, f32)], color: Color) {
        const STEP: f32 = 0.5;
        let mut y = 0.;
        while y < 20. {
            let middle = y + STEP / 2.;
            let mut cuts: Vec<f32> = Vec::new();
            for (i, &(ax, ay)) in points.iter().enumerate() {
                let (bx, by) = points[(i + 1) % points.len()];
                if (ay <= middle) != (by <= middle) {
                    cuts.push(ax + (middle - ay) / (by - ay) * (bx - ax));
                }
            }
            cuts.sort_by(f32::total_cmp);
            for pair in cuts.as_chunks::<2>().0 {
                let row = Rect::from_xywh(at.x + pair[0], at.y + y, pair[1] - pair[0], STEP);
                self.cx.list().fill_rect(row, color);
            }
            y += STEP;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_can_be_read() {
        for kind in Kind::ALL {
            let look = look(kind);
            assert!(Color::WHITE.contrast(look.title) >= 4.5, "{kind:?}");
            assert!(look.accent.contrast(Color::from_hex(0x303030)) >= 4.5);
        }
    }
}
