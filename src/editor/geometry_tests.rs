//! Annotations stay on the picture when it is rotated, flipped, resized, cropped or gets a
//! border, and one Undo brings back exactly what was there.

use super::annot::layer;
use super::document::Document;
use super::effects::{EffectCtx, EffectRegistry, ParamValue, ParamValues, Scope};
use super::history::{Budget, History};
use super::jobs::EffectTarget;
use super::selection::Selection;
use super::{fx_install, fx_session};
use crate::common::{Image, Rect};
use crate::draw::{self, *};
use crate::effects as fx;
use std::path::PathBuf;

const WHITE: [u8; 4] = [255, 255, 255, 255];
const RED: [u8; 4] = [0, 0, 255, 255];
/// The marked spot: 9 × 9 red pixels.
const SPOT: Rect = Rect { x: 140, y: 30, w: 9, h: 9 };

fn registry() -> EffectRegistry {
    let mut r = EffectRegistry::with_placeholders();
    fx_install::install(&mut r);
    fx_session::install(&mut r);
    r
}

fn picture() -> Image {
    let mut img = Image::filled(200, 120, WHITE);
    img.blit(&Image::filled(SPOT.w as u32, SPOT.h as u32, RED), SPOT.x, SPOT.y);
    img
}

fn doc(img: Image, objects: Vec<Object>) -> Document {
    let mut d = Document::from_file(1, img, PathBuf::from(r"C:\x\a.png"));
    d.history = History::new_sync(Budget::default());
    d.overlay = Some(Box::new(layer::DrawLayer::with_objects(d.image.clone(), objects)));
    d
}

fn objects(d: &Document) -> Vec<Object> {
    layer::layer(d).map(|l| l.objects().to_vec()).unwrap_or_default()
}

fn text(rect: RectF, s: &str) -> Text {
    Text { rect, text: s.into(), padding: 2.0, ..Text::default() }
}

/// One object of every kind that is centred on `c`.
fn around(c: Pt) -> Vec<Object> {
    let r = RectF::from_center(c, 21.0, 15.0);
    let ends = vec![c - Pt::new(9.0, 4.0), c + Pt::new(9.0, 4.0)];
    let frame = Frame::new(r);
    let kinds = vec![
        Kind::Text(text(r, "a")),
        Kind::Text(Text { flow: TextFlow::Path { points: ends.clone(), smooth: false }, ..text(r, "b") }),
        Kind::Line(Line { points: ends.clone(), ..Line::default() }),
        Kind::Line(Line { kind: LineKind::ElbowH, points: ends.clone(), ..Line::default() }),
        Kind::Shape(Shape { rect: r, ..Shape::default() }),
        Kind::Shape(Shape { kind: ShapeKind::Ellipse, rect: r, ..Shape::default() }),
        Kind::Shape(Shape { kind: ShapeKind::CurlyBracket, rect: r, ..Shape::default() }),
        Kind::Shape(Shape { kind: ShapeKind::Polygon, rect: r, points: r.corners().to_vec(), ..Shape::default() }),
        Kind::Highlight(Highlight { rect: r, ..Highlight::default() }),
        Kind::Highlight(Highlight { shape: HighlightShape::Line, points: ends.clone(), ..Highlight::default() }),
        Kind::Magnifier(Magnifier { source: r, target: r, ..Magnifier::default() }),
        Kind::Step(Step { center: c, size: 12.0, ..Step::default() }),
        Kind::Emoji(Emoji { frame, text: "x".into() }),
        Kind::Sticker(Sticker { frame, ..Sticker::default() }),
        Kind::Image(Picture { frame, ..Picture::default() }),
        Kind::Cursor(Cursor { frame, ..Cursor::default() }),
        Kind::Blur(Blur { rect: r, ..Blur::default() }),
        Kind::Eraser(Eraser { points: ends.clone(), ..Eraser::default() }),
        Kind::Fill(Fill { at: c, ..Fill::default() }),
        Kind::Pencil(Pencil { points: ends }),
    ];
    kinds
        .into_iter()
        .enumerate()
        .map(|(i, k)| {
            Object::new(
                i as u64 + 1,
                k,
                Style { font: Font { size: 6.0, align: TextAlign::Center, ..Font::default() }, ..Style::default() },
            )
        })
        .collect()
}

