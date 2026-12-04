//! The icons of the buttons, drawn with lines and polygons: the default
//! fonts have no media symbols. Each takes the centre and a size `s` (the
//! icon's half width in points) and paints in `c`.

use egui::{Color32, Painter, Pos2, Shape, Stroke, pos2, vec2};

fn tri(painter: &Painter, points: [Pos2; 3], c: Color32) {
    painter.add(Shape::convex_polygon(points.to_vec(), c, Stroke::NONE));
}

pub fn play(p: &Painter, o: Pos2, s: f32, c: Color32) {
    // Shifted right: the triangle's centre of mass sits left of its box's.
    let o = o + vec2(s * 0.15, 0.0);
    tri(
        p,
        [
            o + vec2(-s * 0.7, -s),
            o + vec2(s * 0.9, 0.0),
            o + vec2(-s * 0.7, s),
        ],
        c,
    );
}

pub fn pause(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let w = s * 0.42;
    for x in [-s * 0.6, s * 0.6 - w] {
        p.rect_filled(
            egui::Rect::from_min_size(o + vec2(x, -s * 0.9), vec2(w, s * 1.8)),
            1.0,
            c,
        );
    }
}

pub fn stop(p: &Painter, o: Pos2, s: f32, c: Color32) {
    p.rect_filled(
        egui::Rect::from_center_size(o, vec2(s * 1.5, s * 1.5)),
        1.5,
        c,
    );
}

/// |◀◀ (`forward` = false) or ▶▶|.
pub fn skip(p: &Painter, o: Pos2, s: f32, c: Color32, forward: bool) {
    let d = if forward { 1.0 } else { -1.0 };
    let h = s * 0.75;
    for x0 in [-s * 0.9, -s * 0.05] {
        let x0 = d * x0;
        tri(
            p,
            [
                o + vec2(x0, -h),
                o + vec2(x0 + d * s * 0.85, 0.0),
                o + vec2(x0, h),
            ],
            c,
        );
    }
    let x = o.x + d * s * 0.95;
    p.line_segment(
        [pos2(x, o.y - h), pos2(x, o.y + h)],
        Stroke::new(s * 0.22, c),
    );
}

/// ⏏: open a file.
pub fn eject(p: &Painter, o: Pos2, s: f32, c: Color32) {
    tri(
        p,
        [
            o + vec2(-s * 0.9, s * 0.15),
            o + vec2(0.0, -s * 0.85),
            o + vec2(s * 0.9, s * 0.15),
        ],
        c,
    );
    p.rect_filled(
        egui::Rect::from_min_max(o + vec2(-s * 0.9, s * 0.45), o + vec2(s * 0.9, s * 0.85)),
        1.0,
        c,
    );
}

/// A folder to open, as metalmd's Open: the outline of an open folder, its
/// tab on the top left and its front flap leaning forward, with rounded
/// corners (drawn for `s` = 7, a 14-point icon, and scaled).
pub fn open(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let k = s / 7.0;
    let at = |points: &[(f32, f32)]| -> Vec<Pos2> {
        points.iter().map(|&(x, y)| o + vec2(x, y) * k).collect()
    };
    let stroke = Stroke::new(1.3 * k, c);
    let radii = |r: &[f32]| r.iter().map(|r| r * k).collect::<Vec<f32>>();
    // The back with its tab, from where its rounded bottom left corner
    // meets the front flap to where the flap's top is.
    let back = at(&[
        (-4.5, 5.0),
        (-6.5, 5.0),
        (-6.5, -5.0),
        (-2.0, -5.0),
        (-0.5, -3.0),
        (5.0, -3.0),
        (5.0, -0.5),
    ]);
    round_line(
        p,
        rounded(&back, &radii(&[0.0, 2.0, 2.0, 1.2, 1.2, 2.0, 0.0])),
        stroke,
    );
    // The front flap, opened forward: a parallelogram leaning right, sharp
    // only where it leaves the back's corner.
    let flap = at(&[
        (-4.5, 5.0),
        (-2.0, -0.5),
        (7.0, -0.5),
        (4.5, 5.0),
        (-4.5, 5.0),
    ]);
    round_line(
        p,
        rounded(&flap, &radii(&[0.0, 1.5, 1.5, 1.5, 0.0])),
        stroke,
    );
}

