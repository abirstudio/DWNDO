//! DWNDO: the desktop app. The shell (`dwn-do-ui`) over the real engine and storage
//! (`backend.rs`). Windows only, Direct3D 12 only.

// A window, not a console: no black panel opens beside the app.
#![windows_subsystem = "windows"]

mod backend;

use std::path::PathBuf;
use std::time::Instant;

use dwn_do_ui::app::App;
use dwn_do_ui::theme::Mode;
use dwn_do_ui::{fonts, win};

use backend::RealBackend;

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

/// Where DWNDO keeps its list and settings: `DWNDO_DATA_DIR`; else a `data` folder beside the
/// program (a portable copy); else `%APPDATA%\dwndo`.
fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("DWNDO_DATA_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(folder) = exe.parent()
        && folder.join("data").is_dir()
    {
        return folder.join("data");
    }
    std::env::var_os("APPDATA")
        .map(|a| PathBuf::from(a).join("dwndo"))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Where new downloads go: `DWNDO_DOWNLOAD_DIR`; else the user's Downloads folder; else the
/// data folder.
fn downloads_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("DWNDO_DOWNLOAD_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    std::env::var_os("USERPROFILE")
        .map(|home| PathBuf::from(home).join("Downloads"))
        .unwrap_or_else(data_dir)
}

/// One app per user: a second start would run the same list twice (two engines writing one
/// file, ids repeating).
struct InstanceLock(#[allow(dead_code)] std::fs::File);

/// Take the app's lock, or none when another copy has it.
fn take_instance_lock(dir: &std::path::Path) -> Option<InstanceLock> {
    std::fs::create_dir_all(dir).ok()?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("dwndo.lock"))
        .ok()?;
    file.try_lock().ok()?;
    Some(InstanceLock(file))
}

fn main() -> eframe::Result {
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Warn);
    let started = Instant::now();
    // The engine's downloads run on this runtime for the app's whole life.
    let runtime = tokio::runtime::Runtime::new().expect("the async runtime starts");
    let _entered = runtime.enter();
    let dir = data_dir();
    let Some(_lock) = take_instance_lock(&dir) else {
        eprintln!("dwndo: already running");
        return Ok(());
    };
    let backend = RealBackend::open(dir.join("downloads.json"), downloads_dir());
    let size = std::env::var("DWNDO_SIZE")
        .ok()
        .and_then(|s| parse_size(&s))
        .unwrap_or([1100.0, 700.0]);

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_title("DWNDO")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!(
                    "../../app/assets/icons/app/dwndo-128.png"
                ))
                .expect("the DWNDO icon is a PNG"),
            )
            .with_inner_size(size)
            .with_min_inner_size([900.0, 600.0])
            .with_decorations(false)
            .with_transparent(cfg!(windows)),
        wgpu_options: wgpu_options(),
        persist_window: false,
        centered: true,
        ..Default::default()
    };

    let mut backend = Some(backend);
    eframe::run_native(
        "DWNDO",
        options,
        Box::new(move |cc| {
            fonts::install(&cc.egui_ctx);
            let hwnd = win::hwnd(cc);
            let mode = initial_mode(&cc.egui_ctx);
            let dark = mode == Mode::Dark;
            let attributed = win::apply_backdrop(hwnd, dark);
            win::set_dark(hwnd, dark);
            // An opaque wgpu HWND swapchain cannot show DWM's backdrop through its pixels, so
            // translucent glass fills darken the bar instead of revealing Mica.
            let glass = attributed && env_flag("DWNDO_GLASS");
            let reduced_motion = !win::animations_enabled() || env_flag("DWNDO_REDUCED_MOTION");
            let backend = backend.take().expect("the app is made once");
            Ok(Box::new(App::with_backend(
                &cc.egui_ctx,
                started,
                mode,
                glass,
                hwnd,
                reduced_motion,
                Box::new(backend),
            )))
        }),
    )
}

fn initial_mode(ctx: &egui::Context) -> Mode {
    match std::env::var("DWNDO_MODE").ok().as_deref() {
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

/// The same Direct3D 12 stack as the shell demo: the system's D3D compiler, the low-power
/// adapter, and small memory blocks.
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
        label: Some("DWNDO"),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_instance_holds_the_lock() {
        let dir = tempfile::tempdir().unwrap();
        let first = take_instance_lock(dir.path()).expect("the first takes it");
        assert!(
            take_instance_lock(dir.path()).is_none(),
            "the second is refused"
        );
        drop(first);
        assert!(take_instance_lock(dir.path()).is_some(), "free again");
    }
}
