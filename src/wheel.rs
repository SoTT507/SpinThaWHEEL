//! Drawing the wheel, and the angle math that makes it stop on the chosen weapon.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui::{
    emath::Rot2, epaint::TextShape, Align2, Color32, FontId, Painter, Rect, Shape, Stroke, Vec2,
};

use crate::weapons::WEAPONS;

/// The pointer sits at the top of the wheel (screen y grows downwards).
const POINTER_ANGLE: f32 = -FRAC_PI_2;

/// Index of the segment under the pointer for a wheel of `n` segments turned by `rotation`.
pub fn segment_at_pointer(rotation: f32, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let seg = TAU / n as f32;
    let local = (POINTER_ANGLE - rotation).rem_euclid(TAU);
    ((local / seg) as usize).min(n - 1)
}

/// Rotation at which `segment` stops under the pointer, at least `turns` full turns past `current`.
/// `jitter` (-0.5..0.5) moves the stop away from the segment's middle so it looks less scripted.
pub fn target_rotation(current: f32, segment: usize, n: usize, jitter: f32, turns: f32) -> f32 {
    let seg = TAU / n.max(1) as f32;
    let local = (segment as f32 + 0.5 + jitter) * seg;
    let base = POINTER_ANGLE - local;
    let min = current + turns * TAU;
    base + ((min - base) / TAU).ceil() * TAU
}

fn darken(c: Color32, f: f32) -> Color32 {
    let m = |v: u8| (v as f32 * f) as u8;
    Color32::from_rgb(m(c.r()), m(c.g()), m(c.b()))
}

/// Paints the wheel. `pool` holds the weapon indices shown, in order.
/// With `highlight`, every segment except the one under the pointer is dimmed.
pub fn paint(painter: &Painter, rect: Rect, rotation: f32, pool: &[usize], highlight: bool, hub_text: &str) {
    let center = rect.center();
    let radius = (rect.width().min(rect.height()) * 0.5 - 28.0).max(40.0);
    let gold = Color32::from_rgb(212, 175, 55);
    let n = pool.len();

    painter.circle_filled(center + Vec2::new(0.0, 6.0), radius + 10.0, Color32::from_black_alpha(100));

    if n == 0 {
        painter.circle_filled(center, radius, Color32::from_gray(60));
        painter.circle_stroke(center, radius, Stroke::new(6.0_f32, gold));
        painter.text(
            center,
            Align2::CENTER_CENTER,
            "No weapons enabled",
            FontId::proportional(20.0),
            Color32::WHITE,
        );
        return;
    }

    let seg = TAU / n as f32;
    let winner = segment_at_pointer(rotation, n);
    let font = FontId::proportional((radius * 0.07).clamp(10.0, 20.0));

    // Segments.
    for (i, &w) in pool.iter().enumerate() {
        let mut color = WEAPONS[w].color;
        if highlight && i != winner {
            color = darken(color, 0.4);
        }
        if n == 1 {
            painter.circle_filled(center, radius, color);
            continue;
        }
        let a0 = rotation + i as f32 * seg;
        let steps = (96 / n).max(4);
        let mut pts = Vec::with_capacity(steps + 2);
        pts.push(center);
        for s in 0..=steps {
            let a = a0 + seg * s as f32 / steps as f32;
            pts.push(center + Vec2::angled(a) * radius);
        }
        painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    }

    // Dividers and rim studs.
    if n > 1 {
        let edge = Stroke::new(2.0_f32, Color32::from_black_alpha(150));
        for i in 0..n {
            let dir = Vec2::angled(rotation + i as f32 * seg);
            painter.line_segment([center, center + dir * radius], edge);
        }
    }
    painter.circle_stroke(center, radius, Stroke::new(7.0_f32, gold));
    if n > 1 {
        for i in 0..n {
            let dir = Vec2::angled(rotation + i as f32 * seg);
            painter.circle_filled(center + dir * radius, 4.0, Color32::from_rgb(255, 235, 160));
        }
    }

    // Labels, along the radius, flipped on the left half so they are never upside down.
    for (i, &w) in pool.iter().enumerate() {
        let mid = rotation + (i as f32 + 0.5) * seg;
        let angle = if mid.cos() < 0.0 { mid + PI } else { mid };
        let text_color = if highlight && i != winner {
            Color32::from_gray(170)
        } else {
            Color32::WHITE
        };
        let mut galley = painter.layout_no_wrap(WEAPONS[w].name.to_owned(), font.clone(), text_color);
        if galley.size().x > radius * 0.68 {
            galley = painter.layout_no_wrap(WEAPONS[w].short.to_owned(), font.clone(), text_color);
        }
        let anchor = center + Vec2::angled(mid) * (radius * 0.6);
        let pos = anchor - Rot2::from_angle(angle) * (galley.size() / 2.0);
        painter.add(TextShape::new(pos, galley, text_color).with_angle(angle));
    }

    // Hub.
    let hub = radius * 0.17;
    painter.circle_filled(center, hub, Color32::from_rgb(28, 28, 34));
    painter.circle_stroke(center, hub, Stroke::new(3.0_f32, gold));
    let hub_label: String = hub_text.chars().take(10).collect();
    painter.text(
        center,
        Align2::CENTER_CENTER,
        hub_label,
        FontId::proportional((hub * 0.32).clamp(10.0, 18.0)),
        Color32::WHITE,
    );

    // Pointer at the top, pointing down into the wheel.
    let top = center.y - radius;
    let pointer = vec![
        center + Vec2::new(-17.0, -radius - 16.0),
        center + Vec2::new(17.0, -radius - 16.0),
        eframe::egui::pos2(center.x, top + 22.0),
    ];
    painter.add(Shape::convex_polygon(
        pointer,
        Color32::from_rgb(230, 60, 50),
        Stroke::new(2.0_f32, Color32::from_rgb(60, 10, 10)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_rotation_stops_on_the_chosen_segment() {
        for n in 1..=14 {
            for segment in 0..n {
                for jitter in [-0.4, 0.0, 0.4] {
                    for current in [0.0, 1.3, 5.9, -2.0] {
                        let to = target_rotation(current, segment, n, jitter, 4.0);
                        assert!(to >= current + 4.0 * TAU);
                        assert!(to < current + 5.0 * TAU + 0.001);
                        assert_eq!(segment_at_pointer(to, n), segment, "n={n} seg={segment}");
                        assert_eq!(segment_at_pointer(to.rem_euclid(TAU), n), segment);
                    }
                }
            }
        }
    }
}