/// The line through `points` with each corner cut `radius[i]` along both
/// its sides (less on a short side) and bridged by a curve, so that a line
/// icon looks drawn with a round pen; a radius of 0 keeps the point as it
/// is, as for the ends. egui joins lines with sharp mitres, which look
/// rough at 14 points.
fn rounded(points: &[Pos2], radius: &[f32]) -> Vec<Pos2> {
    const STEPS: usize = 6;
    let n = points.len();
    let mut out = Vec::with_capacity(n * (STEPS + 1));
    for (i, (&p, &radius)) in points.iter().zip(radius).enumerate() {
        if radius <= 0.0 || i == 0 || i == n - 1 {
            out.push(p);
            continue;
        }
        let (prev, next) = (points[i - 1], points[i + 1]);
        let r = radius
            .min((prev - p).length() / 2.0)
            .min((next - p).length() / 2.0);
        let start = p + (prev - p).normalized() * r;
        let end = p + (next - p).normalized() * r;
        // A quadratic Bézier with the corner as its control point.
        for k in 0..=STEPS {
            let t = k as f32 / STEPS as f32;
            let u = 1.0 - t;
            out.push(
                (start.to_vec2() * (u * u) + p.to_vec2() * (2.0 * u * t) + end.to_vec2() * (t * t))
                    .to_pos2(),
            );
        }
    }
    out
}

/// An open line with round ends: egui ends a stroke flat.
fn round_line(p: &Painter, points: Vec<Pos2>, stroke: Stroke) {
    for end in [points.first(), points.last()].into_iter().flatten() {
        p.circle_filled(*end, stroke.width / 2.0, stroke.color);
    }
    p.add(egui::epaint::PathShape::line(points, stroke));
}

/// A gear: the settings.
pub fn gear(p: &Painter, o: Pos2, s: f32, c: Color32, fill: Color32) {
    let stroke = Stroke::new(s * 0.32, c);
    for i in 0..8 {
        let a = std::f32::consts::TAU * i as f32 / 8.0;
        let d = vec2(a.cos(), a.sin());
        p.line_segment([o + d * s * 0.5, o + d * s * 0.98], stroke);
    }
    p.circle_filled(o, s * 0.68, c);
    p.circle_filled(o, s * 0.3, fill);
}

/// ≡ with dots: the playlist.
pub fn list(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(s * 0.2, c);
    for y in [-0.65, 0.0, 0.65] {
        let y = o.y + y * s;
        p.circle_filled(pos2(o.x - s * 0.8, y), s * 0.13, c);
        p.line_segment([pos2(o.x - s * 0.45, y), pos2(o.x + s * 0.9, y)], stroke);
    }
}

/// Four corners: fullscreen (`leave` points them inwards).
pub fn fullscreen(p: &Painter, o: Pos2, s: f32, c: Color32, leave: bool) {
    let stroke = Stroke::new(s * 0.2, c);
    let k = s * 0.45;
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let corner = o + vec2(dx * s * 0.9, dy * s * 0.75);
        let (hx, hy) = if leave { (dx, dy) } else { (-dx, -dy) };
        let corner = if leave {
            corner - vec2(dx * k, dy * k)
        } else {
            corner
        };
        p.line_segment([corner, corner + vec2(hx * k, 0.0)], stroke);
        p.line_segment([corner, corner + vec2(0.0, hy * k)], stroke);
    }
}

/// A screen with a small one in its bottom right corner: the mini player.
pub fn mini(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let screen = egui::Rect::from_center_size(o, vec2(s * 2.0, s * 1.5));
    p.rect_stroke(
        screen,
        s * 0.15,
        Stroke::new(1.0, c),
        egui::StrokeKind::Inside,
    );
    let small = egui::Rect::from_min_max(
        screen.center() + vec2(s * 0.05, s * 0.05),
        screen.right_bottom() - vec2(s * 0.3, s * 0.3),
    );
    p.rect_filled(small, s * 0.1, c);
}

