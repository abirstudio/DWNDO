//! Custom title bar, sidebar and status bar.

use egui::{
    Align2, Color32, CornerRadius, Id, Painter, Pos2, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, Vec2, ViewportCommand, pos2, vec2,
};

use crate::app::{App, Nav};
use crate::fonts::{self, Weight};
use crate::model::{self, Status};
use crate::paint::{self, Icon, anim};
use crate::theme::{Palette, with_alpha};

const CLOSE_HOVER: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);

pub fn title_bar(app: &App, ui: &mut Ui, rect: Rect) {
    let p = app.palette;
    let reduced = app.reduced_motion;
    let ctx = ui.ctx().clone();
    let painter = ui.painter().clone();
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

    // Brand mark and wordmark.
    let mark = Rect::from_min_size(
        pos2(rect.left() + 14.0, rect.top() + 7.0),
        Vec2::splat(18.0),
    );
    painter.rect_filled(mark, CornerRadius::same(5), p.accent);
    paint::icon(
        &painter,
        Icon::Download,
        mark.shrink(3.0),
        p.accent_ink,
        1.5,
    );
    paint::text(
        &painter,
        pos2(mark.right() + 8.0, rect.center().y - 1.0),
        Align2::LEFT_CENTER,
        "DWNDO",
        fonts::font(13.0, Weight::Bold),
        p.text,
    );

    // Caption buttons, 44x32 each.
    let close = Rect::from_min_size(
        pos2(rect.right() - 44.0, rect.top()),
        vec2(44.0, rect.height()),
    );
    let max = close.translate(vec2(-44.0, 0.0));
    let min = max.translate(vec2(-44.0, 0.0));

    // Drag region: everything left of the caption buttons.
    let drag_rect = Rect::from_min_max(
        pos2(rect.left() + 4.0, rect.top()),
        pos2(min.left() - 4.0, rect.bottom()),
    );
    let drag = ui.interact(drag_rect, Id::unique("title-drag"), Sense::click_and_drag());
    if drag.drag_started() {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }

    caption_button(
        ui,
        Id::unique("cap-min"),
        min,
        Icon::Minimize,
        false,
        &p,
        reduced,
        |ctx| {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        },
    );
    caption_button(
        ui,
        Id::unique("cap-max"),
        max,
        if maximized {
            Icon::Restore
        } else {
            Icon::Maximize
        },
        false,
        &p,
        reduced,
        |ctx| ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
    );
    caption_button(
        ui,
        Id::unique("cap-close"),
        close,
        Icon::Close,
        true,
        &p,
        reduced,
        |ctx| {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn caption_button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    icon_: Icon,
    is_close: bool,
    p: &crate::theme::Palette,
    reduced: bool,
    on_click: impl FnOnce(&egui::Context),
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
    let painter = ui.painter();
    if is_close {
        if hov > 0.001 {
            painter.rect_filled(rect, 0.0, with_alpha(CLOSE_HOVER, hov));
        }
        if press > 0.001 {
            painter.rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(0, 0, 0, (46.0 * press) as u8),
            );
        }
    } else if hov > 0.001 {
        painter.rect_filled(rect, 0.0, with_alpha(p.text, 0.09 * hov));
    }
    let glyph = rect.shrink2(vec2(14.0, 9.5));
    if is_close {
        if hov < 0.999 {
            paint::icon(painter, icon_, glyph, with_alpha(p.text, 1.0 - hov), 1.2);
        }
        if hov > 0.001 {
            paint::icon(painter, icon_, glyph, with_alpha(Color32::WHITE, hov), 1.2);
        }
    } else {
        paint::icon(painter, icon_, glyph, p.text, 1.2);
    }
    if resp.clicked() {
        on_click(ui.ctx());
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, format!("{icon_:?}")));
    resp
}

