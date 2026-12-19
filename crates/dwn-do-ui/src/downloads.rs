//! Downloads view: header, search, filter chips, column header, rows, empty state.

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Margin, Rect, Role, Sense, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2, widgets::TextEdit,
};

use crate::app::{App, Filter};
use crate::fonts::{self, Weight};
use crate::layout::{self, list_columns};
use crate::model::{self, Download, Status};
use crate::paint::{self, Icon, PillKind, anim};
use crate::theme::{Palette, with_alpha};

struct ColRects {
    size: Option<Rect>,
    progress: Rect,
    speed: Option<Rect>,
    eta: Option<Rect>,
    name_right: f32,
}

fn col_rects(inner: Rect, c: layout::ListColumns, top: f32, height: f32) -> ColRects {
    let mut x = inner.right() - 6.0;
    let from_right = |x_right: f32, w: f32| {
        Rect::from_min_max(pos2(x_right - w, top), pos2(x_right, top + height))
    };
    let eta = if c.eta {
        let r = from_right(x, 60.0);
        x -= 60.0 + 14.0;
        Some(r)
    } else {
        None
    };
    let speed = if c.speed {
        let r = from_right(x, 86.0);
        x -= 86.0 + 14.0;
        Some(r)
    } else {
        None
    };
    let size = if c.size {
        let r = from_right(x, 66.0);
        x -= 66.0 + 14.0;
        Some(r)
    } else {
        None
    };
    let progress = {
        let r = from_right(x, 44.0);
        x -= 44.0 + 10.0;
        r
    };
    ColRects {
        size,
        progress,
        speed,
        eta,
        name_right: x - 2.0,
    }
}

fn text_w(painter: &egui::Painter, s: &str, font: &FontId) -> f32 {
    painter
        .layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x
}

