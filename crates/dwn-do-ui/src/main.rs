//! DWNDO v2 shell prototype: a throwaway egui app for visual and performance review.
//! Windows only, Direct3D 12 only.

mod app;
mod backend;
mod chrome;
mod downloads;
mod drawer;
mod fonts;
mod layout;
mod model;
mod paint;
mod theme;
mod win;

use std::time::Instant;

use app::App;
use theme::Mode;

struct StderrLogger;

impl log::Log for StderrLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!(
                "[{}] {}: {}",
                record.level(),
                record.target(),
                record.args()
            );
        }
    }

    fn flush(&self) {}
}

static LOGGER: StderrLogger = StderrLogger;

fn env_flag(name: &str) -> bool {
    match std::env::var(name) {
        Ok(v) => !v.is_empty() && v != "0",
        Err(_) => false,
    }
}

fn main() -> eframe::Result {
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Warn);
    let started = Instant::now();
    let size = std::env::var("DWNDO_SPIKE_SIZE")
        .ok()
        .and_then(|s| parse_size(&s))
        .unwrap_or([1100.0, 700.0]);

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_title("DWNDO Shell Prototype")
            .with_inner_size(size)
            .with_min_inner_size([900.0, 600.0])
            .with_decorations(false)
            .with_transparent(cfg!(windows)),
        wgpu_options: wgpu_options(),
        persist_window: false,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "DWNDO Shell Prototype",
        options,
        Box::new(move |cc| {
            fonts::install(&cc.egui_ctx);
            let hwnd = win::hwnd(cc);
            let mode = initial_mode(&cc.egui_ctx);
            let dark = mode == Mode::Dark;
            let attributed = win::apply_backdrop(hwnd, dark);
            win::set_dark(hwnd, dark);
            // An opaque wgpu HWND swapchain cannot show DWM's backdrop through its pixels, so
            // translucent glass fills darken the bar instead of revealing Mica. Solid surfaces
            // are the default; glass stays available to test a transparent backbuffer.
            let glass = attributed && env_flag("DWNDO_SPIKE_GLASS");
            eprintln!(
                "dwndo-spike: backdrop_attribute={attributed} glass={glass} solid={}",
                win::solid_requested()
            );
            let reduced_motion =
                !win::animations_enabled() || env_flag("DWNDO_SPIKE_REDUCED_MOTION");
            Ok(Box::new(App::new(
                &cc.egui_ctx,
                started,
                mode,
                glass,
                hwnd,
                reduced_motion,
            )))
        }),
    )
}

fn initial_mode(ctx: &egui::Context) -> Mode {
    match std::env::var("DWNDO_SPIKE_MODE").ok().as_deref() {
        Some("light") => Mode::Light,
        Some("dark") => Mode::Dark,
        _ => {
            let dark = ctx
                .system_theme()
                .map(|theme| theme == egui::Theme::Dark)
                .unwrap_or_else(win::system_dark);
            if dark { Mode::Dark } else { Mode::Light }
        }
    }
}

fn parse_size(text: &str) -> Option<[f32; 2]> {
    let (w, h) = text.split_once('x')?;
    let w: f32 = w.trim().parse().ok()?;
    let h: f32 = h.trim().parse().ok()?;
    if !(900.0..=10000.0).contains(&w) || !(600.0..=10000.0).contains(&h) {
        return None;
    }
    Some([w, h])
}

/// The same Direct3D 12 stack as the app: the system's D3D compiler, the low-power adapter,
/// and small memory blocks.
fn wgpu_options() -> eframe::egui_wgpu::WgpuConfiguration {
    use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
    use eframe::wgpu;
    use std::sync::Arc;

    let mut setup = WgpuSetupCreateNew::without_display_handle();
    let desc = &mut setup.instance_descriptor;
    desc.flags = wgpu::InstanceFlags::from_build_config();
    desc.backends = wgpu::Backends::DX12;
    desc.backend_options = wgpu::BackendOptions {
        dx12: wgpu::Dx12BackendOptions {
            // Windows' own compiler (d3dcompiler_47.dll): no dxcompiler.dll from the PATH.
            shader_compiler: wgpu::Dx12Compiler::Fxc,
            ..Default::default()
        },
        ..Default::default()
    };
    setup.power_preference = wgpu::PowerPreference::LowPower;
    setup.device_descriptor = Arc::new(|_adapter| wgpu::DeviceDescriptor {
        label: Some("DWNDO spike"),
        required_limits: wgpu::Limits {
            max_texture_dimension_2d: 8192,
            max_non_sampler_bindings: 65_536,
            ..wgpu::Limits::default()
        },
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        ..Default::default()
    });

    WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}