pub fn sidebar(app: &mut App, ui: &mut Ui, rect: Rect) {
    let item_w = rect.width() - 16.0;
    let active_n = app.backend.count(Status::Downloading);
    let top = [
        (Nav::Downloads, "Downloads", Icon::Download, Some(active_n)),
        (Nav::Queues, "Queues", Icon::Queues, None),
        (Nav::Scheduled, "Scheduled", Icon::Calendar, None),
        (Nav::History, "History", Icon::History, None),
    ];
    let mut y = rect.top() + 10.0;
    for (nav, label, icon_, badge) in top {
        let r = Rect::from_min_size(pos2(rect.left() + 8.0, y), vec2(item_w, 32.0));
        nav_item(app, ui, r, nav, label, icon_, badge);
        y += 34.0;
    }
    let settings = Rect::from_min_size(
        pos2(rect.left() + 8.0, rect.bottom() - 8.0 - 32.0),
        vec2(item_w, 32.0),
    );
    nav_item(
        app,
        ui,
        settings,
        Nav::Settings,
        "Settings",
        Icon::Settings,
        None,
    );
}

#[allow(clippy::too_many_arguments)]
fn nav_item(
    app: &mut App,
    ui: &mut Ui,
    rect: Rect,
    nav: Nav,
    label: &str,
    icon_: Icon,
    badge: Option<usize>,
) {
    let p = app.palette;
    let reduced = app.reduced_motion;
    let active = app.nav == nav;
    let id = Id::unique(("nav", label));
    let resp = ui.interact(rect, id, Sense::click());
    let hov = anim(ui.ctx(), reduced, id.with("hover"), resp.hovered(), 0.12);
    let press = anim(
        ui.ctx(),
        reduced,
        id.with("press"),
        resp.is_pointer_button_down_on(),
        0.09,
    );
    let painter = ui.painter();
    let r = rect.shrink2(vec2(press * 0.5, press * 0.75));
    let radius = CornerRadius::same(6);
    if active {
        painter.rect_filled(r, radius, p.accent_soft);
        // 2 px accent marker at the leading edge.
        let marker = Rect::from_center_size(pos2(r.left() + 4.0, r.center().y), vec2(2.0, 14.0));
        painter.rect_filled(marker, CornerRadius::same(1), p.accent);
    } else if hov > 0.001 {
        painter.rect_filled(r, radius, with_alpha(p.surface_hover, hov));
    }

    let icon_color = if active { p.accent } else { p.text_muted };
    let icon_rect = Rect::from_center_size(pos2(r.left() + 26.0, r.center().y), Vec2::splat(16.0));
    paint::icon(painter, icon_, icon_rect, icon_color, 1.4);

    let label_color = if active {
        p.text
    } else {
        with_alpha(p.text, 0.86)
    };
    let label_weight = if active {
        Weight::SemiBold
    } else {
        Weight::Medium
    };
    paint::text(
        painter,
        pos2(r.left() + 44.0, r.center().y),
        Align2::LEFT_CENTER,
        label,
        fonts::font(12.0, label_weight),
        label_color,
    );

    if let Some(n) = badge {
        paint::text(
            painter,
            pos2(r.right() - 10.0, r.center().y),
            Align2::RIGHT_CENTER,
            &n.to_string(),
            fonts::font(10.5, Weight::Medium),
            if active { p.accent } else { p.text_muted },
        );
    }

    if resp.clicked() && app.nav != nav {
        app.nav = nav;
        if nav != Nav::Downloads {
            app.notify(format!("{label} is not built yet"));
        }
    }
    resp.widget_info(|| egui::WidgetInfo::selected(Role::Button, true, active, label));
}

