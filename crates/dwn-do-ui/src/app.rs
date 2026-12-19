//! Application state, layout regions, keyboard handling, repaint policy and stats hooks.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{
    CursorIcon, Id, Key, Modifiers, Rect, ResizeDirection, Sense, ThemePreference, Ui,
    ViewportCommand, pos2, vec2,
};

use crate::backend::ShellBackend;
use crate::chrome;
use crate::downloads;
use crate::drawer;
use crate::fonts::{self, Weight};
use crate::model::{Model, Status};
use crate::paint;
use crate::theme::{self, Mode, Palette};
use crate::win;

pub const TITLE_H: f32 = 32.0;
pub const SIDEBAR_W: f32 = 178.0;
pub const STATUSBAR_H: f32 = 22.0;
pub const DRAWER_H: f32 = 132.0;
const NOTICE_TTL: Duration = Duration::from_secs(4);
const STATS_EVERY: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Downloads,
    Queues,
    Scheduled,
    History,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Queued,
    Done,
}

impl Filter {
    fn matches(self, status: Status) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => matches!(status, Status::Downloading | Status::Paused),
            Filter::Queued => status == Status::Queued,
            Filter::Done => status == Status::Done,
        }
    }
}

struct Stats {
    path: PathBuf,
}

/// The Add URL dialog: the typed address and why the last one failed.
pub struct AddUrl {
    pub text: String,
    pub error: Option<String>,
    pub focus: bool,
}

/// The remove question: which row, and whether its file goes too.
pub struct RemoveAsk {
    pub id: u32,
    pub delete_file: bool,
}

pub struct App {
    pub backend: Box<dyn ShellBackend>,
    pub mode: Mode,
    pub palette: Palette,
    pub glass: bool,
    pub reduced_motion: bool,
    pub hwnd: Option<isize>,
    pub nav: Nav,
    pub filter: Filter,
    pub search: String,
    pub search_open: bool,
    pub search_focus_pending: bool,
    pub selected: Option<u32>,
    pub drawer_last: Option<u32>,
    pub notice: Option<(String, Instant)>,
    /// The Add URL dialog, when open.
    pub add_url: Option<AddUrl>,
    /// The remove question, when open.
    pub remove_ask: Option<RemoveAsk>,
    started: Instant,
    last_tick: Instant,
    frames: u64,
    stats: Option<Stats>,
    stats_first: bool,
    stats_last: Instant,
    stats_last_frames: u64,
    region: Option<(i32, i32, bool)>,
}

fn env_flag(name: &str) -> bool {
    match std::env::var(name) {
        Ok(v) => !v.is_empty() && v != "0",
        Err(_) => false,
    }
}

impl App {
    /// The shell over the demo's simulated backend.
    pub fn new(
        ctx: &egui::Context,
        started: Instant,
        mode: Mode,
        glass: bool,
        hwnd: Option<isize>,
        reduced_motion: bool,
    ) -> Self {
        let mut model = if env_flag("DWNDO_SPIKE_IDLE") {
            Model::new_idle()
        } else {
            Model::new()
        };
        if env_flag("DWNDO_SPIKE_LONG")
            && let Some(first) = model.downloads.first_mut()
        {
            first.name =
                "ubuntu-24.04.3-desktop-amd64-live-server-arm64-very-long-archive-name-2026.iso"
                    .into();
        }
        Self::with_backend(
            ctx,
            started,
            mode,
            glass,
            hwnd,
            reduced_motion,
            Box::new(model),
        )
    }

    /// The shell over any backend: the demo's simulation, or the real engine.
    pub fn with_backend(
        ctx: &egui::Context,
        started: Instant,
        mode: Mode,
        glass: bool,
        hwnd: Option<isize>,
        reduced_motion: bool,
        backend: Box<dyn ShellBackend>,
    ) -> Self {
        let palette = Palette::of(mode);
        ctx.set_theme(match mode {
            Mode::Dark => ThemePreference::Dark,
            Mode::Light => ThemePreference::Light,
        });
        theme::apply_visuals(ctx, &palette);

        let selected = if env_flag("DWNDO_SPIKE_NO_SELECT") {
            None
        } else {
            Some(1)
        };
        let stats = std::env::var_os("DWNDO_SPIKE_STATS")
            .filter(|v| !v.is_empty())
            .map(|v| {
                let path = PathBuf::from(v);
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                Stats { path }
            });

        Self {
            backend,
            mode,
            palette,
            glass,
            reduced_motion,
            hwnd,
            nav: Nav::Downloads,
            filter: Filter::All,
            search: String::new(),
            search_open: false,
            search_focus_pending: false,
            selected,
            drawer_last: selected,
            notice: None,
            add_url: None,
            remove_ask: None,
            started,
            last_tick: Instant::now(),
            frames: 0,
            stats,
            stats_first: false,
            stats_last: Instant::now(),
            stats_last_frames: 0,
            region: None,
        }
    }