/// A loudspeaker with waves for `level` (0 to 1), or crossed out.
pub fn speaker(p: &Painter, o: Pos2, s: f32, c: Color32, level: f64, muted: bool) {
    let o = o - vec2(s * 0.35, 0.0);
    p.add(Shape::convex_polygon(
        vec![
            o + vec2(-s * 0.65, -s * 0.3),
            o + vec2(-s * 0.25, -s * 0.3),
            o + vec2(s * 0.25, -s * 0.75),
            o + vec2(s * 0.25, s * 0.75),
            o + vec2(-s * 0.25, s * 0.3),
            o + vec2(-s * 0.65, s * 0.3),
        ],
        c,
        Stroke::NONE,
    ));
    let stroke = Stroke::new(s * 0.15, c);
    if muted {
        let x = o + vec2(s * 0.95, 0.0);
        let k = s * 0.32;
        p.line_segment([x + vec2(-k, -k), x + vec2(k, k)], stroke);
        p.line_segment([x + vec2(-k, k), x + vec2(k, -k)], stroke);
        return;
    }
    let waves = if level <= 0.0 {
        0
    } else if level < 0.5 {
        1
    } else {
        2
    };
    for i in 0..waves {
        let r = s * (0.55 + 0.4 * i as f32);
        let points: Vec<Pos2> = (0..=8)
            .map(|k| {
                let a = -0.8 + 1.6 * k as f32 / 8.0;
                o + vec2(s * 0.2 + r * a.cos(), r * a.sin())
            })
            .collect();
        p.add(Shape::line(points, stroke));
    }
}

pub fn minimize(p: &Painter, o: Pos2, s: f32, c: Color32) {
    p.line_segment([o + vec2(-s, 0.0), o + vec2(s, 0.0)], Stroke::new(1.0, c));
}

/// □, or two overlapping squares while maximized.
pub fn maximize(p: &Painter, o: Pos2, s: f32, c: Color32, restore: bool) {
    let stroke = Stroke::new(1.0, c);
    if restore {
        let back = egui::Rect::from_min_size(o + vec2(-s * 0.6, -s), vec2(s * 1.6, s * 1.6));
        p.line_segment([back.left_top(), back.right_top()], stroke);
        p.line_segment([back.right_top(), back.right_bottom()], stroke);
        let front = egui::Rect::from_min_size(o + vec2(-s, -s * 0.6), vec2(s * 1.6, s * 1.6));
        p.rect_stroke(front, 0.0, stroke, egui::StrokeKind::Inside);
    } else {
        p.rect_stroke(
            egui::Rect::from_center_size(o, vec2(s * 2.0, s * 2.0)),
            0.0,
            stroke,
            egui::StrokeKind::Inside,
        );
    }
}

pub fn close(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.1, c);
    p.line_segment([o + vec2(-s, -s), o + vec2(s, s)], stroke);
    p.line_segment([o + vec2(-s, s), o + vec2(s, -s)], stroke);
}

/// An "i" in a circle: the file's information.
pub fn info(p: &Painter, o: Pos2, s: f32, c: Color32) {
    p.circle_stroke(o, s, Stroke::new(1.1, c));
    p.circle_filled(o + vec2(0.0, -s * 0.45), 0.95, c);
    p.line_segment(
        [o + vec2(0.0, -s * 0.1), o + vec2(0.0, s * 0.55)],
        Stroke::new(1.3, c),
    );
}

/// A speech bubble with two lines of text: audio and subtitles.
pub fn tracks(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(s * 0.2, c);
    let body = egui::Rect::from_center_size(o - vec2(0.0, s * 0.15), vec2(s * 2.0, s * 1.45));
    p.rect_stroke(body, s * 0.3, stroke, egui::StrokeKind::Middle);
    // The tail, under the bottom left.
    let base = body.left_bottom() + vec2(s * 0.45, 0.0);
    p.add(Shape::line(
        vec![
            base,
            base + vec2(-s * 0.15, s * 0.6),
            base + vec2(s * 0.45, 0.0),
        ],
        stroke,
    ));
    let line = Stroke::new(s * 0.17, c);
    for (y, w) in [(-0.3, 1.1), (0.15, 0.7)] {
        let y = body.center().y + y * s;
        let x = body.left() + s * 0.45;
        p.line_segment([pos2(x, y), pos2(x + w * s, y)], line);
    }
}

/// +: add.
pub fn plus(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.6, c);
    p.line_segment([o + vec2(-s, 0.0), o + vec2(s, 0.0)], stroke);
    p.line_segment([o + vec2(0.0, -s), o + vec2(0.0, s)], stroke);
}