pub fn status_bar(app: &mut App, ui: &mut Ui, rect: Rect) {
    let p = app.palette;
    let reduced = app.reduced_motion;
    let ctx = ui.ctx().clone();
    let painter = ui.painter().clone();
    let cy = rect.center().y;

    // Left: transient notice, or the live counts.
    let (left, left_color) = if let Some((msg, _)) = &app.notice {
        (msg.clone(), p.text)
    } else {
        (
            format!(
                "{} active · {} queued · {} paused",
                app.backend.count(Status::Downloading),
                app.backend.count(Status::Queued),
                app.backend.count(Status::Paused)
            ),
            p.text_muted,
        )
    };
    let left_max = rect.width() - 240.0;
    paint::elided(
        &painter,
        pos2(rect.left() + 14.0, cy),
        Align2::LEFT_CENTER,
        &left,
        fonts::font(10.0, Weight::Medium),
        left_color,
        left_max.max(60.0),
    );

    // Right side, laid out right to left: theme, limiter, total, sparkline.
    let mut x = rect.right() - 8.0;
    let theme_rect = Rect::from_min_size(pos2(x - 24.0, rect.top() + 1.0), vec2(24.0, 20.0));
    x -= 26.0;
    let theme_icon = if p.is_dark() { Icon::Moon } else { Icon::Sun };
    let theme = paint::icon_button(
        ui,
        Id::unique("status-theme"),
        theme_rect,
        theme_icon,
        &p,
        reduced,
        p.text_muted,
    );
    let theme = theme.on_hover_text("Toggle theme (Ctrl+T)");
    if theme.clicked() {
        app.toggle_mode(&ctx);
    }

    let limiter_rect = Rect::from_min_size(pos2(x - 24.0, rect.top() + 1.0), vec2(24.0, 20.0));
    x -= 30.0;
    let limiter = paint::icon_button(
        ui,
        Id::unique("status-limiter"),
        limiter_rect,
        Icon::Gauge,
        &p,
        reduced,
        p.text_muted,
    );
    let limiter = limiter.on_hover_text("Speed limiter");
    if limiter.clicked() {
        app.notify("The speed limiter is not in this build yet");
    }

    let total = app.backend.total_speed();
    let total_text = format!("Total {}", model::fmt_speed(total));
    let total_font = fonts::font(10.5, Weight::SemiBold);
    let total_w = painter
        .layout_no_wrap(total_text.clone(), total_font.clone(), p.text)
        .size()
        .x;
    let total_rect = paint::text(
        &painter,
        pos2(x, cy),
        Align2::RIGHT_CENTER,
        &total_text,
        total_font,
        if app.backend.any_active() {
            p.text
        } else {
            p.text_muted
        },
    );
    let _ = total_rect;
    x -= total_w + 10.0;

    // 60 x 12 sparkline: twelve 3 px bars, 2 px gaps.
    let spark = Rect::from_min_size(pos2(x - 58.0, cy - 6.0), vec2(58.0, 12.0));
    let history = app.backend.history();
    let len = history.len();
    let start = len.saturating_sub(12);
    let recent = &history[start..];
    let max = recent.iter().fold(0.0f32, |m, v| m.max(*v)).max(1.0);
    let active = app.backend.any_active();
    for (i, value) in recent.iter().enumerate() {
        let h = ((*value / max) * 12.0).clamp(1.5, 12.0);
        let bar = Rect::from_min_size(
            pos2(spark.left() + i as f32 * 5.0, spark.bottom() - h),
            vec2(3.0, h),
        );
        let base = if active { p.accent } else { p.border };
        let color = if i + 1 == recent.len() && active {
            base
        } else {
            with_alpha(base, 0.65)
        };
        painter.rect_filled(bar, CornerRadius::same(1), color);
    }
}

