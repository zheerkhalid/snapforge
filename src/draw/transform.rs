//! Keeping annotations on the picture when its geometry changes: rotate, flip, resize, crop,
//! a larger canvas, a strip cut out or put in.
//!
//! The editor changes the pixels itself and describes what happened as a [`Geometry`];
//! [`transform`] moves one object the same way. Undo does not calculate back: it restores
//! the objects as they were, so nothing drifts.
//!
//! Everything turns with the picture, but text is never mirrored, so it can still be read,
//! and the number in a step marker stays upright.

use super::edit::frame;
use super::model::*;
use super::path;
use super::render::text::text_geom;

/// What happened to the picture, in image pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Geometry {
    /// Everything moved (crop, more or less canvas on the left or top).
    Move {
        dx: f32,
        dy: f32,
    },
    Scale {
        sx: f32,
        sy: f32,
    },
    /// Mirrored left to right: `x` becomes `sum - x` (`sum` = the width for a whole picture).
    FlipH {
        sum: f32,
    },
    /// Mirrored top to bottom: `y` becomes `sum - y`.
    FlipV {
        sum: f32,
    },
    /// Turned clockwise by `deg`; the centres of the old and the new picture coincide.
    Rotate {
        deg: f32,
        from: Pt,
        to: Pt,
    },
    /// A strip of `size` was put in at `at` (rows, or columns when `vertical`).
    InsertBand {
        vertical: bool,
        at: f32,
        size: f32,
    },
    /// The strip `at..at + size` was cut out.
    RemoveBand {
        vertical: bool,
        at: f32,
        size: f32,
    },
}

/// Smallest blur after scaling down: a block or radius under this would no longer hide anything.
const MIN_BLUR: f32 = 3.0;

impl Geometry {
    /// Turn a `src`-sized picture by `deg` into an `out`-sized one.
    pub fn rotate(deg: f32, src: (u32, u32), out: (u32, u32)) -> Self {
        let c = |s: (u32, u32)| Pt::new(s.0 as f32 / 2.0, s.1 as f32 / 2.0);
        Geometry::Rotate { deg, from: c(src), to: c(out) }
    }

    /// Number of clockwise quarter turns, or `None` for any other angle.
    fn quarters(deg: f32) -> Option<u8> {
        let a = deg.rem_euclid(360.0);
        [0.0f32, 90.0, 180.0, 270.0, 360.0].iter().position(|q| (a - q).abs() < 1e-4).map(|i| (i % 4) as u8)
    }

    /// Turned by something else than quarter turns: upright boxes no longer fit.
    fn is_slanted(&self) -> bool {
        matches!(self, Geometry::Rotate { deg, .. } if Self::quarters(*deg).is_none())
    }

    /// Where the spot `p` of the old picture is now.
    pub fn point(&self, p: Pt) -> Pt {
        match *self {
            Geometry::Move { dx, dy } => Pt::new(p.x + dx, p.y + dy),
            Geometry::Scale { sx, sy } => Pt::new(p.x * sx, p.y * sy),
            Geometry::FlipH { sum } => Pt::new(sum - p.x, p.y),
            Geometry::FlipV { sum } => Pt::new(p.x, sum - p.y),
            Geometry::Rotate { deg, from, to } => {
                let (s, c) = match Self::quarters(deg) {
                    Some(0) => (0.0, 1.0),
                    Some(1) => (1.0, 0.0),
                    Some(2) => (0.0, -1.0),
                    Some(_) => (-1.0, 0.0),
                    None => deg.to_radians().sin_cos(),
                };
                let d = p - from;
                Pt::new(to.x + d.x * c - d.y * s, to.y + d.x * s + d.y * c)
            }
            Geometry::InsertBand { vertical, at, size } => {
                let m = |v: f32| if v >= at { v + size } else { v };
                if vertical {
                    Pt::new(m(p.x), p.y)
                } else {
                    Pt::new(p.x, m(p.y))
                }
            }
            Geometry::RemoveBand { vertical, at, size } => {
                let m = |v: f32| if v >= at + size { v - size } else { v.min(at) };
                if vertical {
                    Pt::new(m(p.x), p.y)
                } else {
                    Pt::new(p.x, m(p.y))
                }
            }
        }
    }