pub fn show(app: &mut App, ui: &mut Ui, content_rect: Rect) {
    let p = app.palette;
    let reduced = app.reduced_motion;
    let ctx = ui.ctx().clone();
    let painter = ui.painter().clone();
    let inner = Rect::from_min_max(
        pos2(content_rect.left() + 22.0, content_rect.top() + 12.0),
        pos2(content_rect.right() - 22.0, content_rect.bottom()),
    );
    if inner.width() < 120.0 || inner.height() < 160.0 {
        return;
    }
    let list_bottom = content_rect.bottom()
        - if app.drawer_reserved() {
            crate::app::DRAWER_H
        } else {
            0.0
        };

    // ---- Header: title, live subtitle, search and Add URL ----
    paint::tracked(
        &painter,
        pos2(inner.left(), inner.top() + 2.0),
        Align2::LEFT_TOP,
        "Downloads",
        fonts::font(26.0, Weight::SemiBold),
        p.text,
        -0.52,
    );
    let subtitle = format!(
        "{} active · {} total",
        app.backend.count(Status::Downloading),
        model::fmt_speed(app.backend.total_speed())
    );
    paint::text(
        &painter,
        pos2(inner.left(), inner.top() + 37.0),
        Align2::LEFT_TOP,
        &subtitle,
        fonts::font(10.5, Weight::Regular),
        p.text_muted,
    );

    let ctrl_y = inner.top() + 3.0;
    let ctrl_h = 30.0;
    let add_rect = Rect::from_min_size(pos2(inner.right() - 96.0, ctrl_y), vec2(96.0, ctrl_h));
    let add = paint::pill(
        ui,
        Id::unique("add-url"),
        add_rect,
        "Add URL",
        PillKind::Primary,
        &p,
        reduced,
    );
    if add.clicked() {
        app.notify("Add URL is not part of this shell prototype");
    }
    let add = add.on_hover_text("Add URL (Ctrl+N)");
    add.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, "Add URL"));

    let search_id = App::search_id();
    if app.search_open {
        let field_rect = Rect::from_min_size(
            pos2(add_rect.left() - 8.0 - 200.0, ctrl_y),
            vec2(200.0, ctrl_h),
        );
        let focused = ctx.memory(|m| m.focused()) == Some(search_id);
        painter.rect_filled(field_rect, CornerRadius::same(15), p.surface);
        if focused {
            painter.rect_stroke(
                field_rect,
                CornerRadius::same(15),
                Stroke::new(1.5, p.focus),
                StrokeKind::Inside,
            );
        } else {
            painter.rect_stroke(
                field_rect,
                CornerRadius::same(15),
                Stroke::new(1.0, p.border),
                StrokeKind::Inside,
            );
        }
        paint::icon(
            &painter,
            Icon::Search,
            Rect::from_center_size(
                pos2(field_rect.left() + 16.0, field_rect.center().y),
                Vec2::splat(13.0),
            ),
            if focused { p.accent } else { p.text_muted },
            1.3,
        );
        let text_rect = Rect::from_min_max(
            pos2(field_rect.left() + 28.0, field_rect.top() + 2.0),
            pos2(field_rect.right() - 28.0, field_rect.bottom() - 2.0),
        );
        let edit = TextEdit::singleline(&mut app.search)
            .id(search_id)
            .font(fonts::font(11.5, Weight::Medium))
            .text_color(p.text)
            .hint_text("Search")
            .frame(egui::Frame::NONE)
            // Center the text, cursor and hint vertically in the pill. The default is
            // top-aligned, which leaves the glyphs sitting above the icon and clear button.
            .align(Align2::LEFT_CENTER)
            .margin(Margin::symmetric(0, 6))
            .desired_width(text_rect.width());
        let resp = ui.put(text_rect, edit);
        if app.search_focus_pending {
            resp.request_focus();
            app.search_focus_pending = false;
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(Role::TextInput, true, "Search downloads"));

        let x_rect = Rect::from_center_size(
            pos2(field_rect.right() - 15.0, field_rect.center().y),
            Vec2::splat(18.0),
        );
        let xr = ui.interact(x_rect, Id::unique("search-close"), Sense::click());
        let xh = anim(
            &ctx,
            reduced,
            Id::unique("search-close-h"),
            xr.hovered(),
            0.12,
        );
        if xh > 0.001 {
            painter.circle_filled(x_rect.center(), 9.0, with_alpha(p.surface_hover, xh));
        }
        paint::icon(&painter, Icon::Close, x_rect.shrink(4.5), p.text_muted, 1.2);
        if xr.clicked() {
            app.close_search(&ctx);
        }
        let xr = xr.on_hover_text("Close search (Esc)");
        xr.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, "Close search"));
    } else {
        let btn_rect = Rect::from_min_size(
            pos2(add_rect.left() - 8.0 - ctrl_h, ctrl_y),
            Vec2::splat(ctrl_h),
        );
        let id = Id::unique("search-open");
        let resp = ui.interact(btn_rect, id, Sense::click());
        let hov = anim(&ctx, reduced, id.with("hover"), resp.hovered(), 0.12);
        let press = anim(
            &ctx,
            reduced,
            id.with("press"),
            resp.is_pointer_button_down_on(),
            0.09,
        );
        let r = btn_rect.shrink(press * 0.75);
        let center = r.center();
        let radius = r.width() / 2.0;
        painter.circle_filled(center, radius, p.surface);
        if hov > 0.001 {
            painter.circle_filled(center, radius, with_alpha(p.surface_hover, hov));
        }
        painter.circle_stroke(center, radius - 0.5, Stroke::new(1.0, p.border));
        paint::icon(&painter, Icon::Search, r.shrink(8.5), p.text, 1.4);
        if resp.clicked() {
            app.search_open = true;
            app.search.clear();
            app.search_focus_pending = true;
        }
        let resp = resp.on_hover_text("Search (Ctrl+F)");
        resp.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, "Search"));
    }

    // ---- Filter chips ----
    let chips_y = inner.top() + 62.0;
    let counts = [
        (Filter::All, "All", app.backend.rows().len()),
        (
            Filter::Active,
            "Active",
            app.backend.count(Status::Downloading) + app.backend.count(Status::Paused),
        ),
        (Filter::Queued, "Queued", app.backend.count(Status::Queued)),
        (Filter::Done, "Done", app.backend.count(Status::Done)),
    ];
    let mut cx = inner.left();
    for (filter, label, count) in counts {
        let label_font = fonts::font(11.5, Weight::SemiBold);
        let count_font = fonts::font(10.5, Weight::Medium);
        let count_text = count.to_string();
        let lw = text_w(&painter, label, &label_font);
        let cw = text_w(&painter, &count_text, &count_font);
        let w = 12.0 + lw + 6.0 + cw + 12.0;
        let r = Rect::from_min_size(pos2(cx, chips_y), vec2(w, 26.0));
        let id = Id::unique(("filter", label));
        let resp = ui.interact(r, id, Sense::click());
        let selected = app.filter == filter;
        let hov = anim(&ctx, reduced, id.with("hover"), resp.hovered(), 0.12);
        let press = anim(
            &ctx,
            reduced,
            id.with("press"),
            resp.is_pointer_button_down_on(),
            0.09,
        );
        let rr = r.shrink(press * 0.75);
        let radius = CornerRadius::same(13);
        if selected {
            painter.rect_filled(rr, radius, p.control);
            paint::text(
                &painter,
                pos2(rr.left() + 12.0, rr.center().y),
                Align2::LEFT_CENTER,
                label,
                label_font,
                p.control_ink,
            );
            paint::text(
                &painter,
                pos2(rr.right() - 12.0, rr.center().y),
                Align2::RIGHT_CENTER,
                &count_text,
                count_font,
                with_alpha(p.control_ink, 0.62),
            );
        } else {
            if hov > 0.001 {
                painter.rect_filled(rr, radius, with_alpha(p.surface_hover, hov));
            }
            painter.rect_stroke(rr, radius, Stroke::new(1.0, p.border), StrokeKind::Inside);
            paint::text(
                &painter,
                pos2(rr.left() + 12.0, rr.center().y),
                Align2::LEFT_CENTER,
                label,
                label_font,
                if hov > 0.5 { p.text } else { p.text_muted },
            );
            paint::text(
                &painter,
                pos2(rr.right() - 12.0, rr.center().y),
                Align2::RIGHT_CENTER,
                &count_text,
                count_font,
                p.text_muted,
            );
        }
        if resp.clicked() {
            app.filter = filter;
        }
        resp.widget_info(|| {
            egui::WidgetInfo::selected(Role::Button, true, selected, format!("{label} {count}"))
        });
        cx += w + 8.0;
    }

    // ---- Column header ----
    let col_cfg = list_columns(content_rect.width());
    let header_y = chips_y + 26.0 + 10.0;
    let header = col_rects(inner, col_cfg, header_y, 20.0);
    let micro_font = fonts::font(10.0, Weight::Medium);
    let hcy = header_y + 10.0;
    paint::tracked(
        &painter,
        pos2(inner.left() + 8.0, hcy),
        Align2::LEFT_CENTER,
        "NAME",
        micro_font.clone(),
        p.text_muted,
        0.8,
    );
    if let Some(r) = header.size {
        paint::tracked(
            &painter,
            pos2(r.right(), hcy),
            Align2::RIGHT_CENTER,
            "SIZE",
            micro_font.clone(),
            p.text_muted,
            0.8,
        );
    }
    paint::tracked(
        &painter,
        pos2(header.progress.right(), hcy),
        Align2::RIGHT_CENTER,
        "PROGRESS",
        micro_font.clone(),
        p.text_muted,
        0.8,
    );
    if let Some(r) = header.speed {
        paint::tracked(
            &painter,
            pos2(r.right(), hcy),
            Align2::RIGHT_CENTER,
            "SPEED",
            micro_font.clone(),
            p.text_muted,
            0.8,
        );
    }
    if let Some(r) = header.eta {
        paint::tracked(
            &painter,
            pos2(r.right(), hcy),
            Align2::RIGHT_CENTER,
            "ETA",
            micro_font,
            p.text_muted,
            0.8,
        );
    }
    let hair_y = header_y + 20.5;
    painter.line_segment(
        [pos2(inner.left(), hair_y), pos2(inner.right(), hair_y)],
        Stroke::new(1.0, p.border),
    );
    let rows_top = header_y + 21.0;

    // ---- Rows ----
    let visible = app.visible_ids();
    if visible.is_empty() {
        let library_empty = app.backend.rows().is_empty();
        let cx = inner.center().x;
        let y = rows_top + 74.0;
        let (title, hint, action) = if library_empty {
            (
                "No downloads yet",
                "Add a URL to start downloading.",
                "Add URL",
            )
        } else {
            (
                "No downloads match",
                "Try another filter, or clear the search.",
                "Clear",
            )
        };
        paint::text(
            &painter,
            pos2(cx, y),
            Align2::CENTER_CENTER,
            title,
            fonts::font(13.0, Weight::SemiBold),
            p.text,
        );
        paint::text(
            &painter,
            pos2(cx, y + 20.0),
            Align2::CENTER_CENTER,
            hint,
            fonts::font(10.5, Weight::Regular),
            p.text_muted,
        );
        let empty_rect = Rect::from_center_size(pos2(cx, y + 54.0), vec2(96.0, 28.0));
        let empty = paint::pill(
            ui,
            Id::unique("empty-action"),
            empty_rect,
            action,
            if library_empty {
                PillKind::Primary
            } else {
                PillKind::Secondary
            },
            &p,
            reduced,
        );
        if empty.clicked() {
            if library_empty {
                app.notify("Add URL is not part of this shell prototype");
            } else {
                app.filter = Filter::All;
                app.close_search(&ctx);
            }
        }
    } else {
        let total = visible.len();
        for (idx, &id) in visible.iter().enumerate() {
            let Some(d) = app.backend.get(id) else {
                continue;
            };
            let row_rect = Rect::from_min_size(
                pos2(inner.left(), rows_top + idx as f32 * 42.0),
                vec2(inner.width(), 42.0),
            );
            row(
                app,
                ui,
                &painter,
                &p,
                reduced,
                &ctx,
                row_rect,
                &d,
                col_cfg,
                inner,
                idx + 1 == total,
            );
        }
    }

    // ---- Key hints at the bottom of the list area ----
    paint::elided(
        &painter,
        pos2(inner.left(), list_bottom - 10.0),
        Align2::LEFT_BOTTOM,
        "Space pause · Ctrl+F search · Ctrl+T theme · R reset demo",
        fonts::font(10.0, Weight::Medium),
        p.text_muted,
        (inner.width() - 8.0).max(40.0),
    );
}