/// The Settings view: the shell's preferences, each row acting at once.
pub fn settings_view(app: &mut App, ui: &mut Ui, content_rect: Rect) {
    let p = app.palette;
    let reduced = app.reduced_motion;
    let mut prefs = app.backend.preferences();
    let mut changed = false;
    let painter = ui.painter().clone();
    let x = content_rect.left() + 22.0;
    let y = content_rect.top() + 14.0;
    paint::tracked(
        &painter,
        pos2(x, y),
        Align2::LEFT_TOP,
        "Settings",
        fonts::font(26.0, Weight::SemiBold),
        p.text,
        -0.52,
    );

    // ---- Queue ----
    paint::micro(&painter, pos2(x, y + 50.0), Align2::LEFT_TOP, "QUEUE", &p);
    let row = y + 74.0;
    paint::text(
        &painter,
        pos2(x, row),
        Align2::LEFT_CENTER,
        "Downloads at once",
        fonts::font(11.5, Weight::Regular),
        p.text,
    );
    let minus = Rect::from_min_size(pos2(x + 190.0, row - 13.0), vec2(26.0, 26.0));
    let plus = Rect::from_min_size(pos2(x + 254.0, row - 13.0), vec2(26.0, 26.0));
    paint::text(
        &painter,
        pos2(x + 235.0, row),
        Align2::CENTER_CENTER,
        &prefs.max_active.to_string(),
        fonts::font(12.0, Weight::SemiBold),
        p.text,
    );
    if paint::pill(
        ui,
        Id::unique("pref-minus"),
        minus,
        "-",
        paint::PillKind::Secondary,
        &p,
        reduced,
    )
    .clicked()
        && prefs.max_active > 1
    {
        prefs.max_active -= 1;
        changed = true;
    }
    if paint::pill(
        ui,
        Id::unique("pref-plus"),
        plus,
        "+",
        paint::PillKind::Secondary,
        &p,
        reduced,
    )
    .clicked()
        && prefs.max_active < 16
    {
        prefs.max_active += 1;
        changed = true;
    }

    // ---- Removing ----
    paint::micro(
        &painter,
        pos2(x, y + 116.0),
        Align2::LEFT_TOP,
        "REMOVING",
        &p,
    );
    let mut ty = y + 142.0;
    if toggle(
        ui,
        &painter,
        pos2(x, ty),
        "settings",
        "Ask before removing a download",
        prefs.confirm_remove,
        &p,
    ) {
        prefs.confirm_remove = !prefs.confirm_remove;
        changed = true;
    }
    ty += 30.0;
    if toggle(
        ui,
        &painter,
        pos2(x, ty),
        "settings",
        "Also delete the file from disk",
        prefs.remove_files,
        &p,
    ) {
        prefs.remove_files = !prefs.remove_files;
        changed = true;
    }

    // ---- Completion ----
    paint::micro(
        &painter,
        pos2(x, y + 194.0),
        Align2::LEFT_TOP,
        "WHEN A DOWNLOAD COMPLETES",
        &p,
    );
    ty = y + 220.0;
    if toggle(
        ui,
        &painter,
        pos2(x, ty),
        "settings",
        "Open the file",
        prefs.open_file_on_complete,
        &p,
    ) {
        prefs.open_file_on_complete = !prefs.open_file_on_complete;
        changed = true;
    }
    ty += 30.0;
    if toggle(
        ui,
        &painter,
        pos2(x, ty),
        "settings",
        "Show it in its folder",
        prefs.open_folder_on_complete,
        &p,
    ) {
        prefs.open_folder_on_complete = !prefs.open_folder_on_complete;
        changed = true;
    }

    if changed {
        app.backend.set_preferences(prefs);
    }
}

/// A checkbox row: the box and its label, the whole row clickable. Returns whether it was
/// clicked (the caller flips its own value).
pub fn toggle(
    ui: &mut Ui,
    painter: &Painter,
    at: Pos2,
    place: &'static str,
    label: &str,
    on: bool,
    p: &Palette,
) -> bool {
    let row = Rect::from_min_size(pos2(at.x, at.y - 10.0), vec2(380.0, 24.0));
    let resp = ui.interact(row, Id::unique((place, label)), Sense::click());
    let box_ = Rect::from_min_size(pos2(at.x, at.y - 8.0), Vec2::splat(16.0));
    painter.rect_filled(
        box_,
        CornerRadius::same(4),
        if on { p.accent } else { p.content },
    );
    painter.rect_stroke(
        box_,
        CornerRadius::same(4),
        Stroke::new(1.0, if on { p.accent } else { p.border }),
        StrokeKind::Inside,
    );
    if on {
        let ink = p.window;
        painter.line_segment(
            [
                box_.left_top() + vec2(4.0, 8.0),
                box_.left_top() + vec2(7.0, 11.0),
            ],
            Stroke::new(1.6, ink),
        );
        painter.line_segment(
            [
                box_.left_top() + vec2(7.0, 11.0),
                box_.left_top() + vec2(12.0, 5.0),
            ],
            Stroke::new(1.6, ink),
        );
    }
    paint::text(
        painter,
        pos2(at.x + 26.0, at.y),
        Align2::LEFT_CENTER,
        label,
        fonts::font(11.5, Weight::Regular),
        p.text,
    );
    resp.clicked()
}