    /// The upright box around `r` in the new picture.
    fn rect(&self, r: RectF) -> RectF {
        match *self {
            Geometry::Move { dx, dy } => r.translate(Pt::new(dx, dy)),
            _ => RectF::bounding(&r.corners().map(|p| self.point(p))),
        }
    }

    /// `r` with its size kept, moved with its centre.
    fn carried(&self, r: RectF) -> RectF {
        let c = r.center();
        r.translate(self.point(c) - c)
    }

    /// The new direction of `deg` (clockwise, 0 = right).
    fn angle(&self, deg: f32) -> f32 {
        let a = match self {
            Geometry::FlipH { .. } => 180.0 - deg,
            Geometry::FlipV { .. } => -deg,
            Geometry::Rotate { deg: turn, .. } => deg + turn,
            _ => return deg,
        };
        super::edit::normalize_deg(a)
    }

    /// Factors for (lengths such as a line width, text and its box).
    fn factors(&self) -> (f32, f32) {
        match *self {
            // Text takes the smaller one, so it still fits its box after an uneven resize.
            Geometry::Scale { sx, sy } => ((sx * sy).sqrt(), sx.min(sy)),
            _ => (1.0, 1.0),
        }
    }
}

/// Move `obj` the way the picture under it moved.
pub fn transform(obj: &mut Object, g: &Geometry) {
    let was = frame(obj);
    if let Geometry::RemoveBand { vertical, at, size } = *g {
        let (a, b) = if vertical { (was.x, was.right()) } else { (was.y, was.bottom()) };
        if a >= at && b <= at + size {
            // What it marked is gone. Keep it, whole, at the cut.
            let d = at - (a + b) / 2.0;
            let (dx, dy) = if vertical { (d, 0.0) } else { (0.0, d) };
            return transform(obj, &Geometry::Move { dx, dy });
        }
    }
    let (k, kt) = g.factors();
    if g.is_slanted() {
        slant(obj);
    }
    match &mut obj.kind {
        Kind::Text(t) => transform_text(t, &obj.style, g, kt),
        Kind::Line(l) => {
            map(&mut l.points, g);
            let quarter =
                matches!(g, Geometry::Rotate { deg, .. } if Geometry::quarters(*deg).is_some_and(|q| q % 2 == 1));
            if quarter {
                l.kind = match l.kind {
                    LineKind::ElbowH => LineKind::ElbowV,
                    LineKind::ElbowV => LineKind::ElbowH,
                    other => other,
                };
            }
        }
        Kind::Shape(s) => {
            s.rect = g.rect(s.rect);
            map(&mut s.points, g);
            if s.kind == ShapeKind::Polygon && !s.points.is_empty() {
                s.rect = RectF::bounding(&s.points);
            }
            s.radius *= k;
            s.facing = facing(s.facing, g);
        }
        Kind::Highlight(h) => {
            h.rect = g.rect(h.rect);
            map(&mut h.points, g);
            h.radius *= k;
            h.indent *= k;
            h.blur_outside *= k;
        }
        Kind::Magnifier(m) => {
            let keep_size = g.is_slanted() || matches!(g, Geometry::InsertBand { .. } | Geometry::RemoveBand { .. });
            let place = |r: RectF| if keep_size { g.carried(r) } else { g.rect(r) };
            (m.source, m.target) = (place(m.source), place(m.target));
        }
        Kind::Step(s) => {
            s.center = g.point(s.center);
            s.size *= k;
            s.angle = g.angle(s.angle);
        }
        Kind::Emoji(e) => transform_frame(&mut e.frame, g),
        Kind::Sticker(s) => transform_frame(&mut s.frame, g),
        Kind::Image(p) => transform_frame(&mut p.frame, g),
        Kind::Cursor(c) => transform_frame(&mut c.frame, g),
        Kind::Blur(b) => {
            b.rect = g.rect(b.rect);
            b.strength = (b.strength * k).max(MIN_BLUR.min(b.strength));
        }
        Kind::Eraser(e) => {
            map(&mut e.points, g);
            e.radius *= k;
        }
        // The middle of the pixel: its edge could land on the pixel next to it.
        Kind::Fill(f) => f.at = g.point(Pt::new(f.at.x.floor() + 0.5, f.at.y.floor() + 0.5)),
        Kind::Pencil(p) => map(&mut p.points, g),
    }
    if let Geometry::Scale { sx, sy } = *g {
        let st = &mut obj.style;
        st.width *= k;
        st.font.size = (st.font.size * kt).clamp(1.0, Font::MAX_SIZE);
        if let Some(o) = &mut st.outline {
            o.width *= k;
        }
        if let Some(s) = &mut st.shadow {
            s.dx *= sx;
            s.dy *= sy;
            s.blur *= k;
        }
        // A frame that grew to fit its text turns around another centre than its box.
        let now = frame(obj).center();
        if let Kind::Text(Text { rotation, rect, flow, .. }) = &mut obj.kind {
            if *rotation != 0.0 && !matches!(flow, TextFlow::Path { .. }) {
                *rect = rect.translate(g.point(was.center()) - now);
            }
        }
    }
}

