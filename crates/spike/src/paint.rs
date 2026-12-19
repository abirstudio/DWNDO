//! Hand-built Fluent primitives: text, elision, pills, icon buttons and line icons.

use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Painter, Pos2, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, TextFormat, Ui, Vec2, WidgetInfo, text::LayoutJob, text::TextWrapping,
};

use crate::fonts::{self, Weight};
use crate::layout::ease_standard;
use crate::theme::{Palette, with_alpha};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Download,
    Queues,
    Calendar,
    History,
    Settings,
    Search,
    Pause,
    Play,
    Close,
    Minimize,
    Maximize,
    Restore,
    Check,
    Gauge,
    Moon,
    Sun,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PillKind {
    Primary,
    Secondary,
    Danger,
}

/// Eased 0..1 animation, instant when Windows animations are off.
pub fn anim(ctx: &egui::Context, reduced: bool, id: Id, on: bool, secs: f32) -> f32 {
    if reduced {
        if on { 1.0 } else { 0.0 }
    } else {
        ctx.animate_bool_with_time_and_easing(id, on, secs, ease_standard)
    }
}

pub fn text(
    painter: &Painter,
    pos: Pos2,
    anchor: Align2,
    s: &str,
    font: FontId,
    color: Color32,
) -> Rect {
    painter.text(pos, anchor, s, font, color)
}

/// Text with extra letter spacing (the micro caps headers and the page title's tight tracking).
pub fn tracked(
    painter: &Painter,
    pos: Pos2,
    anchor: Align2,
    s: &str,
    font: FontId,
    color: Color32,
    spacing: f32,
) -> Rect {
    let job = LayoutJob::single_section(
        s.to_owned(),
        TextFormat {
            font_id: font,
            color,
            extra_letter_spacing: spacing,
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    let rect = anchor.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, color);
    rect
}

/// One line, cut with an ellipsis when wider than `max_width`.
pub fn elided(
    painter: &Painter,
    pos: Pos2,
    anchor: Align2,
    s: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> Rect {
    let job = LayoutJob {
        wrap: TextWrapping {
            max_width,
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('…'),
        },
        ..LayoutJob::single_section(
            s.to_owned(),
            TextFormat {
                font_id: font,
                color,
                ..Default::default()
            },
        )
    };
    let galley = painter.layout_job(job);
    let rect = anchor.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, color);
    rect
}

pub fn micro(painter: &Painter, pos: Pos2, anchor: Align2, s: &str, p: &Palette) -> Rect {
    tracked(
        painter,
        pos,
        anchor,
        s,
        fonts::font(9.5, Weight::SemiBold),
        p.text_muted,
        0.75,
    )
}

/// A rounded Fluent pill. Neutral by default; `Danger` for destructive secondary actions.
pub fn pill(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    label: &str,
    kind: PillKind,
    p: &Palette,
    reduced: bool,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hov = anim(ui.ctx(), reduced, id.with("hover"), resp.hovered(), 0.12);
    let press = anim(
        ui.ctx(),
        reduced,
        id.with("press"),
        resp.is_pointer_button_down_on(),
        0.09,
    );
    let r = rect.shrink(press * 0.75);
    let radius = CornerRadius::same((r.height() / 2.0).round().clamp(0.0, 127.0) as u8);
    let painter = ui.painter();
    match kind {
        PillKind::Primary => {
            painter.rect_filled(r, radius, p.control);
            let wash = if p.is_dark() {
                Color32::BLACK
            } else {
                Color32::WHITE
            };
            if hov > 0.001 {
                painter.rect_filled(r, radius, with_alpha(wash, 0.10 * hov));
            }
            if press > 0.001 {
                painter.rect_filled(r, radius, with_alpha(wash, 0.16 * press));
            }
            text(
                painter,
                r.center(),
                Align2::CENTER_CENTER,
                label,
                fonts::font(11.5, Weight::SemiBold),
                p.control_ink,
            );
        }
        PillKind::Secondary => {
            painter.rect_filled(r, radius, p.surface);
            if hov > 0.001 {
                painter.rect_filled(r, radius, with_alpha(p.surface_hover, hov));
            }
            painter.rect_stroke(r, radius, Stroke::new(1.0, p.border), StrokeKind::Inside);
            text(
                painter,
                r.center(),
                Align2::CENTER_CENTER,
                label,
                fonts::font(11.5, Weight::SemiBold),
                p.text,
            );
        }
        PillKind::Danger => {
            painter.rect_filled(r, radius, p.surface);
            if hov > 0.001 {
                painter.rect_filled(r, radius, with_alpha(p.danger, 0.12 * hov));
            }
            painter.rect_stroke(
                r,
                radius,
                Stroke::new(1.0, with_alpha(p.danger, 0.45)),
                StrokeKind::Inside,
            );
            text(
                painter,
                r.center(),
                Align2::CENTER_CENTER,
                label,
                fonts::font(11.5, Weight::SemiBold),
                p.danger,
            );
        }
    }
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    resp
}

/// A 24x24 icon hit target (the visual glyph can be smaller).
pub fn icon_button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    icon_: Icon,
    p: &Palette,
    reduced: bool,
    color: Color32,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hov = anim(ui.ctx(), reduced, id.with("hover"), resp.hovered(), 0.12);
    let press = anim(
        ui.ctx(),
        reduced,
        id.with("press"),
        resp.is_pointer_button_down_on(),
        0.09,
    );
    let r = rect.shrink(press * 1.0);
    let radius = CornerRadius::same(6);
    if hov > 0.001 {
        ui.painter()
            .rect_filled(r, radius, with_alpha(p.surface_hover, hov));
    }
    icon(ui.painter(), icon_, r.shrink(5.0), color, 1.4);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{icon_:?}")));
    resp
}