/// The Queues view: what runs, what waits, and how many may run at once.
pub fn queues_view(app: &mut App, ui: &mut Ui, content_rect: Rect) {
    let p = app.palette;
    let reduced = app.reduced_motion;
    let rows = app.backend.rows();
    let running: Vec<_> = rows
        .iter()
        .filter(|d| d.status == Status::Downloading)
        .cloned()
        .collect();
    let waiting: Vec<_> = rows
        .iter()
        .filter(|d| d.status == Status::Queued)
        .cloned()
        .collect();
    let paused = rows.iter().filter(|d| d.status == Status::Paused).count();
    let mut prefs = app.backend.preferences();
    let mut changed = false;
    let painter = ui.painter().clone();
    let x = content_rect.left() + 22.0;
    let y = content_rect.top() + 14.0;
    paint::tracked(
        &painter,
        pos2(x, y),
        Align2::LEFT_TOP,
        "Queues",
        fonts::font(26.0, Weight::SemiBold),
        p.text,
        -0.52,
    );
    paint::text(
        &painter,
        pos2(x, y + 40.0),
        Align2::LEFT_TOP,
        "Main download queue",
        fonts::font(13.0, Weight::SemiBold),
        p.text,
    );
    paint::text(
        &painter,
        pos2(x, y + 60.0),
        Align2::LEFT_TOP,
        &format!(
            "{} running · {} waiting · {} paused",
            running.len(),
            waiting.len(),
            paused
        ),
        fonts::font(10.5, Weight::Regular),
        p.text_muted,
    );

    // The limit, changed in place.
    let row = y + 96.0;
    paint::text(
        &painter,
        pos2(x, row),
        Align2::LEFT_CENTER,
        "Downloads at once",
        fonts::font(11.5, Weight::Regular),
        p.text,
    );
    let minus = Rect::from_min_size(pos2(x + 190.0, row - 13.0), vec2(26.0, 26.0));
    let plus = Rect::from_min_size(pos2(x + 254.0, row - 13.0), vec2(26.0, 26.0));
    paint::text(
        &painter,
        pos2(x + 235.0, row),
        Align2::CENTER_CENTER,
        &prefs.max_active.to_string(),
        fonts::font(12.0, Weight::SemiBold),
        p.text,
    );
    if paint::pill(
        ui,
        Id::unique("queue-minus"),
        minus,
        "-",
        paint::PillKind::Secondary,
        &p,
        reduced,
    )
    .clicked()
        && prefs.max_active > 1
    {
        prefs.max_active -= 1;
        changed = true;
    }
    if paint::pill(
        ui,
        Id::unique("queue-plus"),
        plus,
        "+",
        paint::PillKind::Secondary,
        &p,
        reduced,
    )
    .clicked()
        && prefs.max_active < 16
    {
        prefs.max_active += 1;
        changed = true;
    }

    // What runs and what waits, in order.
    let mut ly = y + 140.0;
    let mut section = |painter: &Painter, ly: &mut f32, title: &str, list: &[model::Download]| {
        paint::micro(painter, pos2(x, *ly), Align2::LEFT_TOP, title, &p);
        *ly += 20.0;
        if list.is_empty() {
            paint::text(
                painter,
                pos2(x, *ly),
                Align2::LEFT_TOP,
                "Nothing",
                fonts::font(10.5, Weight::Regular),
                p.text_muted,
            );
            *ly += 24.0;
        }
        for d in list {
            paint::text(
                painter,
                pos2(x, *ly),
                Align2::LEFT_TOP,
                &format!(
                    "{} · {} · {}%",
                    d.name,
                    model::fmt_speed(d.cur_speed),
                    (d.fraction() * 100.0).round() as i64
                ),
                fonts::font(10.5, Weight::Regular),
                p.text,
            );
            *ly += 22.0;
        }
        *ly += 8.0;
    };
    section(&painter, &mut ly, "RUNNING", &running);
    section(&painter, &mut ly, "WAITING", &waiting);

    if changed {
        app.backend.set_preferences(prefs);
    }
}