fn map(points: &mut [Pt], g: &Geometry) {
    points.iter_mut().for_each(|p| *p = g.point(*p));
}

/// Before a turn by any other angle than quarter turns: upright shapes become ones that can
/// lie at an angle. What cannot (a blur, a highlight with a dimmed surrounding) gets the
/// upright box around it, so a blur still covers everything it covered. A bracket becomes a
/// line and loses its fill.
fn slant(obj: &mut Object) {
    let st = &mut obj.style;
    let new = match &mut obj.kind {
        Kind::Shape(s) if s.kind != ShapeKind::Polygon => {
            let bracket = matches!(s.kind, ShapeKind::CurlyBracket | ShapeKind::SquareBracket);
            let outline = super::render::shape_outline(s, !bracket);
            let mut points = outline.and_then(|p| path::flatten_path(&p, 0.25).into_iter().next()).unwrap_or_default();
            path::dedup(&mut points);
            if points.len() < 2 {
                return;
            }
            if bracket {
                Kind::Line(Line { kind: LineKind::Polyline, points, ..Line::default() })
            } else {
                if points.first().zip(points.last()).is_some_and(|(a, b)| a.dist(*b) < 1e-2) {
                    points.pop();
                }
                Kind::Shape(Shape { kind: ShapeKind::Polygon, points, radius: 0.0, ..s.clone() })
            }
        }
        Kind::Line(l) if matches!(l.kind, LineKind::ElbowH | LineKind::ElbowV) => {
            l.points = path::line_spine(l.kind, &l.points, 0.25);
            l.kind = LineKind::Polyline;
            return;
        }
        Kind::Highlight(h)
            if h.shape != HighlightShape::Line
                && h.blur_outside <= 0.0
                && h.dim_outside <= 0.0
                && !h.rect.is_empty() =>
        {
            // A pen stroke along the long side (its round ends stay inside the box).
            let (r, c) = (h.rect, h.rect.center());
            let pen = r.w.min(r.h);
            let half = (r.w.max(r.h) - pen) / 2.0;
            let d = if r.w >= r.h { Pt::new(half, 0.0) } else { Pt::new(0.0, half) };
            if half < 1.0 {
                return;
            }
            h.points = vec![c - d, c + d];
            h.shape = HighlightShape::Line;
            st.width = pen;
            return;
        }
        Kind::Blur(b) => {
            b.ellipse = false;
            return;
        }
        _ => return,
    };
    obj.kind = new;
}