/// −: remove.
pub fn minus(p: &Painter, o: Pos2, s: f32, c: Color32) {
    p.line_segment([o + vec2(-s, 0.0), o + vec2(s, 0.0)], Stroke::new(1.6, c));
}

/// Bars getting shorter with an arrow down: sort.
pub fn sort(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.4, c);
    let left = o.x - s;
    for (i, w) in [1.0, 0.7, 0.4].into_iter().enumerate() {
        let y = o.y - s * 0.8 + i as f32 * s * 0.8;
        p.line_segment([pos2(left, y), pos2(left + s * 1.1 * w, y)], stroke);
    }
    let x = o.x + s * 0.65;
    p.line_segment([pos2(x, o.y - s * 0.9), pos2(x, o.y + s * 0.9)], stroke);
    p.line_segment(
        [pos2(x - s * 0.4, o.y + s * 0.5), pos2(x, o.y + s * 0.9)],
        stroke,
    );
    p.line_segment(
        [pos2(x + s * 0.4, o.y + s * 0.5), pos2(x, o.y + s * 0.9)],
        stroke,
    );
}

/// A waste bin: clear. qview's Delete icon (its `ui/toolbar.rs`), drawn
/// there 15 points high and scaled here to `s` (half the height).
pub fn trash(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let k = s / 7.5;
    let at = |x: f32, y: f32| o + vec2(x, y) * k;
    let stroke = Stroke::new(1.8 * k, c);
    // The handle, the lid, the body narrowing downwards and two ribs.
    p.add(Shape::line(
        vec![at(-2.5, -5.5), at(-2.5, -7.5), at(2.5, -7.5), at(2.5, -5.5)],
        stroke,
    ));
    p.line_segment([at(-7.0, -5.5), at(7.0, -5.5)], stroke);
    p.add(Shape::line(
        vec![at(-5.0, -3.0), at(-4.0, 7.0), at(4.0, 7.0), at(5.0, -3.0)],
        stroke,
    ));
    let rib = Stroke::new(1.4 * k, c);
    p.line_segment([at(-1.5, -0.5), at(-1.3, 4.5)], rib);
    p.line_segment([at(1.5, -0.5), at(1.3, 4.5)], rib);
}

/// Two sheets, one over the other: copy.
pub fn copy(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.4, c);
    let front = egui::Rect::from_min_max(o + vec2(-s * 0.4, -s * 0.4), o + vec2(s, s));
    p.rect_stroke(front, 1.5, stroke, egui::StrokeKind::Middle);
    // Of the sheet behind, only what the front one leaves.
    p.add(Shape::line(
        vec![
            o + vec2(-s * 0.4, s * 0.4),
            o + vec2(-s, s * 0.4),
            o + vec2(-s, -s),
            o + vec2(s * 0.4, -s),
            o + vec2(s * 0.4, -s * 0.4),
        ],
        stroke,
    ));
}

/// An arrow down into a tray: save.
pub fn save(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.5, c);
    let tip = o + vec2(0.0, s * 0.35);
    p.line_segment([o + vec2(0.0, -s), tip], stroke);
    p.add(Shape::line(
        vec![
            tip + vec2(-s * 0.5, -s * 0.5),
            tip,
            tip + vec2(s * 0.5, -s * 0.5),
        ],
        stroke,
    ));
    p.add(Shape::line(
        vec![
            o + vec2(-s, s * 0.15),
            o + vec2(-s, s),
            o + vec2(s, s),
            o + vec2(s, s * 0.15),
        ],
        stroke,
    ));
}