/// The History view: the downloads that finished, newest first.
pub fn history_view(app: &mut App, ui: &mut Ui, content_rect: Rect) {
    let p = app.palette;
    let rows = app.backend.rows();
    let mut done: Vec<_> = rows
        .into_iter()
        .filter(|d| d.status == Status::Done)
        .collect();
    done.reverse();
    let painter = ui.painter().clone();
    let x = content_rect.left() + 22.0;
    let y = content_rect.top() + 14.0;
    paint::tracked(
        &painter,
        pos2(x, y),
        Align2::LEFT_TOP,
        "History",
        fonts::font(26.0, Weight::SemiBold),
        p.text,
        -0.52,
    );
    paint::text(
        &painter,
        pos2(x, y + 40.0),
        Align2::LEFT_TOP,
        &format!("{} completed", done.len()),
        fonts::font(10.5, Weight::Regular),
        p.text_muted,
    );
    let mut ly = y + 72.0;
    if done.is_empty() {
        paint::text(
            &painter,
            pos2(x, ly),
            Align2::LEFT_TOP,
            "Nothing finished yet.",
            fonts::font(10.5, Weight::Regular),
            p.text_muted,
        );
    }
    for d in &done {
        paint::text(
            &painter,
            pos2(x, ly),
            Align2::LEFT_TOP,
            &d.name,
            fonts::font(11.5, Weight::Regular),
            p.text,
        );
        paint::text(
            &painter,
            pos2(x + 380.0, ly),
            Align2::LEFT_TOP,
            &format!("{} · {}", d.host, model::fmt_bytes(d.size)),
            fonts::font(10.5, Weight::Regular),
            p.text_muted,
        );
        ly += 22.0;
    }
}

/// Empty in-shell views for the sidebar entries the spike does not build.
pub fn placeholder_view(app: &mut App, ui: &mut Ui, content_rect: Rect) {
    let p = app.palette;
    let reduced = app.reduced_motion;
    let painter = ui.painter().clone();
    let title = match app.nav {
        Nav::Scheduled => "Scheduled",
        _ => return,
    };
    let x = content_rect.left() + 22.0;
    let y = content_rect.top() + 14.0;
    paint::tracked(
        &painter,
        pos2(x, y),
        Align2::LEFT_TOP,
        title,
        fonts::font(26.0, Weight::SemiBold),
        p.text,
        -0.52,
    );
    paint::text(
        &painter,
        pos2(x, y + 38.0),
        Align2::LEFT_TOP,
        "Not built yet. The Downloads view and the Settings page work today;",
        fonts::font(10.5, Weight::Regular),
        p.text_muted,
    );
    paint::text(
        &painter,
        pos2(x, y + 54.0),
        Align2::LEFT_TOP,
        "the title bar, the sidebar, the details drawer and the status bar work everywhere.",
        fonts::font(10.5, Weight::Regular),
        p.text_muted,
    );
    let btn = Rect::from_min_size(pos2(x, y + 84.0), vec2(150.0, 30.0));
    let back = paint::pill(
        ui,
        Id::unique("placeholder-back"),
        btn,
        "Back to Downloads",
        paint::PillKind::Primary,
        &p,
        reduced,
    );
    if back.clicked() {
        app.nav = Nav::Downloads;
    }
}