fn transform_text(t: &mut Text, st: &Style, g: &Geometry, k: f32) {
    if let TextFlow::Path { points, .. } = &mut t.flow {
        let ltr = |p: &[Pt]| p.first().zip(p.last()).map_or(0.0, |(a, b)| b.x - a.x);
        let before = ltr(points);
        map(points, g);
        // Mirrored: run the other way, so it reads from left to right again.
        if matches!(g, Geometry::FlipH { .. } | Geometry::FlipV { .. }) && before > 0.5 && ltr(points) < -0.5 {
            points.reverse();
        }
        t.rect = g.carried(t.rect);
        return;
    }
    if let Geometry::Scale { .. } = g {
        let mut f = Frame { rect: t.rect, rotation: t.rotation, ..Frame::default() };
        transform_frame(&mut f, g);
        t.rect = f.rect;
        t.padding *= k;
        t.radius *= k;
    } else {
        // The middle of what is visible stays on its spot: without a box that is the text
        // itself, which can be much narrower than its frame.
        let geom = text_geom(t, st);
        let centre = geom.frame.center();
        let seen = if t.boxed == TextBox::None { Pt::new(geom.ink.center().x, centre.y) } else { centre };
        let turned = |deg: f32| (seen - centre).rotate_around(Pt::default(), deg);
        let spot = g.point(centre + turned(t.rotation));
        t.rotation = match g {
            Geometry::FlipH { .. } | Geometry::FlipV { .. } => -t.rotation,
            _ => g.angle(t.rotation),
        };
        t.rect = t.rect.translate(spot - turned(t.rotation) - centre);
    }
    if let Some(tail) = &mut t.tail {
        tail.tip = g.point(tail.tip);
        tail.width *= k;
    }
    if let (TextFlow::Arc { bend }, Geometry::FlipV { .. }) = (&mut t.flow, g) {
        *bend = -*bend;
    }
}

fn transform_frame(f: &mut Frame, g: &Geometry) {
    match *g {
        Geometry::Scale { sx, sy } => {
            let c = g.point(f.rect.center());
            // Along the turned sides (an uneven resize would slant them).
            let (s, co) = f.rotation.to_radians().sin_cos();
            let kw = (co * sx).hypot(s * sy);
            let kh = (s * sx).hypot(co * sy);
            f.rect = RectF::from_center(c, f.rect.w * kw, f.rect.h * kh);
        }
        _ => {
            f.rect = g.carried(f.rect);
            match g {
                Geometry::FlipH { .. } => {
                    f.rotation = -f.rotation;
                    f.flip_h = !f.flip_h;
                }
                Geometry::FlipV { .. } => {
                    f.rotation = -f.rotation;
                    f.flip_v = !f.flip_v;
                }
                Geometry::Rotate { .. } => f.rotation = g.angle(f.rotation),
                _ => {}
            }
        }
    }
}

fn facing(side: Side, g: &Geometry) -> Side {
    let turn = |s: Side| match s {
        Side::Left => Side::Top,
        Side::Top => Side::Right,
        Side::Right => Side::Bottom,
        Side::Bottom => Side::Left,
    };
    match (g, side) {
        (Geometry::FlipH { .. }, Side::Left) => Side::Right,
        (Geometry::FlipH { .. }, Side::Right) => Side::Left,
        (Geometry::FlipV { .. }, Side::Top) => Side::Bottom,
        (Geometry::FlipV { .. }, Side::Bottom) => Side::Top,
        (Geometry::Rotate { deg, .. }, s) => (0..Geometry::quarters(*deg).unwrap_or(0)).fold(s, |s, _| turn(s)),
        (_, s) => s,
    }
}