/// A loop with an arrow: repeat; with `one`, a 1 inside (the file).
pub fn repeat(p: &Painter, o: Pos2, s: f32, c: Color32, one: bool) {
    let stroke = Stroke::new(1.4, c);
    // Two arrows round a loop, as Material's: the top one up the left side
    // and to the right, the bottom one the same turned half round.
    const Y: f32 = 0.62;
    const R: f32 = 0.3;
    for k in [1.0, -1.0] {
        let at = |x: f32, y: f32| o + vec2(x, y) * (s * k);
        let mut line = vec![at(-1.0, 0.15)];
        line.extend((0..=4).map(|i| {
            let a = std::f32::consts::PI * (1.0 + i as f32 / 8.0);
            at(-1.0 + R + R * a.cos(), -Y + R + R * a.sin())
        }));
        line.push(at(0.9, -Y));
        p.add(Shape::line(line, stroke));
        p.add(Shape::line(
            vec![at(0.62, -Y - 0.28), at(0.9, -Y), at(0.62, -Y + 0.28)],
            stroke,
        ));
    }
    // A "1" of lines between them: text of this size sat on the loop.
    if one {
        let at = |x: f32, y: f32| o + vec2(x, y) * s;
        p.add(Shape::line(
            vec![at(-0.2, -0.16), at(0.04, -0.36), at(0.04, 0.36)],
            Stroke::new(1.2, c),
        ));
    }
}

/// Two crossing arrows: shuffle.
pub fn shuffle(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.4, c);
    let at = |x: f32, y: f32| o + vec2(x, y) * s;
    for y in [-0.55, 0.55] {
        p.add(Shape::line(
            vec![at(-1.0, -y), at(-0.4, -y), at(0.35, y), at(0.95, y)],
            stroke,
        ));
        p.add(Shape::line(
            vec![at(0.65, y - 0.3), at(0.95, y), at(0.65, y + 0.3)],
            stroke,
        ));
    }
}

/// A magnifying glass: search.
pub fn search(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.4, c);
    let centre = o + vec2(-0.2, -0.2) * s;
    p.circle_stroke(centre, 0.62 * s, stroke);
    p.line_segment([o + vec2(0.25, 0.25) * s, o + vec2(0.95, 0.95) * s], stroke);
}

/// An arrow up or down: the previous or the next match (the catalogue's
/// `Icon::Up`/`Icon::Down`, on its 14-point grid).
pub fn arrow(p: &Painter, o: Pos2, s: f32, c: Color32, up: bool) {
    let k = s / 7.0;
    let d = if up { 1.0 } else { -1.0 };
    let stroke = Stroke::new(1.3 * k, c);
    let at = |x: f32, y: f32| o + vec2(x, y * d) * k;
    round_line(p, vec![at(0.0, 5.7), at(0.0, -6.0)], stroke);
    let head = [at(-4.5, -1.2), at(0.0, -6.0), at(4.5, -1.2)];
    round_line(p, rounded(&head, &[0.0, 1.5, 0.0]), stroke);
}

/// Three sliders with their knobs: the picture's and the sound's settings.
pub fn sliders(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.4, c);
    let at = |x: f32, y: f32| o + vec2(x, y) * s;
    for (y, knob) in [(-0.65, 0.35), (0.0, -0.45), (0.65, 0.15)] {
        p.line_segment([at(-1.0, y), at(1.0, y)], stroke);
        p.circle(at(knob, y), 0.28 * s, c, Stroke::NONE);
    }
}

/// Metalamp's RotateLeft: a round arrow back to the default.
pub fn reset(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let k = s / 7.0;
    let stroke = Stroke::new(1.3 * k, c);
    // The arrow stands above the arc, so its centre sits a little low.
    let centre = o + vec2(0.0, k);
    let r = 5.0 * k;
    let end = 1.5 * std::f32::consts::PI;
    let arc: Vec<Pos2> = (0..=24)
        .map(|i| {
            let a = end - 1.62 * std::f32::consts::PI * (1.0 - i as f32 / 24.0);
            centre + r * vec2(-a.cos(), a.sin())
        })
        .collect();
    let tip = centre + vec2(0.0, -r);
    p.add(Shape::line(arc, stroke));
    tri(
        p,
        [
            tip + vec2(2.0, -3.0) * k,
            tip + vec2(-2.6, 0.0) * k,
            tip + vec2(2.0, 3.0) * k,
        ],
        c,
    );
}

