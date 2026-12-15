# DWNDO Shell Prototype (`dwndo-spike`)

Throwaway, interactive egui prototype of the approved DWNDO v2 "Graphite Drawer" shell.
It exists to review the real visuals, motion, adaptive layout and memory use before the
full UI rebuild. It shares no engine or store code with the app and is deleted (or
excluded) before release.

## Build and run

Windows, Direct3D 12, Visual Studio Build Tools:

```powershell
cmd /c '"C:\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1 && cargo run -p dwndo-spike'
```

Tests (model, formatting, breakpoints, easing) run without a window:

```powershell
cmd /c '"C:\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1 && cargo test -p dwndo-spike'
```

## Controls

| Input | Action |
|---|---|
| Click a row | Select it and open the details drawer |
| Space | Pause / resume (or start, for a queued row) |
| Up / Down | Select the previous / next visible row |
| Ctrl+F | Search; Esc closes it |
| Ctrl+T | Toggle dark / light |
| R | Reset the demo data |
| Delete | Remove the selected download |
| Title bar drag / double click | Move / maximize |
| Window edges | Resize |

## Start modes (measurement)

| Variable | Effect |
|---|---|
| `DWNDO_SPIKE_SOLID=1` | Skip the DWM backdrop attribute; opaque title bar and sidebar |
| `DWNDO_SPIKE_GLASS=1` | Use translucent title/sidebar fills over the backdrop (experiment) |
| `DWNDO_SPIKE_IDLE=1` | Start with every download paused (idle measurement) |
| `DWNDO_SPIKE_MODE=light` / `dark` | Override the system theme for the start |
| `DWNDO_SPIKE_SIZE=1440x900` | Override the start size (min 900x600) |
| `DWNDO_SPIKE_NO_SELECT=1` | Start with no row selected (drawer closed) |
| `DWNDO_SPIKE_LONG=1` | Give the first download a very long name (ellipsis check) |
| `DWNDO_SPIKE_REDUCED_MOTION=1` | Force reduced motion without changing the Windows setting |
| `DWNDO_SPIKE_STATS=<path>` | Append `first_frame_ms=... glass=0\|1 mode=...` and `t_ms=... frames=N active=0\|1` lines |

`DWNDO_SPIKE_STATS` writes at most one line every 2 s, only on a frame where the count
changed. With everything paused or queued no frames are requested, so the frame count
stops: that is the idle check. The first line is the time from process start to the first
UI pass (not the GPU presenting it).

The window is always painted with solid fills. A wgpu HWND swapchain is opaque, so DWM's
Mica backdrop cannot show through it; `DWNDO_SPIKE_GLASS=1` only demonstrates the darkened
result of translucent fills over the opaque surface. Rounded corners are cut with a window
region because DWM corner preference does not round an opaque borderless client area.

## Out of scope

Real downloads, engine, Add URL modal, other views, Settings pages, extension overlay,
installer, translations. Sidebar entries other than Downloads show a placeholder.

## Fonts

Geist Mono static faces under the SIL Open Font License 1.1; see `assets/fonts/OFL.txt`.