/// Middle of the red spot.
fn spot(img: &Image) -> Pt {
    let (mut n, mut sx, mut sy) = (0.0f64, 0.0, 0.0);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.pixel(x, y);
            if p[2] > 150 && p[1] < 110 && p[0] < 110 {
                n += 1.0;
                sx += x as f64 + 0.5;
                sy += y as f64 + 0.5;
            }
        }
    }
    assert!(n > 0.0, "the marked spot is gone");
    Pt::new((sx / n) as f32, (sy / n) as f32)
}

fn run(r: &EffectRegistry, d: &mut Document, id: &str, set: &[(&'static str, ParamValue)]) -> bool {
    run_moving(r, d, id, set).0
}

/// (something changed, the effect moves the content)
fn run_moving(r: &EffectRegistry, d: &mut Document, id: &str, set: &[(&'static str, ParamValue)]) -> (bool, bool) {
    let def = r.get(id).unwrap_or_else(|| panic!("{id}"));
    let mut v = ParamValues::defaults(def.params.as_deref().unwrap_or(&[]));
    set.iter().for_each(|(k, x)| v.set(k, x.clone()));
    let ctx = EffectCtx { scale: 1.0, preview: false, background: WHITE };
    let (src, target) = match (&d.selection, def.scope) {
        (Some(s), Scope::SelectionOrImage) => (d.image.crop(s.bounds), EffectTarget::Region(s.bounds, s.mask.clone())),
        _ => ((*d.image).clone(), EffectTarget::Whole),
    };
    let out = (def.apply)(&src, &v, &ctx);
    let g = def.geometry.as_ref().and_then(|g| g((src.width, src.height), (out.width, out.height), &v, &ctx));
    (layer::commit_effect(d, id, target, out, g), g.is_some())
}

type Op = (&'static str, Vec<(&'static str, ParamValue)>);

/// Every operation that moves the picture's content, with different settings.
fn operations() -> Vec<Op> {
    use ParamValue::*;
    let plain = |id| (id, Vec::new());
    vec![
        ("image.resize", vec![("percent", Float(60.0))]),
        plain("image.resize_50"),
        plain("image.resize_200"),
        ("image.canvas_size", vec![("width", Int(261)), ("height", Int(190))]),
        ("image.canvas_size", vec![("width", Int(171)), ("height", Int(91))]),
        ("image.expand_canvas", vec![("left", Int(33)), ("top", Int(7))]),
        plain("image.rotate_left"),
        plain("image.rotate_right"),
        plain("image.rotate_180"),
        ("image.rotate", vec![("angle", Float(90.0))]),
        ("image.rotate", vec![("angle", Float(-33.0))]),
        ("image.rotate", vec![("angle", Float(4.0))]),
        plain("image.flip_h"),
        plain("image.flip_v"),
        // A plain backdrop: some gradients are as red as the marked spot.
        ("effects.beautify", vec![("backdrop", Choice(fx::GRADIENTS.len()))]),
        (
            "effects.beautify",
            vec![("backdrop", Choice(fx::GRADIENTS.len())), ("ratio", Choice(5)), ("padding", Int(11))],
        ),
        plain("effects.shadow"),
        ("effects.shadow", vec![("offset_x", Int(-60)), ("offset_y", Int(40))]),
        ("effects.frame", vec![("width", Int(13))]),
        plain("effects.torn_edge"),
        ("effects.torn_edge", vec![("shadow", Bool(false))]),
        plain("effects.reflection"),
        ("effects.caption", vec![("position", Choice(0))]),
        ("effects.caption", vec![("position", Choice(0)), ("border", Choice(2)), ("border_width", Int(9))]),
        ("effects.caption", vec![("position", Choice(1)), ("border", Choice(2)), ("border_width", Int(9))]),
        ("effects.caption", vec![("text", Text(String::new())), ("position", Choice(0))]),
    ]
}

/// The first misplaced objects, as text (empty: all on the spot).
fn misplaced(d: &Document, what: &str) -> Vec<String> {
    let at = spot(&d.image);
    let mut out = Vec::new();
    for o in objects(d) {
        let mut middles = vec![draw::edit::frame(&o).center()];
        let mut limit = 1.5;
        if let Kind::Line(l) = &o.kind {
            // The box around a slanted L or bracket is not centred on it: take the ends.
            middles = vec![l.points[0].lerp(l.points[l.points.len() - 1], 0.5)];
            limit = if l.points.len() > 3 { 11.0 } else { limit };
        }
        if let Kind::Magnifier(m) = &o.kind {
            middles.push(m.source.center());
        }
        for c in middles {
            if c.dist(at) > limit {
                out.push(format!("{what}: {} at {c:?}, spot at {at:?}", o.kind.name()));
            }
        }
    }
    out
}

fn assert_all_in_place(bad: Vec<String>) {
    assert!(
        bad.is_empty(),
        "{} misplaced:\n{}",
        bad.len(),
        bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn annotations_stay_on_the_spot_they_mark() {
    let r = registry();
    let mut bad = Vec::new();
    for (id, set) in operations() {
        let img = picture();
        let c = spot(&img);
        let mut d = doc(img, around(c));
        run(&r, &mut d, id, &set);
        bad.extend(misplaced(&d, &format!("{id} {set:?}")));
    }
    assert_all_in_place(bad);
}

#[test]
fn no_effect_that_changes_the_size_is_forgotten() {
    // A new effect that changes the size must say how the content moves (or stay in the
    // corner, like the reflection).
    let r = registry();
    for def in r.iter() {
        let v = ParamValues::defaults(def.params.as_deref().unwrap_or(&[]));
        let ctx = EffectCtx { scale: 1.0, preview: false, background: WHITE };
        let out = (def.apply)(&picture(), &v, &ctx);
        let ok = (out.width, out.height) == (200, 120) || def.geometry.is_some() || def.id == "effects.reflection";
        assert!(ok, "{} changes the size but does not move the annotations", def.id);
    }
}

#[test]
fn crop_and_canvas_edges_keep_annotations_in_place() {
    let mut bad = Vec::new();
    let c = spot(&picture());
    let mut d = doc(picture(), around(c));
    d.set_selection(Selection::rect(Rect::new(101, 13, 80, 60)));
    assert!(layer::crop(&mut d));
    bad.extend(misplaced(&d, "crop"));
    for b in [Rect::new(-31, -17, 260, 150), Rect::new(20, 10, 150, 100)] {
        let mut d = doc(picture(), around(c));
        assert!(layer::resize_canvas(&mut d, b, WHITE));
        bad.extend(misplaced(&d, &format!("canvas {b:?}")));
    }
    assert_all_in_place(bad);
}

#[test]
fn strips_put_in_or_cut_out_move_what_is_behind_them() {
    let mut bad = Vec::new();
    for (orientation, position) in
        [(fx::Orientation::Horizontal, 5), (fx::Orientation::Vertical, 60), (fx::Orientation::Vertical, 170)]
    {
        let p = fx::StripParams { orientation, position, size: 14, ..Default::default() };
        let (vertical, at, size) = (orientation == fx::Orientation::Vertical, position as f32, 14.0);
        for insert in [true, false] {
            let img = picture();
            let c = spot(&img);
            let mut d = doc(img, around(c));
            let (out, g) = if insert {
                (fx::insert_strip(&d.image, &p), Geometry::InsertBand { vertical, at, size })
            } else {
                (fx::remove_strip(&d.image, &p), Geometry::RemoveBand { vertical, at, size })
            };
            assert!(layer::commit_effect(&mut d, "Strip", EffectTarget::Whole, out, Some(g)));
            bad.extend(misplaced(&d, &format!("strip insert={insert} {orientation:?} {position}")));
        }
    }
    assert_all_in_place(bad);
}

#[test]
fn sizes_and_text_scale_with_the_picture() {
    let r = registry();
    let c = Pt::new(100.0, 60.0);
    let st = Style {
        width: 6.0,
        font: Font { size: 20.0, ..Font::default() },
        outline: Some(Outline { width: 4.0, ..Outline::default() }),
        shadow: Some(Shadow { dx: 8.0, dy: 4.0, blur: 10.0, ..Shadow::default() }),
        ..Style::default()
    };
    let words = "The quick brown fox jumps over the lazy dog and runs away from the picture";
    let t = Text {
        padding: 8.0,
        radius: 12.0,
        boxed: TextBox::Rounded,
        ..text(RectF::new(10.0, 10.0, 150.0, 60.0), words)
    };
    let objs = vec![
        Object::new(1, Kind::Text(t), st.clone()),
        Object::new(2, Kind::Step(Step { center: c, size: 32.0, ..Step::default() }), st.clone()),
        Object::new(3, Kind::Eraser(Eraser { points: vec![c], radius: 10.0, background: None }), st.clone()),
        Object::new(
            4,
            Kind::Blur(Blur { rect: RectF::from_center(c, 40.0, 20.0), strength: 8.0, ..Blur::default() }),
            st,
        ),
    ];
    let lines = |o: &Object| match &o.kind {
        Kind::Text(t) => draw::render::text::text_geom(t, &o.style).layout.line_count,
        _ => 0,
    };
    for (id, k) in [("image.resize_50", 0.5f32), ("image.resize_200", 2.0), ("image.resize_75", 0.75)] {
        let mut d = doc(Image::filled(400, 200, WHITE), objs.clone());
        assert!(run(&r, &mut d, id, &[]));
        let o = objects(&d);
        for x in &o {
            assert_eq!(x.style.width, 6.0 * k, "{id}");
            assert_eq!(x.style.outline.map(|o| o.width), Some(4.0 * k));
            assert_eq!(x.style.shadow.map(|s| (s.dx, s.dy, s.blur)), Some((8.0 * k, 4.0 * k, 10.0 * k)));
            assert_eq!(x.style.font.size, 20.0 * k);
        }
        let Kind::Text(t) = &o[0].kind else { panic!() };
        assert_eq!((t.rect.w, t.padding, t.radius), (150.0 * k, 8.0 * k, 12.0 * k));
        assert_eq!(lines(&o[0]), lines(&objs[0]), "{id}: the text breaks into the same lines");
        let Kind::Step(s) = &o[1].kind else { panic!() };
        assert_eq!(s.size, 32.0 * k);
        let Kind::Eraser(e) = &o[2].kind else { panic!() };
        assert_eq!(e.radius, 10.0 * k);
        let Kind::Blur(b) = &o[3].kind else { panic!() };
        assert_eq!((b.rect.w, b.strength), (40.0 * k, 8.0 * k));
    }
}

/// A picture with the whole annotation showcase on it.
fn showcase() -> (Image, Vec<Object>) {
    draw::tests::showcase()
}

fn settle(d: &mut Document) {
    while d.busy() {
        d.poll();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn step(d: &mut Document, n: isize) {
    let mut left = n;
    while left != 0 {
        left = d.step_many(left);
        settle(d);
    }
}

#[test]
fn undo_and_redo_bring_back_the_exact_state() {
    let r = registry();
    let (base, objs) = showcase();
    let small = base.crop(Rect::new(0, 0, 900, 700));
    // Little memory for undo: the older steps are packed and come back from a worker.
    let mut d = doc(small, objs);
    d.history = History::new_sync(Budget { raw: 1 << 20, total: usize::MAX });
    let state = |d: &Document| ((*d.image).clone(), objects(d));
    let mut states = vec![state(&d)];
    let mut names = Vec::new();
    for (id, set) in operations() {
        // Keep the picture from growing without end.
        if d.image.width > 1300 {
            d.set_selection(Selection::rect(Rect::new(37, 21, 800, 600)));
            assert!(layer::crop(&mut d));
            states.push(state(&d));
            names.push("crop");
        }
        let (changed, moves) = run_moving(&r, &mut d, id, &set);
        assert_eq!(changed, state(&d) != states[states.len() - 1], "{id}");
        if changed {
            assert_eq!(objects(&d) != states[states.len() - 1].1, moves, "{id}: annotations");
            states.push(state(&d));
            names.push(id);
        }
    }
    let n = names.len();
    for i in (0..n).rev() {
        step(&mut d, 1);
        assert!(state(&d) == states[i], "undo of {} ({i})", names[i]);
    }
    assert!(!d.can_undo(), "every operation is one step");
    assert!(!d.dirty);
    for i in 0..n {
        step(&mut d, -1);
        assert!(state(&d) == states[i + 1], "redo of {} ({i})", names[i]);
    }
    assert!(!d.can_redo());
    step(&mut d, n as isize);
    assert!(state(&d) == states[0], "all at once");
}

#[test]
fn a_mirrored_even_picture_still_mirrors_its_annotations() {
    // Not one pixel changes, but the arrow on it has to point the other way.
    let r = registry();
    let line = Kind::Line(Line { points: vec![Pt::new(10.0, 10.0), Pt::new(60.0, 40.0)], ..Line::default() });
    let mut d = doc(Image::filled(200, 100, WHITE), vec![Object::new(1, line, Style::default())]);
    let before = objects(&d);
    assert!(run(&r, &mut d, "image.flip_h", &[]));
    let Kind::Line(l) = &objects(&d)[0].kind else { panic!() };
    assert_eq!(l.points, [Pt::new(190.0, 10.0), Pt::new(140.0, 40.0)]);
    step(&mut d, 1);
    assert_eq!(objects(&d), before);
    assert!(!d.can_undo());
}

#[test]
fn flipping_a_selection_moves_only_the_annotations_in_it() {
    let r = registry();
    let c = spot(&picture());
    let mut objs = around(c);
    let n = objs.len() as u64;
    objs.extend(around(Pt::new(40.0, 80.0)).into_iter().map(|o| Object { id: o.id + n, ..o }));
    for id in ["image.flip_h", "image.flip_v"] {
        let mut d = doc(picture(), objs.clone());
        d.set_selection(Selection::rect(Rect::new(100, 0, 90, 80)));
        assert!(run(&r, &mut d, id, &[]));
        let (inside, outside) = objects(&d).into_iter().partition::<Vec<_>, _>(|o| o.id <= n);
        assert!(outside == objs[n as usize..], "{id} moved annotations outside the selection");
        let at = spot(&d.image);
        for o in inside {
            let c = draw::edit::frame(&o).center();
            assert!(c.dist(at) < 1.5, "{id}: {} at {c:?}, spot at {at:?}", o.kind.name());
        }
        step(&mut d, 1);
        assert!(objects(&d) == objs);
    }
}

#[test]
fn a_full_undo_memory_never_keeps_half_a_step() {
    // The pixels and the annotations of one operation are two entries that belong together.
    let r = registry();
    let c = spot(&picture());
    let bytes = 200 * 120 * 4;
    for total in [0, bytes + bytes / 2, bytes * 3] {
        let mut d = doc(picture(), around(c));
        d.history = History::new_sync(Budget { raw: usize::MAX, total });
        for _ in 0..5 {
            assert!(run(&r, &mut d, "image.rotate_right", &[]));
        }
        let mut undone = 0;
        while d.can_undo() {
            step(&mut d, 1);
            undone += 1;
            assert_all_in_place(misplaced(&d, &format!("total {total}, undo {undone}")));
        }
        assert!(undone >= 1, "the newest step can always be undone");
        while d.can_redo() {
            step(&mut d, -1);
            assert_all_in_place(misplaced(&d, &format!("total {total}, redo")));
        }
    }
}

/// Part of the pixels object `o` draws that differ between the two ways of getting there.
fn mismatch(id: &str, base: &Image, o: &Object) -> f32 {
    let def = registry().get(id).cloned().expect("effect");
    let v = ParamValues::defaults(def.params.as_deref().unwrap_or(&[]));
    let ctx = EffectCtx { scale: 1.0, preview: false, background: WHITE };
    let turned = |i: &Image| (def.apply)(i, &v, &ctx);
    let one = std::slice::from_ref(o);
    let opts = RenderOptions::default();
    // Drawn on the picture, then turned together with it: what it should look like.
    let want = turned(&draw::render(base, one, &opts));
    let blank = turned(base);
    let g = def.geometry.as_ref().and_then(|g| g((base.width, base.height), (blank.width, blank.height), &v, &ctx));
    let mut moved = o.clone();
    draw::transform(&mut moved, &g.expect("moves"));
    let got = draw::render(&blank, &[moved], &opts);
    let differs = |a: &Image, b: &Image, limit: i32| {
        let far = |x: &[u8; 4], y: &[u8; 4]| x.iter().zip(y).any(|(p, q)| (*p as i32 - *q as i32).abs() > limit);
        let (a, b) = (a.data.as_chunks::<4>().0, b.data.as_chunks::<4>().0);
        a.iter().zip(b).filter(|(x, y)| far(x, y)).count() as f32
    };
    let ink = differs(&want, &blank, 8).max(differs(&got, &blank, 8)).max(1.0);
    differs(&want, &got, 60) / ink
}

#[test]
fn turned_annotations_look_like_the_turned_picture() {
    let (base, objs) = showcase();
    let mut checked = 0;
    let mut bad = Vec::new();
    for o in &objs {
        // Numbers stay upright on purpose; shadows keep their direction; 3D arrows and these
        // decorations are lit from one side or scattered along the line.
        let upright = matches!(o.kind, Kind::Step(_) | Kind::Sticker(_));
        let one_sided = matches!(&o.kind, Kind::Line(l) if l.decor != LineDecor::Plain
            || [l.start, l.end].contains(&ArrowHead::ThreeD));
        if upright || one_sided {
            continue;
        }
        let mut o = o.clone();
        o.style.shadow = None;
        checked += 1;
        // Only the part of the sheet around the object (quick enough for a debug build).
        let b = draw::bounds(&o).inflate(24.0);
        let around = Rect::new(b.x as i32, b.y as i32, b.w as i32 | 1, b.h as i32 & !1).intersect(&base.bounds());
        draw::transform(&mut o, &Geometry::Move { dx: -around.x as f32, dy: -around.y as f32 });
        let base = base.crop(around);
        for id in ["image.rotate_right", "image.rotate_left", "image.rotate_180", "image.flip_h", "image.flip_v"] {
            if matches!(o.kind, Kind::Text(_)) && id.contains("flip") {
                continue; // never mirrored
            }
            let m = mismatch(id, &base, &o);
            if m > 0.10 {
                bad.push(format!("{id}: {} {} differs in {:.0}%", o.kind.name(), o.id, m * 100.0));
            }
        }
    }
    assert!(checked > 40, "{checked}");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn four_quarter_turns_and_two_mirrors_end_where_they_began() {
    let r = registry();
    let (base, objs) = showcase();
    for (id, times) in [
        ("image.rotate_right", 4),
        ("image.rotate_left", 4),
        ("image.rotate_180", 2),
        ("image.flip_h", 2),
        ("image.flip_v", 2),
    ] {
        let mut d = doc(base.clone(), objs.clone());
        for _ in 0..times {
            run(&r, &mut d, id, &[]);
        }
        assert!(*d.image == base);
        for (a, b) in objects(&d).iter().zip(&objs) {
            let (fa, fb) = (draw::edit::frame(a), draw::edit::frame(b));
            let off = fa.tl().dist(fb.tl()).max(fa.br().dist(fb.br()));
            // (A fill is moved to the middle of its pixel.)
            assert!(off < 0.75, "{id}: {} {} is {off} px off", a.kind.name(), a.id);
        }
    }
}

#[test]
fn a_blur_still_covers_what_it_hid() {
    // Black stands for private text; none of it may come out from under the blur.
    let r = registry();
    let area = Rect::new(60, 40, 70, 22);
    for ellipse in [false, true] {
        for angle in [7.0, -33.0, 45.0, 90.0, 121.0] {
            let hidden = if ellipse { Rect::new(84, 47, 22, 8) } else { area };
            let mut img = Image::filled(200, 120, WHITE);
            img.blit(&Image::filled(hidden.w as u32, hidden.h as u32, [0, 0, 0, 255]), hidden.x, hidden.y);
            let rect = RectF::new(area.x as f32, area.y as f32, area.w as f32, area.h as f32);
            let b = Kind::Blur(Blur { rect, ellipse, ..Blur::default() });
            let mut d = doc(img, vec![Object::new(1, b, Style::default())]);
            assert!(run(&r, &mut d, "image.rotate", &[("angle", ParamValue::Float(angle))]));
            let Kind::Blur(b) = &objects(&d)[0].kind else { panic!() };
            assert!(!b.ellipse || angle == 90.0, "an ellipse in the box would not cover it");
            for y in 0..d.image.height {
                for x in 0..d.image.width {
                    let p = Pt::new(x as f32 + 0.5, y as f32 + 0.5);
                    let dark = d.image.pixel(x, y)[1] < 128 && d.image.pixel(x, y)[3] > 200;
                    assert!(!dark || b.rect.inflate(0.6).contains(p), "{angle}: {p:?} is uncovered ({:?})", b.rect);
                }
            }
        }
    }
}

#[test]
fn text_turns_with_the_picture_but_is_never_mirrored() {
    let r = registry();
    let title = Object::new(1, Kind::Text(text(RectF::new(4.0, 4.0, 150.0, 30.0), "Title")), Style::default());
    let tail = Tail { tip: Pt::new(30.0, 90.0), width: 10.0 };
    let callout = Text { boxed: TextBox::Rect, tail: Some(tail), ..text(RectF::new(40.0, 20.0, 60.0, 30.0), "x") };
    let arc = Text { flow: TextFlow::Arc { bend: 0.4 }, ..text(RectF::new(60.0, 60.0, 90.0, 40.0), "arc") };
    let objs = vec![
        title,
        Object::new(2, Kind::Text(callout), Style::default()),
        Object::new(3, Kind::Text(arc), Style::default()),
    ];
    // (effect, new angle, where the callout points, bend)
    for (id, angle, tip, bend) in [
        ("image.rotate_right", 90.0, Pt::new(120.0 - 90.0, 30.0), 0.4),
        ("image.rotate_left", -90.0, Pt::new(90.0, 200.0 - 30.0), 0.4),
        ("image.rotate_180", 180.0, Pt::new(200.0 - 30.0, 120.0 - 90.0), 0.4),
        ("image.flip_h", 0.0, Pt::new(200.0 - 30.0, 90.0), 0.4),
        ("image.flip_v", 0.0, Pt::new(30.0, 120.0 - 90.0), -0.4),
    ] {
        let mut d = doc(picture(), objs.clone());
        assert!(run(&r, &mut d, id, &[]));
        let (w, h) = (d.image.width as f32, d.image.height as f32);
        for o in objects(&d) {
            let Kind::Text(t) = &o.kind else { panic!() };
            assert_eq!(t.rotation, angle, "{id}");
            let g = draw::render::text::text_geom(t, &o.style);
            let ink = g.ink.corners().map(|p| p.rotate_around(g.frame.center(), t.rotation));
            let all = RectF::new(0.0, 0.0, w, h);
            assert!(ink.iter().all(|p| all.contains(*p)), "{id}: {ink:?} in {w} x {h}");
            if let Some(tail) = t.tail {
                assert_eq!(tail.tip, tip, "{id}: the callout points at another spot");
            }
            if let TextFlow::Arc { bend: b } = t.flow {
                assert_eq!(b, bend, "{id}");
            }
        }
    }
    // Text that lies at an angle keeps a matching slant in the mirror.
    let mut d = doc(picture(), objs);
    run(&r, &mut d, "image.rotate", &[("angle", ParamValue::Float(20.0))]);
    run(&r, &mut d, "image.flip_h", &[]);
    let o = objects(&d);
    let Kind::Text(t) = &o[0].kind else { panic!() };
    assert_eq!(t.rotation, -20.0);
}

#[test]
fn turned_text_can_be_clicked_resized_and_straightened() {
    let t = Text { rotation: 90.0, ..text(RectF::new(50.0, 40.0, 100.0, 20.0), "turned") };
    let mut o = Object::new(1, Kind::Text(t), Style::default());
    let f = draw::edit::frame(&o);
    let c = f.center();
    // It covers a tall area now.
    assert!(draw::edit::hits(&o, c + Pt::new(0.0, 45.0), 0.0));
    assert!(!draw::edit::hits(&o, c + Pt::new(45.0, 0.0), 0.0));
    assert!(draw::bounds(&o).h > draw::bounds(&o).w);
    // The right-hand handle is at the bottom; pulling it down makes the text box wider.
    let at = draw::handle_at(&o, c + Pt::new(0.0, f.w / 2.0), 2.0, 1.0);
    assert_eq!(at, Some(HandleId::Resize(Dir::E)));
    draw::drag_handle(&mut o, HandleId::Resize(Dir::E), Pt::new(0.0, 30.0), &DragConstraints::default());
    let g = draw::edit::frame(&o);
    assert!((g.w - f.w - 30.0).abs() < 0.01 && (g.center().y - c.y - 15.0).abs() < 0.01, "{g:?}");
    // The knob turns it back.
    let knob = draw::handles(&o, 1.0).into_iter().find(|h| h.id == HandleId::Rotate).expect("a knob");
    let above = Pt::new(g.center().x, g.y - 24.0);
    draw::drag_handle(&mut o, HandleId::Rotate, above - knob.pos, &DragConstraints::default());
    let Kind::Text(t) = &o.kind else { panic!() };
    assert!(t.rotation.abs() < 0.01, "{}", t.rotation);
    // A text that was never turned is saved as before.
    let plain = Object::new(1, Kind::Text(Text::default()), Style::default());
    let json = draw::sfcap::annotations_to_json(&[plain]).expect("json");
    assert!(!json.contains("rotation"), "{json}");
    let json = draw::sfcap::annotations_to_json(&[Object::new(
        1,
        Kind::Text(Text { rotation: 33.0, ..Text::default() }),
        Style::default(),
    )])
    .expect("json");
    let back = draw::sfcap::annotations_from_json(&json).expect("read");
    assert!(matches!(&back[0].kind, Kind::Text(t) if t.rotation == 33.0));
}