pub fn icon(painter: &Painter, icon: Icon, rect: Rect, color: Color32, width: f32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let h = s / 2.0;
    let st = Stroke::new(width, color);
    let v = |x: f32, y: f32| c + Vec2::new(x * h, y * h);
    match icon {
        Icon::Download => {
            painter.line_segment([v(0.0, -0.85), v(0.0, 0.1)], st);
            painter.line(vec![v(-0.42, -0.25), v(0.0, 0.18), v(0.42, -0.25)], st);
            painter.line(
                vec![v(-0.8, 0.28), v(-0.8, 0.65), v(0.8, 0.65), v(0.8, 0.28)],
                st,
            );
        }
        Icon::Queues => {
            for y in [-0.55f32, 0.0, 0.55].iter() {
                painter.circle_filled(v(-0.55, *y), width * 0.85, color);
                painter.line_segment([v(-0.22, *y), v(0.8, *y)], st);
            }
        }
        Icon::Calendar => {
            painter.rect_stroke(
                Rect::from_center_size(v(0.0, 0.12), Vec2::new(s * 0.78, s * 0.68)),
                CornerRadius::same(2),
                st,
                StrokeKind::Inside,
            );
            painter.line_segment([v(-0.39, -0.22), v(0.39, -0.22)], st);
            painter.line_segment([v(-0.3, -0.62), v(-0.3, -0.35)], st);
            painter.line_segment([v(0.3, -0.62), v(0.3, -0.35)], st);
            painter.circle_filled(v(0.0, 0.18), width * 0.9, color);
        }
        Icon::History => {
            painter.circle_stroke(v(0.05, 0.05), h * 0.72, st);
            painter.line_segment([v(0.05, 0.05), v(0.05, -0.32)], st);
            painter.line_segment([v(0.05, 0.05), v(0.34, 0.05)], st);
        }
        Icon::Settings => {
            for (y, knob) in [(-0.55f32, -0.25f32), (0.0, 0.3), (0.55, -0.05)] {
                painter.line_segment([v(-0.8, y), v(0.8, y)], st);
                painter.line_segment([v(knob, y - 0.22), v(knob, y + 0.22)], st);
            }
        }
        Icon::Search => {
            painter.circle_stroke(v(-0.12, -0.12), h * 0.5, st);
            painter.line_segment([v(0.26, 0.26), v(0.7, 0.7)], st);
        }
        Icon::Pause => {
            let w = (s * 0.18).max(2.0);
            for x in [-0.32f32, 0.32] {
                painter.rect_filled(
                    Rect::from_center_size(v(x, 0.0), Vec2::new(w, s * 0.62)),
                    CornerRadius::same(1),
                    color,
                );
            }
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![v(-0.38, -0.52), v(0.5, 0.0), v(-0.38, 0.52)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Close => {
            painter.line_segment(
                [v(-0.42, -0.42), v(0.42, 0.42)],
                Stroke::new(width.max(1.0), color),
            );
            painter.line_segment(
                [v(-0.42, 0.42), v(0.42, -0.42)],
                Stroke::new(width.max(1.0), color),
            );
        }
        Icon::Minimize => {
            painter.line_segment([v(-0.45, 0.0), v(0.45, 0.0)], st);
        }
        Icon::Maximize => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(s * 0.62)),
                CornerRadius::same(1),
                st,
                StrokeKind::Inside,
            );
        }
        Icon::Restore => {
            let a = Rect::from_min_size(v(-0.4, -0.15), Vec2::splat(s * 0.5));
            let b = Rect::from_min_size(v(-0.15, -0.4), Vec2::splat(s * 0.5));
            painter.rect_stroke(a, CornerRadius::same(1), st, StrokeKind::Inside);
            painter.line_segment([b.left_top(), b.right_top()], st);
            painter.line_segment([b.right_top(), b.right_bottom()], st);
        }
        Icon::Check => {
            painter.line(vec![v(-0.55, 0.02), v(-0.12, 0.45), v(0.62, -0.45)], st);
        }
        Icon::Gauge => {
            let mut points = Vec::new();
            for i in 0..=16 {
                let a = std::f32::consts::PI + i as f32 / 16.0 * std::f32::consts::PI;
                points.push(c + Vec2::new(a.cos(), a.sin()) * (h * 0.78));
            }
            painter.line(points, st);
            painter.line_segment([v(0.0, 0.25), v(0.42, -0.3)], st);
            painter.circle_filled(v(0.0, 0.25), width * 1.1, color);
        }
        Icon::Moon => {
            let mut points = Vec::new();
            for i in 0..=24 {
                let a = 0.7 + i as f32 / 24.0 * (std::f32::consts::TAU - 1.4);
                points.push(c + Vec2::new(a.cos(), a.sin()) * (h * 0.78));
            }
            for i in 0..=24 {
                let a =
                    (std::f32::consts::TAU - 0.7) - i as f32 / 24.0 * (std::f32::consts::TAU - 1.4);
                points.push(c + Vec2::new(0.34, 0.0) * h + Vec2::new(a.cos(), a.sin()) * (h * 0.6));
            }
            painter.line(points, st);
        }
        Icon::Sun => {
            painter.circle_stroke(c, h * 0.42, st);
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + dir * (h * 0.62), c + dir * (h * 0.9)], st);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_motion_snaps_instead_of_animating() {
        let ctx = egui::Context::default();
        let id = Id::unique("reduced-test");
        // First call with motion allowed starts from the old state; reduced motion jumps to it.
        assert_eq!(anim(&ctx, true, id.with("on"), true, 0.12), 1.0);
        assert_eq!(anim(&ctx, true, id.with("off"), false, 0.12), 0.0);
        // With motion allowed, establishing the old state and then flipping starts mid-way
        // instead of jumping straight to the target in the same frame.
        let id = id.with("normal");
        assert_eq!(anim(&ctx, false, id, false, 0.12), 0.0);
        let normal = anim(&ctx, false, id, true, 0.12);
        assert!(
            normal < 1.0,
            "a 120 ms transition should not finish in its first frame"
        );
    }
}
