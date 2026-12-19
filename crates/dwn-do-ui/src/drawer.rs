//! Download details drawer: 132 px at the bottom of the content area, slides 14 px
//! and fades over 180 ms, three columns at >= 1100 px windows and two below.

use egui::{Align2, CornerRadius, Id, Rect, Role, Sense, Ui, UiBuilder, pos2, vec2};

use crate::app::{App, DRAWER_H, SIDEBAR_W};
use crate::fonts::{self, Weight};
use crate::layout::{DrawerLayout, drawer_layout};
use crate::model::{self, Download, Status};
use crate::paint::{self, PillKind, anim};
use crate::theme::{Palette, with_alpha};

pub fn show(app: &mut App, ui: &mut Ui, content_rect: Rect) {
    let ctx = ui.ctx().clone();
    let p = app.palette;
    let reduced = app.reduced_motion;

    if let Some(id) = app.selected {
        app.drawer_last = Some(id);
    }
    let opening = app.selected.is_some();
    let open = anim(&ctx, reduced, Id::unique("drawer-open"), opening, 0.18);
    if open <= 0.001 && !opening {
        app.drawer_last = None;
        return;
    }
    let Some(id) = app.drawer_last else {
        return;
    };
    let Some(d) = app.backend.get(id) else {
        app.drawer_last = None;
        return;
    };

    let dy = (1.0 - open) * 14.0;
    let rect = Rect::from_min_max(
        pos2(content_rect.left(), content_rect.bottom() - DRAWER_H),
        content_rect.max,
    );
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
    child.set_clip_rect(content_rect);
    child.multiply_opacity(open.clamp(0.0, 1.0));

    let layout = drawer_layout(rect.width() + SIDEBAR_W);
    let top = rect.top() + dy;
    let bottom = rect.bottom() + dy;
    let left = rect.left();
    let right = rect.right();

    {
        let painter = child.painter();
        painter.rect_filled(
            Rect::from_min_max(pos2(left, top), pos2(right, bottom)),
            0.0,
            p.surface,
        );
        painter.line_segment(
            [pos2(left, top + 0.5), pos2(right, top + 0.5)],
            egui::Stroke::new(1.0, p.border),
        );
    }

    match layout {
        DrawerLayout::Wide => draw_wide(app, &mut child, &p, reduced, &d, left, right, top),
        DrawerLayout::Narrow => draw_narrow(app, &mut child, &p, reduced, &d, left, right, top),
    }
}

fn status_color(p: &Palette, status: Status) -> egui::Color32 {
    match status {
        Status::Downloading => p.accent,
        Status::Paused => p.text_muted,
        Status::Queued => p.warning,
        Status::Done => p.success,
        Status::Error => p.danger,
    }
}

fn status_line(d: &Download) -> String {
    match d.status {
        Status::Downloading => format!(
            "Downloading · {}/{} connections",
            d.active_segments(),
            d.configured()
        ),
        Status::Paused => format!(
            "Paused · {}/{} connections",
            d.active_segments(),
            d.configured()
        ),
        Status::Queued => "Queued · waiting to start".to_owned(),
        Status::Done => "Completed".to_owned(),
        Status::Error => format!("Failed · {}", d.error.as_deref().unwrap_or("see the log")),
    }
}

fn short_status(d: &Download) -> String {
    match d.status {
        Status::Downloading => format!("Downloading · {}/{}", d.active_segments(), d.configured()),
        Status::Paused => format!("Paused · {}/{}", d.active_segments(), d.configured()),
        Status::Queued => "Queued".to_owned(),
        Status::Done => "Completed".to_owned(),
        Status::Error => "Failed".to_owned(),
    }
}

fn rate_text(d: &Download) -> String {
    if d.status == Status::Downloading && d.cur_speed > 0.0 {
        model::fmt_speed(d.cur_speed)
    } else {
        "—".to_owned()
    }
}