    pub fn search_id() -> Id {
        Id::unique("search-field")
    }

    pub fn notify(&mut self, message: impl Into<String>) {
        self.notice = Some((message.into(), Instant::now()));
    }

    /// Open the Add URL dialog (the header button, the empty state, Ctrl+N).
    pub fn open_add_url(&mut self) {
        if self.add_url.is_none() {
            self.add_url = Some(AddUrl {
                text: String::new(),
                error: None,
                focus: true,
            });
        }
    }

    /// Add the typed address: on success the dialog closes and this is true; on failure it
    /// stays open with the reason.
    pub fn submit_add_url(&mut self) -> bool {
        let Some(text) = self.add_url.as_ref().map(|s| s.text.trim().to_owned()) else {
            return false;
        };
        match self.backend.add(&text) {
            Ok(()) => {
                self.add_url = None;
                true
            }
            Err(why) => {
                if let Some(state) = &mut self.add_url {
                    state.error = Some(why);
                    state.focus = true;
                }
                false
            }
        }
    }

    pub fn toggle_mode(&mut self, ctx: &egui::Context) {
        self.mode = match self.mode {
            Mode::Dark => Mode::Light,
            Mode::Light => Mode::Dark,
        };
        self.palette = Palette::of(self.mode);
        ctx.set_theme(match self.mode {
            Mode::Dark => ThemePreference::Dark,
            Mode::Light => ThemePreference::Light,
        });
        theme::apply_visuals(ctx, &self.palette);
        win::set_dark(self.hwnd, self.palette.is_dark());
        ctx.request_repaint();
        self.notify(format!(
            "{} theme",
            match self.mode {
                Mode::Dark => "Dark",
                Mode::Light => "Light",
            }
        ));
    }

