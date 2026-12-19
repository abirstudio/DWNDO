//! Windows-only window materials and system settings: the only FFI in the spike.
#![allow(unsafe_code)]

/// The HWND behind an eframe creation context.
pub fn hwnd(cc: &eframe::CreationContext<'_>) -> Option<isize> {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(RawWindowHandle::Win32(h)) = cc.window_handle().map(|h| h.as_raw()) {
            return Some(h.hwnd.get());
        }
    }
    let _ = cc;
    None
}

/// Opaque surfaces were asked for with `DWNDO_SPIKE_SOLID=1` (the fallback path).
pub fn solid_requested() -> bool {
    std::env::var_os("DWNDO_SPIKE_SOLID").is_some_and(|v| v != "0")
}

/// Whether the Windows "Show animations" setting is on.
pub fn animations_enabled() -> bool {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
        };
        let mut enabled: i32 = 1;
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                &mut enabled as *mut i32 as *mut c_void,
                0,
            )
        };
        if ok != 0 {
            return enabled != 0;
        }
    }
    true
}

/// Sets the window's DWM attributes: dark mode, rounded-corner preference, and (unless
/// `DWNDO_SPIKE_SOLID=1` or before Windows 11 22H2) the Mica system backdrop with the frame
/// extended over the client area. Returns whether DWM accepted the backdrop attribute.
///
/// The attribute is only half the story: a wgpu HWND swapchain is opaque, so the backdrop
/// cannot show through its pixels (Windows' DXGI alpha modes for HWND swapchains are all
/// opaque). Glass fills are therefore opt-in (`DWNDO_SPIKE_GLASS=1`) and the solid path is
/// the one the prototype ships with; rounded corners come from `set_round_region`.
pub fn apply_backdrop(hwnd: Option<isize>, dark: bool) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::mem::size_of;
        use windows_sys::Win32::Graphics::Dwm::{
            DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_WINDOW_CORNER_PREFERENCE,
            DWMWCP_ROUND, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
        };
        use windows_sys::Win32::UI::Controls::MARGINS;

        let Some(hwnd) = hwnd else { return false };
        let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
        set_dark(Some(hwnd as isize), dark);
        let corners: i32 = DWMWCP_ROUND;
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &corners as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
        }
        if solid_requested() || windows_build() < 22621 {
            return false;
        }

        let backdrop: i32 = DWMSBT_MAINWINDOW;
        let hr = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE as u32,
                &backdrop as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            )
        };
        if hr < 0 {
            return false;
        }
        // Let the system backdrop reach the whole client area, not just a native frame.
        let margins = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        unsafe {
            DwmExtendFrameIntoClientArea(hwnd, &margins);
        }
        true
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, dark);
        false
    }
}

/// Clips the window to a rounded rectangle (9 px radius at 100% scaling). A frameless window
/// with an opaque swapchain gets no DWM rounding of its client area, so the prototype cuts
/// the corners itself. Maximized windows and Windows 10 stay square.
pub fn set_round_region(
    hwnd: Option<isize>,
    width_px: i32,
    height_px: i32,
    scale: f32,
    maximized: bool,
) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, SetWindowRgn};
        let Some(hwnd) = hwnd else { return };
        let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
        if maximized || width_px <= 0 || height_px <= 0 || windows_build() < 22000 {
            unsafe {
                SetWindowRgn(hwnd, std::ptr::null_mut(), 1);
            }
            return;
        }
        let diameter = (18.0 * scale).round().clamp(8.0, 64.0) as i32;
        let region =
            unsafe { CreateRoundRectRgn(0, 0, width_px + 1, height_px + 1, diameter, diameter) };
        if region.is_null() {
            return;
        }
        let ok = unsafe { SetWindowRgn(hwnd, region, 1) };
        if ok == 0 {
            unsafe {
                DeleteObject(region);
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, width_px, height_px, scale, maximized);
    }
}

/// Keeps DWM's own dark/light mode (and the snap flyout colours) in step with the theme.
pub fn set_dark(hwnd: Option<isize>, dark: bool) {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::mem::size_of;
        use windows_sys::Win32::Graphics::Dwm::{
            DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
        };

        let Some(hwnd) = hwnd else { return };
        let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
        let value: i32 = i32::from(dark);
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                &value as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, dark);
    }
}

/// Windows' app theme: `AppsUseLightTheme == 0` means dark. Missing key counts as light.
pub fn system_dark() -> bool {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::mem::size_of;
        use windows_sys::Win32::System::Registry::{
            HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW,
        };

        let subkey: Vec<u16> =
            "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
                .encode_utf16()
                .collect();
        let value: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
        let mut light: u32 = 1;
        let mut size = size_of::<u32>() as u32;
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                &mut light as *mut u32 as *mut c_void,
                &mut size,
            )
        };
        if rc != 0 {
            return false;
        }
        light == 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(windows)]
fn windows_build() -> u32 {
    use std::ffi::c_void;
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};

    let subkey: Vec<u16> = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\0"
        .encode_utf16()
        .collect();
    let value: Vec<u16> = "CurrentBuildNumber\0".encode_utf16().collect();
    let mut buf = [0u16; 64];
    let mut size = (buf.len() * size_of::<u16>()) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut c_void,
            &mut size,
        )
    };
    if rc != 0 {
        return 0;
    }
    let len = (size as usize / 2).saturating_sub(1).min(buf.len());
    let text = String::from_utf16_lossy(&buf[..len]);
    text.trim().parse().unwrap_or(0)
}