/// A triangle and its mirror image across a dashed line: turned upside
/// down (the line across), or `sideways` mirrored (the line down).
pub fn flip(p: &Painter, o: Pos2, s: f32, c: Color32, sideways: bool) {
    // Drawn upside down: the line across, the triangles above and below.
    let at = |x: f32, y: f32| {
        if sideways {
            o + vec2(y, x) * s
        } else {
            o + vec2(x, y) * s
        }
    };
    for x in [-1.0, -0.45, 0.1, 0.65] {
        p.line_segment([at(x, 0.0), at(x + 0.3, 0.0)], Stroke::new(1.2, c));
    }
    let above = [at(-0.7, -0.25), at(0.7, -0.25), at(0.0, -1.0)];
    p.add(Shape::closed_line(above.to_vec(), Stroke::new(1.3, c)));
    tri(p, [at(-0.7, 0.25), at(0.7, 0.25), at(0.0, 1.0)], c);
}

/// A camera: save the frame.
pub fn camera(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let stroke = Stroke::new(1.4, c);
    let at = |x: f32, y: f32| o + vec2(x, y) * s;
    let body = egui::Rect::from_min_max(at(-1.0, -0.5), at(1.0, 0.85));
    p.rect_stroke(body, 2.0, stroke, egui::StrokeKind::Middle);
    p.add(Shape::line(
        vec![
            at(-0.45, -0.5),
            at(-0.25, -0.85),
            at(0.25, -0.85),
            at(0.45, -0.5),
        ],
        stroke,
    ));
    p.circle_stroke(at(0.0, 0.18), 0.38 * s, stroke);
}

/// A pane: with `two`, split down the middle (two columns side by side);
/// else whole (one).
pub fn columns(p: &Painter, o: Pos2, s: f32, c: Color32, two: bool) {
    let stroke = Stroke::new(1.4, c);
    let pane = egui::Rect::from_center_size(o, vec2(2.0 * s, 1.6 * s));
    p.rect_stroke(pane, 2.0, stroke, egui::StrokeKind::Middle);
    if two {
        p.line_segment([pos2(o.x, pane.top()), pos2(o.x, pane.bottom())], stroke);
    } else {
        // Its tab: a line across the top.
        let y = pane.top() + 0.45 * s;
        p.line_segment([pos2(pane.left(), y), pos2(pane.right(), y)], stroke);
    }
}

/// A screen with a line of text at its top: the second subtitles, shown
/// there. The line is short and thick, a subtitle's, unlike `columns`'s tab.
pub fn sub_top(p: &Painter, o: Pos2, s: f32, c: Color32) {
    let pane = egui::Rect::from_center_size(o, vec2(2.0 * s, 1.5 * s));
    p.rect_stroke(pane, 1.5, Stroke::new(1.2, c), egui::StrokeKind::Middle);
    let y = pane.top() + 0.42 * s;
    p.line_segment(
        [pos2(o.x - 0.55 * s, y), pos2(o.x + 0.55 * s, y)],
        Stroke::new(0.32 * s, c),
    );
}

/// A tick: done.
pub fn check(p: &Painter, o: Pos2, s: f32, c: Color32) {
    p.add(Shape::line(
        vec![
            o + vec2(-s * 0.85, 0.0),
            o + vec2(-s * 0.25, s * 0.6),
            o + vec2(s * 0.9, -s * 0.65),
        ],
        Stroke::new(1.8, c),
    ));
}

/// A window with an arrow out of its corner: the playlist in a window of
/// its own; with `back`, the arrow points in (back into the player).
pub fn detach(p: &Painter, o: Pos2, s: f32, c: Color32, back: bool) {
    let stroke = Stroke::new(1.4, c);
    // The window, open at its top right corner where the arrow goes.
    p.add(Shape::line(
        vec![
            o + vec2(s * 0.1, -s * 0.8),
            o + vec2(-s, -s * 0.8),
            o + vec2(-s, s),
            o + vec2(s * 0.8, s),
            o + vec2(s * 0.8, -s * 0.1),
        ],
        stroke,
    ));
    let (from, to) = if back {
        (o + vec2(s, -s), o + vec2(-s * 0.15, s * 0.15))
    } else {
        (o + vec2(-s * 0.15, s * 0.15), o + vec2(s, -s))
    };
    p.line_segment([from, to], stroke);
    let head = s * 0.6;
    let (h1, h2) = if back {
        (to + vec2(head, 0.0), to + vec2(0.0, -head))
    } else {
        (to + vec2(-head, 0.0), to + vec2(0.0, head))
    };
    p.add(Shape::line(vec![h1, to, h2], stroke));
}