    pub fn close_search(&mut self, ctx: &egui::Context) {
        self.search_open = false;
        self.search_focus_pending = false;
        self.search.clear();
        let id = Self::search_id();
        if ctx.memory(|m| m.has_focus(id)) {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        ctx.memory_mut(|m| m.stop_text_input());
    }

    pub fn visible_ids(&self) -> Vec<u32> {
        let query = self.search.trim().to_lowercase();
        self.backend
            .rows()
            .iter()
            .filter(|d| self.filter.matches(d.status))
            .filter(|d| {
                query.is_empty()
                    || d.name.to_lowercase().contains(&query)
                    || d.host.to_lowercase().contains(&query)
                    || d.url.to_lowercase().contains(&query)
            })
            .map(|d| d.id)
            .collect()
    }

    pub fn select_next(&mut self, dir: i32) {
        let ids = self.visible_ids();
        if ids.is_empty() {
            self.selected = None;
            return;
        }
        let current = self
            .selected
            .and_then(|id| ids.iter().position(|&x| x == id));
        let index = match current {
            Some(i) => (i as i32 + dir).clamp(0, ids.len() as i32 - 1) as usize,
            None if dir >= 0 => 0,
            None => ids.len() - 1,
        };
        self.selected = Some(ids[index]);
    }

    pub fn drawer_reserved(&self) -> bool {
        self.selected.is_some() || self.drawer_last.is_some()
    }

    fn toggle_selected(&mut self) {
        if let Some(id) = self.selected {
            match self.backend.get(id).map(|d| d.status) {
                Some(Status::Downloading | Status::Paused) => self.backend.toggle_pause(id),
                Some(Status::Queued) => self.backend.start(id),
                _ => {}
            }
        }
    }

    fn reset(&mut self) {
        self.backend.reset();
        self.nav = Nav::Downloads;
        self.filter = Filter::All;
        self.search_open = false;
        self.search_focus_pending = false;
        self.search.clear();
        self.notice = None;
        let selected = if env_flag("DWNDO_SPIKE_NO_SELECT") {
            None
        } else {
            Some(1)
        };
        self.selected = selected;
        self.drawer_last = selected;
        self.region = None;
    }

    /// The Add URL dialog over everything: a dimmed window, the address field, Add and Cancel.
    fn add_url_dialog(&mut self, ctx: &egui::Context) {
        if self.add_url.is_none() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.add_url = None;
            return;
        }
        let p = self.palette;
        let reduced = self.reduced_motion;
        let screen = ctx.content_rect();
        let panel = Rect::from_center_size(screen.center(), vec2(440.0, 148.0));
        let mut submit = false;
        let mut cancel = false;
        egui::Area::new(Id::unique("add-url-dialog"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                ui.set_min_size(screen.size());
                // Nothing under the dialog takes a click.
                ui.interact(screen, Id::unique("add-url-block"), Sense::click());
                let painter = ui.painter().clone();
                painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(90));
                painter.rect_filled(panel, egui::CornerRadius::same(12), p.surface);
                painter.rect_stroke(
                    panel,
                    egui::CornerRadius::same(12),
                    egui::Stroke::new(1.0, p.border),
                    egui::StrokeKind::Inside,
                );
                paint::text(
                    &painter,
                    pos2(panel.left() + 18.0, panel.top() + 24.0),
                    egui::Align2::LEFT_CENTER,
                    "Add URL",
                    fonts::font(14.0, Weight::SemiBold),
                    p.text,
                );
                let field = Rect::from_min_size(
                    pos2(panel.left() + 18.0, panel.top() + 42.0),
                    vec2(panel.width() - 36.0, 30.0),
                );
                painter.rect_filled(field, egui::CornerRadius::same(8), p.content);
                painter.rect_stroke(
                    field,
                    egui::CornerRadius::same(8),
                    egui::Stroke::new(1.0, p.border),
                    egui::StrokeKind::Inside,
                );
                let state = self.add_url.as_mut().expect("the dialog is open");
                let edit = ui.put(
                    field.shrink2(vec2(8.0, 5.0)),
                    egui::TextEdit::singleline(&mut state.text)
                        .frame(egui::Frame::NONE)
                        .hint_text("https://example.com/file.zip"),
                );
                if state.focus {
                    edit.request_focus();
                    state.focus = false;
                }
                if let Some(why) = &state.error {
                    paint::text(
                        &painter,
                        pos2(panel.left() + 18.0, panel.top() + 86.0),
                        egui::Align2::LEFT_CENTER,
                        why,
                        fonts::font(10.5, Weight::Regular),
                        p.danger,
                    );
                }
                submit = ui.input(|i| i.key_pressed(Key::Enter));
                let ok = Rect::from_min_size(
                    pos2(panel.right() - 94.0, panel.bottom() - 46.0),
                    vec2(76.0, 28.0),
                );
                let no = Rect::from_min_size(pos2(ok.left() - 78.0, ok.top()), vec2(70.0, 28.0));
                if paint::pill(
                    ui,
                    Id::unique("add-url-ok"),
                    ok,
                    "Add",
                    paint::PillKind::Primary,
                    &p,
                    reduced,
                )
                .clicked()
                {
                    submit = true;
                }
                if paint::pill(
                    ui,
                    Id::unique("add-url-cancel"),
                    no,
                    "Cancel",
                    paint::PillKind::Secondary,
                    &p,
                    reduced,
                )
                .clicked()
                {
                    cancel = true;
                }
            });
        if submit {
            self.submit_add_url();
        } else if cancel {
            self.add_url = None;
        }
    }

    /// Remove a download, asking first when the settings say so.
    pub fn ask_remove(&mut self, id: u32) {
        let prefs = self.backend.preferences();
        if prefs.confirm_remove {
            self.remove_ask = Some(RemoveAsk {
                id,
                delete_file: prefs.remove_files,
            });
            return;
        }
        self.do_remove(id, prefs.remove_files);
    }

    /// Remove now (with its file, if asked), and say so.
    pub fn do_remove(&mut self, id: u32, delete_file: bool) {
        let removed = if delete_file {
            self.backend.remove_files(id)
        } else {
            self.backend.remove(id)
        };
        if removed {
            if self.selected == Some(id) {
                self.selected = None;
            }
            if self.drawer_last == Some(id) {
                self.drawer_last = None;
            }
            self.notify("Download removed");
        }
    }

    /// The remove question over everything: which download, and whether its file goes too.
    fn remove_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut ask) = self.remove_ask.take() else {
            return;
        };
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            return;
        }
        let p = self.palette;
        let reduced = self.reduced_motion;
        let screen = ctx.content_rect();
        let panel = Rect::from_center_size(screen.center(), vec2(420.0, 150.0));
        let name = self.backend.get(ask.id).map(|d| d.name).unwrap_or_default();
        let mut remove = false;
        let mut cancel = false;
        egui::Area::new(Id::unique("remove-dialog"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                ui.set_min_size(screen.size());
                ui.interact(screen, Id::unique("remove-block"), Sense::click());
                let painter = ui.painter().clone();
                painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(90));
                painter.rect_filled(panel, egui::CornerRadius::same(12), p.surface);
                painter.rect_stroke(
                    panel,
                    egui::CornerRadius::same(12),
                    egui::Stroke::new(1.0, p.border),
                    egui::StrokeKind::Inside,
                );
                paint::text(
                    &painter,
                    pos2(panel.left() + 18.0, panel.top() + 24.0),
                    egui::Align2::LEFT_CENTER,
                    "Remove download",
                    fonts::font(14.0, Weight::SemiBold),
                    p.text,
                );
                paint::text(
                    &painter,
                    pos2(panel.left() + 18.0, panel.top() + 46.0),
                    egui::Align2::LEFT_CENTER,
                    &name,
                    fonts::font(11.0, Weight::Regular),
                    p.text_muted,
                );
                if chrome::toggle(
                    ui,
                    &painter,
                    pos2(panel.left() + 18.0, panel.top() + 78.0),
                    "remove-dialog",
                    "Also delete the file from disk",
                    ask.delete_file,
                    &p,
                ) {
                    ask.delete_file = !ask.delete_file;
                }
                let ok = Rect::from_min_size(
                    pos2(panel.right() - 108.0, panel.bottom() - 46.0),
                    vec2(90.0, 28.0),
                );
                let no = Rect::from_min_size(pos2(ok.left() - 78.0, ok.top()), vec2(70.0, 28.0));
                if paint::pill(
                    ui,
                    Id::unique("remove-ok"),
                    ok,
                    "Remove",
                    paint::PillKind::Danger,
                    &p,
                    reduced,
                )
                .clicked()
                {
                    remove = true;
                }
                if paint::pill(
                    ui,
                    Id::unique("remove-cancel"),
                    no,
                    "Cancel",
                    paint::PillKind::Secondary,
                    &p,
                    reduced,
                )
                .clicked()
                {
                    cancel = true;
                }
            });
        if remove {
            let mut prefs = self.backend.preferences();
            prefs.remove_files = ask.delete_file;
            self.backend.set_preferences(prefs);
            self.do_remove(ask.id, ask.delete_file);
        } else if !cancel {
            self.remove_ask = Some(ask);
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        // The dialogs take the keys while they are open (their own methods read them).
        if self.add_url.is_some() || self.remove_ask.is_some() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::N)) {
            self.open_add_url();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F)) {
            if !self.search_open {
                self.search.clear();
            }
            self.search_open = true;
            self.search_focus_pending = true;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.search_open {
                self.close_search(ctx);
            } else {
                self.selected = None;
            }
        }

        let typing = ctx.memory(|m| m.has_focus(Self::search_id()));
        if typing {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::T)) {
            self.toggle_mode(ctx);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space)) {
            self.toggle_selected();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
            self.select_next(1);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
            self.select_next(-1);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::R)) {
            self.reset();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete))
            && let Some(id) = self.selected
        {
            self.ask_remove(id);
        }
    }

    fn stats_tick(&mut self, active: bool) {
        self.frames += 1;
        if self.stats.is_none() {
            return;
        }
        let mut line = None;
        if !self.stats_first {
            self.stats_first = true;
            self.stats_last = Instant::now();
            self.stats_last_frames = self.frames;
            line = Some(format!(
                "first_frame_ms={:.1} glass={} mode={}\n",
                self.started.elapsed().as_secs_f64() * 1000.0,
                u8::from(self.glass),
                if self.palette.is_dark() {
                    "dark"
                } else {
                    "light"
                },
            ));
        } else if self.stats_last.elapsed() >= STATS_EVERY && self.frames != self.stats_last_frames
        {
            self.stats_last = Instant::now();
            self.stats_last_frames = self.frames;
            line = Some(format!(
                "t_ms={} frames={} active={}\n",
                self.started.elapsed().as_millis(),
                self.frames,
                u8::from(active)
            ));
        }
        if let Some(line) = line
            && let Some(stats) = &self.stats
            && let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&stats.path)
        {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Everything is painted over this; with Mica the glass leaves show the backdrop.
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.shell(ui);
    }
}