fn fields(d: &Download) -> [(&'static str, String); 4] {
    [
        ("SIZE", model::fmt_bytes(d.size)),
        (
            "DOWNLOADED",
            format!(
                "{} ({})",
                model::fmt_bytes(d.done()),
                model::fmt_percent(d.fraction())
            ),
        ),
        ("RATE", rate_text(d)),
        ("RESUME", "Supported".to_owned()),
    ]
}

fn segment_captions(d: &Download) -> (String, String) {
    match d.status {
        Status::Downloading => (
            format!(
                "{} · {} left",
                model::fmt_percent(d.fraction()),
                model::fmt_eta(d.eta().unwrap_or(0.0))
            ),
            format!("started {}", model::fmt_elapsed(d.elapsed)),
        ),
        Status::Paused => (
            format!("{} · paused", model::fmt_percent(d.fraction())),
            format!("started {}", model::fmt_elapsed(d.elapsed)),
        ),
        Status::Queued => (
            "Waiting for a free slot".to_owned(),
            "Queue position 1".to_owned(),
        ),
        Status::Done => (
            "Completed · 100%".to_owned(),
            "Saved to Downloads".to_owned(),
        ),
        Status::Error => (
            format!("{} · failed", model::fmt_percent(d.fraction())),
            "Can be retried".to_owned(),
        ),
    }
}

fn segment_range(s: &model::Segment, size: f64) -> String {
    if size >= model::GB {
        format!("{:.2}–{:.2} GB", s.start / model::GB, s.end / model::GB)
    } else {
        format!("{:.1}–{:.1} MB", s.start / model::MB, s.end / model::MB)
    }
}

fn draw_segments(painter: &egui::Painter, bar: Rect, d: &Download, p: &Palette) {
    let n = d.segments.len();
    if n == 0 {
        return;
    }
    let gap = if n <= 1 {
        0.0
    } else if n > 16 {
        1.0
    } else {
        2.0
    };
    let block_w = ((bar.width() - gap * (n as f32 - 1.0)) / n as f32).max(0.5);
    for (i, s) in d.segments.iter().enumerate() {
        let bx = bar.left() + i as f32 * (block_w + gap);
        let track = Rect::from_min_size(pos2(bx, bar.top()), vec2(block_w, bar.height()));
        painter.rect_filled(track, CornerRadius::same(2), p.border);
        if d.status == Status::Queued {
            continue;
        }
        let frac = s.fraction();
        if frac > 0.0 {
            let fw = (block_w * frac).clamp(1.0, block_w);
            let fill = Rect::from_min_size(track.min, vec2(fw, bar.height()));
            let live = s.active && !s.complete() && d.status == Status::Downloading;
            let color = match d.status {
                Status::Downloading => {
                    if live {
                        p.accent
                    } else {
                        with_alpha(p.accent, 0.55)
                    }
                }
                Status::Paused => with_alpha(p.text_muted, 0.85),
                Status::Done => with_alpha(p.accent, 0.8),
                Status::Queued => p.accent,
                Status::Error => p.danger,
            };
            painter.rect_filled(fill, CornerRadius::same(2), color);
        }
    }
}

/// Segments ordered for the connection tables: live ones first, then the rest.
fn ordered_segments(d: &Download) -> Vec<usize> {
    let mut order: Vec<usize> = (0..d.segments.len()).collect();
    order.sort_by_key(|&i| {
        let s = &d.segments[i];
        (!(s.active && !s.complete()), i)
    });
    order
}

#[allow(clippy::too_many_arguments)]
fn draw_wide(
    app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    reduced: bool,
    d: &Download,
    left: f32,
    right: f32,
    top: f32,
) {
    let painter = ui.painter().clone();
    let x0 = left + 16.0;
    let right_edge = right - 16.0;
    let col1_w = 286.0f32
        .min((right_edge - x0 - 200.0 - 36.0) * 0.45)
        .max(220.0);
    let col3_w = 292.0f32.min((right_edge - x0 - 36.0 - col1_w - 180.0).max(220.0));
    let gap = 18.0;
    let x3 = right_edge - col3_w;
    let x1 = x0 + col1_w + gap;
    let col2_w = (x3 - gap - x1).max(120.0);

    // ---- Column 1: file and 2x2 fields ----
    paint::elided(
        &painter,
        pos2(x0, top + 12.0),
        Align2::LEFT_TOP,
        &d.name,
        fonts::font(12.0, Weight::SemiBold),
        p.text,
        col1_w,
    );
    let sy = top + 38.0;
    painter.circle_filled(pos2(x0 + 3.5, sy), 3.0, status_color(p, d.status));
    paint::elided(
        &painter,
        pos2(x0 + 13.0, sy),
        Align2::LEFT_CENTER,
        &status_line(d),
        fonts::font(10.5, Weight::Medium),
        p.text_muted,
        col1_w - 13.0,
    );
    let f = fields(d);
    let cell_w = (col1_w - 14.0) / 2.0;
    for (i, (label, value)) in f.iter().enumerate() {
        let cx = x0 + (i % 2) as f32 * (cell_w + 14.0);
        let cy = top + 54.0 + (i / 2) as f32 * 28.0;
        paint::micro(&painter, pos2(cx, cy), Align2::LEFT_TOP, label, p);
        paint::elided(
            &painter,
            pos2(cx, cy + 13.0),
            Align2::LEFT_TOP,
            value,
            fonts::font(11.0, Weight::Medium),
            p.text,
            cell_w,
        );
    }

    // ---- Column 2: segment bar, captions and actions ----
    paint::micro(
        &painter,
        pos2(x1, top + 12.0),
        Align2::LEFT_TOP,
        &format!("SEGMENTS · {} CONNECTIONS", d.configured()),
        p,
    );
    let bar = Rect::from_min_size(pos2(x1, top + 29.0), vec2(col2_w, 12.0));
    draw_segments(&painter, bar, d, p);
    let (left_txt, right_txt) = segment_captions(d);
    let cy2 = top + 57.0;
    paint::text(
        &painter,
        pos2(x1, cy2),
        Align2::LEFT_CENTER,
        &left_txt,
        fonts::font(10.5, Weight::SemiBold),
        p.text,
    );
    paint::elided(
        &painter,
        pos2(x1 + col2_w, cy2),
        Align2::RIGHT_CENTER,
        &right_txt,
        fonts::font(10.0, Weight::Regular),
        p.text_muted,
        (col2_w - 170.0).max(40.0),
    );
    actions_wide(app, ui, p, reduced, d, x1, top + 79.0, 28.0);

    // ---- Column 3: connections table ----
    paint::micro(
        &painter,
        pos2(x3, top + 12.0),
        Align2::LEFT_TOP,
        "CONNECTIONS",
        p,
    );
    let hy = top + 31.0;
    let hfont = fonts::font(10.0, Weight::Medium);
    paint::text(
        &painter,
        pos2(x3, hy),
        Align2::LEFT_CENTER,
        "#",
        hfont.clone(),
        p.text_muted,
    );
    paint::text(
        &painter,
        pos2(x3 + 24.0, hy),
        Align2::LEFT_CENTER,
        "RANGE",
        hfont.clone(),
        p.text_muted,
    );
    paint::text(
        &painter,
        pos2(x3 + col3_w - 16.0, hy),
        Align2::RIGHT_CENTER,
        "SPEED",
        hfont,
        p.text_muted,
    );

    let order = ordered_segments(d);
    let mut ry = top + 46.5;
    for &i in order.iter().take(4) {
        let s = &d.segments[i];
        let live = s.active && !s.complete() && d.status == Status::Downloading;
        let paused = s.active && !s.complete() && d.status == Status::Paused;
        paint::text(
            &painter,
            pos2(x3, ry),
            Align2::LEFT_CENTER,
            &format!("#{}", i + 1),
            fonts::font(10.0, Weight::Medium),
            p.text_muted,
        );
        paint::text(
            &painter,
            pos2(x3 + 24.0, ry),
            Align2::LEFT_CENTER,
            &segment_range(s, d.size),
            fonts::font(10.0, Weight::Regular),
            p.text,
        );
        let (sp, sp_color) = if live {
            (model::fmt_speed(s.speed), p.text)
        } else if s.complete() {
            ("done".to_owned(), p.text_muted)
        } else if paused {
            ("paused".to_owned(), p.text_muted)
        } else {
            ("—".to_owned(), p.text_muted)
        };
        paint::text(
            &painter,
            pos2(x3 + col3_w - 16.0, ry),
            Align2::RIGHT_CENTER,
            &sp,
            fonts::font(10.0, Weight::Medium),
            sp_color,
        );
        let dot = if s.complete() {
            p.success
        } else if live {
            p.accent
        } else {
            with_alpha(p.text_muted, 0.5)
        };
        painter.circle_filled(pos2(x3 + col3_w - 4.0, ry), 3.0, dot);
        ry += 15.5;
    }

    let more = d.segments.len().saturating_sub(4);
    let fy = top + 108.0;
    if more > 0 {
        paint::text(
            &painter,
            pos2(x3, fy),
            Align2::LEFT_CENTER,
            &format!("{more} more"),
            fonts::font(10.0, Weight::Medium),
            p.text_muted,
        );
    }
    let va_rect = Rect::from_min_max(
        pos2(x3 + col3_w - 56.0, fy - 10.0),
        pos2(x3 + col3_w, fy + 10.0),
    );
    let va = ui.interact(va_rect, Id::unique(("view-all", d.id)), Sense::click());
    let vh = anim(
        ui.ctx(),
        reduced,
        Id::unique(("view-all-h", d.id)),
        va.hovered(),
        0.12,
    );
    paint::text(
        &painter,
        pos2(x3 + col3_w, fy),
        Align2::RIGHT_CENTER,
        "View all",
        fonts::font(10.0, Weight::SemiBold),
        with_alpha(p.accent, 0.78 + 0.22 * vh),
    );
    if va.clicked() {
        app.notify("The full connection table lives in Properties, not in this prototype");
    }
    va.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, "View all connections"));
}