#[allow(clippy::too_many_arguments)]
fn row(
    app: &mut App,
    ui: &mut Ui,
    painter: &egui::Painter,
    p: &Palette,
    reduced: bool,
    ctx: &egui::Context,
    row_rect: Rect,
    d: &Download,
    col_cfg: layout::ListColumns,
    inner: Rect,
    last_row: bool,
) {
    let selected = app.selected == Some(d.id);
    let hovered = ui.rect_contains_pointer(row_rect);
    let row_id = Id::unique(("row", d.id));
    let hov = anim(ctx, reduced, row_id.with("hover"), hovered, 0.12);
    let cy = row_rect.center().y;

    if selected {
        painter.rect_filled(row_rect, CornerRadius::same(6), p.accent_soft);
    } else if hov > 0.001 {
        painter.rect_filled(
            row_rect,
            CornerRadius::same(6),
            with_alpha(p.surface_hover, hov),
        );
    }

    let cols = col_rects(inner, col_cfg, row_rect.top(), row_rect.height());

    // Type chip.
    let chip = Rect::from_min_size(
        pos2(row_rect.left() + 8.0, row_rect.top() + 9.0),
        Vec2::splat(24.0),
    );
    let (chip_bg, chip_fg) = p.kind_colors(d.kind);
    painter.rect_filled(chip, CornerRadius::same(6), chip_bg);
    paint::tracked(
        painter,
        chip.center(),
        Align2::CENTER_CENTER,
        d.kind.label(),
        fonts::font(9.5, Weight::Bold),
        chip_fg,
        0.2,
    );

    // Name, meta, thin progress bar.
    let text_x = chip.right() + 8.0;
    let name_w = (cols.name_right - text_x).max(24.0);
    paint::elided(
        painter,
        pos2(text_x, row_rect.top() + 4.5),
        Align2::LEFT_TOP,
        &d.name,
        fonts::font(11.5, Weight::SemiBold),
        p.text,
        name_w,
    );
    let meta = match d.status {
        Status::Downloading => format!(
            "{} · {}/{} conns",
            d.host,
            d.active_segments(),
            d.configured()
        ),
        Status::Paused => format!(
            "{} · paused · {}/{} conns",
            d.host,
            d.active_segments(),
            d.configured()
        ),
        Status::Queued => format!("{} · waiting for a slot · {} conns", d.host, d.configured()),
        Status::Done => format!("{} · completed", d.host),
        Status::Error => format!("{} · failed", d.host),
    };
    paint::elided(
        painter,
        pos2(text_x, row_rect.top() + 19.5),
        Align2::LEFT_TOP,
        &meta,
        fonts::font(10.0, Weight::Regular),
        p.text_muted,
        name_w,
    );
    let bar = Rect::from_min_size(pos2(text_x, row_rect.top() + 34.5), vec2(name_w, 2.0));
    painter.rect_filled(bar, CornerRadius::same(1), p.border);
    if d.fraction() > 0.0 {
        let fill_w = (bar.width() * d.fraction()).clamp(1.0, bar.width());
        let fill_color = match d.status {
            Status::Downloading => p.accent,
            Status::Paused => p.text_muted,
            Status::Done => p.success,
            Status::Queued => p.accent,
            Status::Error => p.danger,
        };
        painter.rect_filled(
            Rect::from_min_size(bar.min, vec2(fill_w, 2.0)),
            CornerRadius::same(1),
            fill_color,
        );
    }

    // Right-aligned columns; the last visible one fades under the hover action button.
    let last_eta = col_cfg.eta;
    let last_speed = !col_cfg.eta && col_cfg.speed;
    let last_size = !col_cfg.eta && !col_cfg.speed && col_cfg.size;
    let last_progress = !col_cfg.eta && !col_cfg.speed && !col_cfg.size;
    let fade = |is_last: bool| -> f32 {
        if is_last {
            (1.0 - hov).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };

    if let Some(r) = cols.size {
        let f = fade(last_size);
        if f > 0.01 {
            paint::text(
                painter,
                pos2(r.right(), cy),
                Align2::RIGHT_CENTER,
                &model::fmt_bytes(d.size),
                fonts::font(10.5, Weight::Regular),
                with_alpha(p.text_muted, f),
            );
        }
    }
    {
        let f = fade(last_progress);
        if f > 0.01 {
            paint::text(
                painter,
                pos2(cols.progress.right(), cy),
                Align2::RIGHT_CENTER,
                &model::fmt_percent(d.fraction()),
                fonts::font(11.5, Weight::SemiBold),
                with_alpha(p.text, f),
            );
        }
    }
    if let Some(r) = cols.speed {
        let f = fade(last_speed);
        if f > 0.01 {
            let (s, color) = match d.status {
                Status::Downloading => (model::fmt_speed(d.cur_speed), p.text),
                _ => ("—".to_owned(), p.text_muted),
            };
            paint::text(
                painter,
                pos2(r.right(), cy),
                Align2::RIGHT_CENTER,
                &s,
                fonts::font(11.5, Weight::SemiBold),
                with_alpha(color, f),
            );
        }
    }
    if let Some(r) = cols.eta {
        let f = fade(last_eta);
        if f > 0.01 {
            let s = match d.eta() {
                Some(secs) => model::fmt_eta(secs),
                None if d.status == Status::Done => "done".to_owned(),
                None => "—".to_owned(),
            };
            paint::text(
                painter,
                pos2(r.right(), cy),
                Align2::RIGHT_CENTER,
                &s,
                fonts::font(11.0, Weight::Medium),
                with_alpha(p.text_muted, f),
            );
        }
    }

    if !last_row {
        let y = row_rect.bottom() - 0.5;
        painter.line_segment(
            [pos2(inner.left() + 8.0, y), pos2(inner.right() - 8.0, y)],
            Stroke::new(1.0, with_alpha(p.border, 0.8)),
        );
    }

    let row_resp = ui.interact(row_rect, row_id, Sense::click());

    // Hover action: pause / resume / start, floating over the last column.
    let mut action_clicked = false;
    if hov > 0.02 && d.status != Status::Done {
        let center = pos2(inner.right() - 17.0, cy);
        let radius = 11.0 * (0.86 + 0.14 * hov);
        let btn_rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0 + 4.0));
        let btn_id = Id::unique(("row-action", d.id));
        let (icon_, label) = match d.status {
            Status::Downloading => (Icon::Pause, "Pause download"),
            Status::Paused => (Icon::Play, "Resume download"),
            Status::Queued => (Icon::Play, "Start download"),
            Status::Done => (Icon::Check, "Completed"),
            Status::Error => (Icon::Play, "Retry download"),
        };
        let btn = ui.interact(btn_rect, btn_id, Sense::click());
        let press = anim(
            ctx,
            reduced,
            btn_id.with("press"),
            btn.is_pointer_button_down_on(),
            0.09,
        );
        let r = radius - 0.8 * press;
        painter.circle_filled(center, r, with_alpha(p.control, hov));
        paint::icon(
            painter,
            icon_,
            Rect::from_center_size(center, Vec2::splat(r * 1.15)),
            with_alpha(p.control_ink, hov),
            1.5,
        );
        let btn = btn.on_hover_cursor(CursorIcon::PointingHand);
        if btn.clicked() {
            action_clicked = true;
            match d.status {
                Status::Downloading | Status::Paused => app.backend.toggle_pause(d.id),
                Status::Queued | Status::Error => app.backend.start(d.id),
                Status::Done => {}
            }
        }
        btn.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, label));
    }

    if row_resp.clicked() && !action_clicked {
        app.selected = Some(d.id);
    }
    row_resp.widget_info(|| {
        egui::WidgetInfo::selected(
            Role::Button,
            true,
            selected,
            format!("{} {}", d.name, model::fmt_percent(d.fraction())),
        )
    });
}