impl App {
    /// One frame of the shell, without eframe: the app's whole window.
    pub fn shell(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;
        // A drag or a long stall must not teleport the simulation forward by seconds.
        self.backend.advance(dt.min(0.5));

        if let Some((_, at)) = &self.notice
            && at.elapsed() >= NOTICE_TTL
        {
            self.notice = None;
        }
        self.add_url_dialog(&ctx);
        self.remove_dialog(&ctx);
        self.shortcuts(&ctx);

        let screen = ui.max_rect();
        let width = screen.width();
        let body_bottom = screen.bottom() - STATUSBAR_H;
        let title_rect = Rect::from_min_size(screen.min, vec2(width, TITLE_H));
        let sidebar_rect = Rect::from_min_max(
            pos2(screen.left(), title_rect.bottom()),
            pos2(screen.left() + SIDEBAR_W, body_bottom),
        );
        let content_rect = Rect::from_min_max(
            pos2(screen.left() + SIDEBAR_W, title_rect.bottom()),
            pos2(screen.right(), body_bottom),
        );
        let status_rect = Rect::from_min_max(pos2(screen.left(), body_bottom), screen.max);
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

        // Frameless + opaque swapchain means DWM will not round the client area, so cut the
        // corners ourselves. Re-apply only when the physical size or maximized state changes.
        let scale = ctx.pixels_per_point();
        let w_px = (screen.width() * scale).round() as i32;
        let h_px = (screen.height() * scale).round() as i32;
        let region = (w_px, h_px, maximized);
        if self.region != Some(region) {
            self.region = Some(region);
            win::set_round_region(self.hwnd, w_px, h_px, scale, maximized);
        }

        let p = self.palette;
        let painter = ui.painter().clone();
        if !self.glass {
            painter.rect_filled(screen, 0.0, p.window);
        }
        let glass = p.glass_fill(self.glass);
        painter.rect_filled(title_rect, 0.0, glass);
        painter.rect_filled(sidebar_rect, 0.0, glass);
        painter.rect_filled(status_rect, 0.0, glass);
        painter.rect_filled(content_rect, 0.0, p.content);

        let sep = if self.glass {
            theme::with_alpha(p.border, 0.7)
        } else {
            p.border
        };
        painter.line_segment(
            [
                pos2(screen.left(), title_rect.bottom() - 0.5),
                pos2(screen.right(), title_rect.bottom() - 0.5),
            ],
            egui::Stroke::new(1.0, sep),
        );
        painter.line_segment(
            [
                pos2(sidebar_rect.right() - 0.5, title_rect.bottom()),
                pos2(sidebar_rect.right() - 0.5, body_bottom),
            ],
            egui::Stroke::new(1.0, sep),
        );
        painter.line_segment(
            [
                pos2(screen.left(), status_rect.top() + 0.5),
                pos2(screen.right(), status_rect.top() + 0.5),
            ],
            egui::Stroke::new(1.0, sep),
        );

        chrome::title_bar(self, ui, title_rect);
        chrome::sidebar(self, ui, sidebar_rect);
        match self.nav {
            Nav::Downloads => {
                downloads::show(self, ui, content_rect);
                drawer::show(self, ui, content_rect);
            }
            Nav::Queues => chrome::queues_view(self, ui, content_rect),
            Nav::History => chrome::history_view(self, ui, content_rect),
            Nav::Settings => chrome::settings_view(self, ui, content_rect),
            _ => chrome::placeholder_view(self, ui, content_rect),
        }
        chrome::status_bar(self, ui, status_rect);
        resize_handles(ui, screen, maximized);

        let active = self.backend.any_active();
        if active {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if let Some((_, at)) = &self.notice {
            let elapsed = at.elapsed();
            if elapsed < NOTICE_TTL {
                ctx.request_repaint_after(NOTICE_TTL - elapsed);
            }
        }
        self.stats_tick(active);
    }
}

fn resize_handles(ui: &mut Ui, screen: Rect, maximized: bool) {
    if maximized {
        return;
    }
    let ctx = ui.ctx().clone();
    let b = 5.0;
    let c = 10.0;
    let top_end = screen.right() - 132.0;
    let edges = [
        (
            "resize-n",
            Rect::from_min_max(
                pos2(screen.left() + c, screen.top()),
                pos2(top_end, screen.top() + b),
            ),
            CursorIcon::ResizeNorth,
            ResizeDirection::North,
        ),
        (
            "resize-s",
            Rect::from_min_max(
                pos2(screen.left() + c, screen.bottom() - b),
                pos2(screen.right() - c, screen.bottom()),
            ),
            CursorIcon::ResizeSouth,
            ResizeDirection::South,
        ),
        (
            "resize-w",
            Rect::from_min_max(
                pos2(screen.left(), screen.top() + c),
                pos2(screen.left() + b, screen.bottom() - c),
            ),
            CursorIcon::ResizeWest,
            ResizeDirection::West,
        ),
        (
            "resize-e",
            Rect::from_min_max(
                pos2(screen.right() - b, screen.top() + TITLE_H),
                pos2(screen.right(), screen.bottom() - c),
            ),
            CursorIcon::ResizeEast,
            ResizeDirection::East,
        ),
    ];
    let mut hits = Vec::with_capacity(7);
    hits.extend(edges);
    hits.push((
        "resize-nw",
        Rect::from_min_size(screen.min, vec2(c, c)),
        CursorIcon::ResizeNorthWest,
        ResizeDirection::NorthWest,
    ));
    hits.push((
        "resize-sw",
        Rect::from_min_max(
            pos2(screen.left(), screen.bottom() - c),
            pos2(screen.left() + c, screen.bottom()),
        ),
        CursorIcon::ResizeSouthWest,
        ResizeDirection::SouthWest,
    ));
    hits.push((
        "resize-se",
        Rect::from_min_max(pos2(screen.right() - c, screen.bottom() - c), screen.max),
        CursorIcon::ResizeSouthEast,
        ResizeDirection::SouthEast,
    ));
    for (name, rect, cursor, direction) in hits {
        let resp = ui.interact(rect, Id::unique(name), Sense::click_and_drag());
        if resp.hovered() {
            ctx.set_cursor_icon(cursor);
        }
        if resp.is_pointer_button_down_on() && ctx.input(|i| i.pointer.any_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One frame of the whole shell as the window draws it, over the demo backend: egui's id
    /// and layer asserts run here (a dialog over the list, for instance).
    fn frame(app: &mut App) {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1100.0, 700.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| app.shell(ui));
        // Nothing draws the frame here: the texture deltas are dropped on purpose.
        out.textures_delta.clear();
    }

    #[test]
    fn the_add_url_dialog_draws_over_the_list() {
        let ctx = egui::Context::default();
        let mut app = App::with_backend(
            &ctx,
            Instant::now(),
            Mode::Dark,
            false,
            None,
            true,
            Box::new(Model::new()),
        );
        app.open_add_url();
        frame(&mut app);
        assert!(app.add_url.is_some(), "still open after a frame");
        app.add_url.as_mut().unwrap().text = "https://example.com/a.zip".into();
        assert!(
            app.submit_add_url(),
            "a valid address is added and closes it"
        );
        frame(&mut app);
    }

    #[test]
    fn a_bad_address_keeps_the_dialog_open_with_the_reason() {
        let ctx = egui::Context::default();
        let mut app = App::with_backend(
            &ctx,
            Instant::now(),
            Mode::Dark,
            false,
            None,
            true,
            Box::new(Model::new()),
        );
        app.open_add_url();
        app.add_url.as_mut().unwrap().text = "stray".into();
        assert!(!app.submit_add_url());
        let state = app.add_url.as_ref().unwrap();
        assert!(state.error.is_some());
        assert!(state.focus, "the field is focused to try again");
    }

    #[test]
    fn the_settings_view_and_the_remove_dialog_draw() {
        let ctx = egui::Context::default();
        let mut app = App::with_backend(
            &ctx,
            Instant::now(),
            Mode::Dark,
            false,
            None,
            true,
            Box::new(Model::new()),
        );
        app.nav = Nav::Settings;
        frame(&mut app);
        let id = app.backend.rows()[0].id;
        app.ask_remove(id);
        assert!(app.remove_ask.is_some());
        frame(&mut app);
    }

    #[test]
    fn removing_asks_when_the_settings_say_so() {
        let ctx = egui::Context::default();
        let mut app = App::with_backend(
            &ctx,
            Instant::now(),
            Mode::Dark,
            false,
            None,
            true,
            Box::new(Model::new()),
        );
        let id = app.backend.rows()[0].id;
        // Default: it asks first and nothing goes yet.
        app.ask_remove(id);
        assert!(app.remove_ask.is_some());
        assert!(app.backend.get(id).is_some());
        // Told not to ask: it removes at once.
        let mut prefs = app.backend.preferences();
        prefs.confirm_remove = false;
        app.backend.set_preferences(prefs);
        app.remove_ask = None;
        app.ask_remove(id);
        assert!(app.backend.get(id).is_none());
        assert_ne!(app.selected, Some(id));
    }
}