#[allow(clippy::too_many_arguments)]
fn draw_narrow(
    app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    reduced: bool,
    d: &Download,
    left: f32,
    right: f32,
    top: f32,
) {
    let painter = ui.painter().clone();
    let x0 = left + 16.0;
    let right_edge = right - 16.0;
    let col_r_w = 236.0f32.min((right_edge - x0 - 320.0).max(190.0));
    let xr = right_edge - col_r_w;
    let left_w = (xr - 18.0 - x0).max(200.0);

    // ---- Left: name/status, 2x2 fields, segment bar, captions and actions ----
    paint::elided(
        &painter,
        pos2(x0, top + 8.5),
        Align2::LEFT_TOP,
        &d.name,
        fonts::font(11.5, Weight::SemiBold),
        p.text,
        (left_w - 116.0).max(60.0),
    );
    paint::text(
        &painter,
        pos2(x0 + left_w, top + 15.5),
        Align2::RIGHT_CENTER,
        &short_status(d),
        fonts::font(10.0, Weight::Medium),
        p.text_muted,
    );

    let f = fields(d);
    let cell_w = (left_w - 14.0) / 2.0;
    for (i, (label, value)) in f.iter().enumerate() {
        let cx = x0 + (i % 2) as f32 * (cell_w + 14.0);
        let cy = top + 26.0 + (i / 2) as f32 * 23.0;
        paint::micro(&painter, pos2(cx, cy), Align2::LEFT_TOP, label, p);
        paint::elided(
            &painter,
            pos2(cx, cy + 10.5),
            Align2::LEFT_TOP,
            value,
            fonts::font(10.5, Weight::Medium),
            p.text,
            cell_w,
        );
    }

    let bar = Rect::from_min_size(pos2(x0, top + 78.0), vec2(left_w, 10.0));
    draw_segments(&painter, bar, d, p);

    let (left_txt, right_txt) = segment_captions(d);
    let caption = match d.status {
        Status::Queued => left_txt,
        _ => format!("{left_txt} · {}", right_txt),
    };
    let cy = top + 107.0;
    actions_narrow(app, ui, p, reduced, d, x0, top + 94.0, 26.0, left_w);
    let actions_w = match d.status {
        Status::Downloading => 68.0 + 6.0 + 72.0,
        Status::Paused => 72.0 + 6.0 + 72.0,
        Status::Queued => 84.0 + 6.0 + 72.0,
        Status::Done => 82.0 + 6.0 + 96.0,
        Status::Error => 72.0 + 6.0 + 72.0,
    };
    paint::elided(
        &painter,
        pos2(x0, cy),
        Align2::LEFT_CENTER,
        &caption,
        fonts::font(10.0, Weight::SemiBold),
        p.text,
        (left_w - actions_w - 10.0).max(40.0),
    );

    // ---- Right: compact 2x4 connection grid ----
    paint::micro(
        &painter,
        pos2(xr, top + 11.0),
        Align2::LEFT_TOP,
        "CONNECTIONS",
        p,
    );
    let order = ordered_segments(d);
    let cell_w = (col_r_w - 10.0) / 2.0;
    for (pos, &i) in order.iter().take(8).enumerate() {
        let s = &d.segments[i];
        let col = pos % 2;
        let row = pos / 2;
        let cx = xr + col as f32 * (cell_w + 10.0);
        let cy = top + 36.0 + row as f32 * 17.0;
        let live = s.active && !s.complete() && d.status == Status::Downloading;
        let paused = s.active && !s.complete() && d.status == Status::Paused;
        let dot = if s.complete() {
            p.success
        } else if live {
            p.accent
        } else {
            with_alpha(p.text_muted, 0.5)
        };
        painter.circle_filled(pos2(cx + 3.0, cy), 2.8, dot);
        let text = if s.complete() {
            format!("#{} done", i + 1)
        } else if live {
            format!("#{} {}", i + 1, model::fmt_speed(s.speed))
        } else if paused {
            format!("#{} paused", i + 1)
        } else {
            format!("#{} idle", i + 1)
        };
        let color = if live { p.text } else { p.text_muted };
        paint::elided(
            &painter,
            pos2(cx + 11.0, cy),
            Align2::LEFT_CENTER,
            &text,
            fonts::font(10.0, Weight::Medium),
            color,
            cell_w - 12.0,
        );
    }
    let more = d.segments.len().saturating_sub(8);
    if more > 0 {
        paint::text(
            &painter,
            pos2(xr, top + 107.0),
            Align2::LEFT_CENTER,
            &format!("+{more} more connections"),
            fonts::font(10.0, Weight::Medium),
            p.text_muted,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn actions_wide(
    app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    reduced: bool,
    d: &Download,
    x: f32,
    y: f32,
    h: f32,
) {
    let gap = 8.0;
    let mut bx = x;
    match d.status {
        Status::Downloading => {
            let r = Rect::from_min_size(pos2(bx, y), vec2(76.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-primary", d.id)),
                r,
                "Pause",
                PillKind::Primary,
                p,
                reduced,
            )
            .clicked()
            {
                app.backend.toggle_pause(d.id);
            }
            bx += 76.0 + gap;
            let r = Rect::from_min_size(pos2(bx, y), vec2(78.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-danger", d.id)),
                r,
                "Cancel",
                PillKind::Danger,
                p,
                reduced,
            )
            .clicked()
            {
                app.backend.remove(d.id);
                app.selected = None;
                app.drawer_last = None;
                app.notify("Download removed · press R to reset the demo");
            }
        }
        Status::Paused | Status::Error => {
            let r = Rect::from_min_size(pos2(bx, y), vec2(80.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-primary", d.id)),
                r,
                "Resume",
                PillKind::Primary,
                p,
                reduced,
            )
            .clicked()
            {
                app.backend.toggle_pause(d.id);
            }
            bx += 80.0 + gap;
            let r = Rect::from_min_size(pos2(bx, y), vec2(78.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-danger", d.id)),
                r,
                "Cancel",
                PillKind::Danger,
                p,
                reduced,
            )
            .clicked()
            {
                app.backend.remove(d.id);
                app.selected = None;
                app.drawer_last = None;
                app.notify("Download removed · press R to reset the demo");
            }
        }
        Status::Queued => {
            let r = Rect::from_min_size(pos2(bx, y), vec2(88.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-primary", d.id)),
                r,
                "Start now",
                PillKind::Primary,
                p,
                reduced,
            )
            .clicked()
            {
                app.backend.start(d.id);
            }
            bx += 88.0 + gap;
            let r = Rect::from_min_size(pos2(bx, y), vec2(80.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-danger", d.id)),
                r,
                "Remove",
                PillKind::Danger,
                p,
                reduced,
            )
            .clicked()
            {
                app.backend.remove(d.id);
                app.selected = None;
                app.drawer_last = None;
                app.notify("Download removed · press R to reset the demo");
            }
        }
        Status::Done => {
            let r = Rect::from_min_size(pos2(bx, y), vec2(88.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-open-file", d.id)),
                r,
                "Open file",
                PillKind::Primary,
                p,
                reduced,
            )
            .clicked()
            {
                app.notify("Open file is not part of this shell prototype");
            }
            bx += 88.0 + gap;
            let r = Rect::from_min_size(pos2(bx, y), vec2(100.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-open-folder", d.id)),
                r,
                "Open folder",
                PillKind::Secondary,
                p,
                reduced,
            )
            .clicked()
            {
                app.notify("Open folder is not part of this shell prototype");
            }
        }
    }
}

/// Right-aligned actions for the narrow drawer.
#[allow(clippy::too_many_arguments)]
fn actions_narrow(
    app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    reduced: bool,
    d: &Download,
    x: f32,
    y: f32,
    h: f32,
    width: f32,
) {
    let gap = 6.0;
    let right = x + width;
    let remove = |app: &mut App| {
        app.backend.remove(d.id);
        app.selected = None;
        app.drawer_last = None;
        app.notify("Download removed · press R to reset the demo");
    };
    match d.status {
        Status::Downloading | Status::Paused | Status::Error => {
            let (primary_label, pw) = if d.status == Status::Downloading {
                ("Pause", 68.0)
            } else {
                ("Resume", 72.0)
            };
            let cancel = Rect::from_min_size(pos2(right - 72.0, y), vec2(72.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-danger", d.id)),
                cancel,
                "Cancel",
                PillKind::Danger,
                p,
                reduced,
            )
            .clicked()
            {
                remove(app);
                return;
            }
            let primary = Rect::from_min_size(pos2(right - 72.0 - gap - pw, y), vec2(pw, h));
            if paint::pill(
                ui,
                Id::unique(("act-primary", d.id)),
                primary,
                primary_label,
                PillKind::Primary,
                p,
                reduced,
            )
            .clicked()
            {
                app.backend.toggle_pause(d.id);
            }
        }
        Status::Queued => {
            let rem = Rect::from_min_size(pos2(right - 72.0, y), vec2(72.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-danger", d.id)),
                rem,
                "Remove",
                PillKind::Danger,
                p,
                reduced,
            )
            .clicked()
            {
                remove(app);
                return;
            }
            let start = Rect::from_min_size(pos2(right - 72.0 - gap - 84.0, y), vec2(84.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-primary", d.id)),
                start,
                "Start now",
                PillKind::Primary,
                p,
                reduced,
            )
            .clicked()
            {
                app.backend.start(d.id);
            }
        }
        Status::Done => {
            let folder = Rect::from_min_size(pos2(right - 96.0, y), vec2(96.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-open-folder", d.id)),
                folder,
                "Open folder",
                PillKind::Secondary,
                p,
                reduced,
            )
            .clicked()
            {
                app.notify("Open folder is not part of this shell prototype");
            }
            let file = Rect::from_min_size(pos2(right - 96.0 - gap - 82.0, y), vec2(82.0, h));
            if paint::pill(
                ui,
                Id::unique(("act-open-file", d.id)),
                file,
                "Open file",
                PillKind::Primary,
                p,
                reduced,
            )
            .clicked()
            {
                app.notify("Open file is not part of this shell prototype");
            }
        }
    }
}
