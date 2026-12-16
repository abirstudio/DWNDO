# DWNDO v0.1 baseline (Phase 1 reference)

Date: 2026-12-17
Commit: `8023c32` (v0.1 app, before any Phase 1 change)
Exe: `target/release/dwndo.exe` (release profile, built from that commit)
Machine: AMD Ryzen 5 3600 (6C/12T), 15.9 GB RAM, Windows 11 Pro build 26200 (25H2)

This is the "never worse than v0.1" reference for spec section 14. The shell rebuild and the
slim core are compared against these numbers.

## Method

```powershell
cargo build --release -p mdm-app
pwsh -NoProfile -File tools/lab/measure-app.ps1 -Exe target/release/dwndo.exe -Seconds 60 -Out .superpowers/phase1-baseline.json
```

`measure-app.ps1` starts the exe on a fresh temporary data folder (`DWNDO_DATA_DIR`), off-screen
(`DWNDO_OFFSCREEN=1`, no focus, no tray icon, pointer cannot hover it), waits for
`MainWindowHandle`, waits 60 s, reads `WorkingSet64`, `Win32_PerfRawData_PerfProc_Process.WorkingSetPrivate`,
`PrivateMemorySize64` and `TotalProcessorTime`, then closes the window (and kills it after a 2 s
grace period). `start_to_window_ms` is Start-Process to `MainWindowHandle`, not to first painted
frame.

## Results (idle, 60 s, off-screen, fresh data folder)

| Metric | Value |
|---|---|
| `exe_bytes` | 40,410,624 (38.5 MiB) |
| `idle_ws_mb` | 203.9 |
| `idle_private_ws_mb` | 155.3 |
| `idle_private_bytes_mb` | 226.9 |
| `idle_cpu_ms` | 2484.4 (about 4.1% of one core over the 60 s window) |
| `start_to_window_ms` | 2867.1 |

Notes:
- The idle CPU figure includes first-start initialization and the v0.1 window's painting work; it
  is not a steady-state floor. It still shows the headroom the v2 shell must recover (budget:
  0.2% or less, zero repaints when idle).
- Raw JSON is preserved at `.superpowers/phase1-baseline.json` (local, gitignored).
