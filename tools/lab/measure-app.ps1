# Measure a DWNDO build: exe size, start to window, idle memory and idle CPU.
# Runs the exe on a fresh temporary data folder (DWNDO_DATA_DIR), off-screen
# (DWNDO_OFFSCREEN=1) so the desktop is not disturbed and the pointer cannot hover the window.
# Always closes the process it started.
#
#   pwsh -File tools/lab/measure-app.ps1 -Exe target/release/dwndo.exe -Seconds 60 -Out .superpowers/phase1-baseline.json
param(
    [Parameter(Mandatory)][string]$Exe,
    [int]$Seconds = 60,
    [Parameter(Mandatory)][string]$Out
)

$ErrorActionPreference = "Stop"
$Exe = (Resolve-Path $Exe).Path
$exeName = [System.IO.Path]::GetFileNameWithoutExtension($Exe)

# One instance only: another instance would receive this launch instead of the measured window.
$others = Get-Process -Name $exeName -ErrorAction SilentlyContinue
if ($others) {
    throw "Close the running $exeName (pid $($others.Id -join ', ')) before measuring: a launch would hand its command to it."
}

$work = Join-Path ([System.IO.Path]::GetTempPath()) ("dwndo-measure-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path (Join-Path $work "data") | Out-Null

$saved = @{
    DWNDO_DATA_DIR = $env:DWNDO_DATA_DIR
    DWNDO_OFFSCREEN = $env:DWNDO_OFFSCREEN
    DWNDO_ZOOM = $env:DWNDO_ZOOM
    DWNDO_DEV_SHELL = $env:DWNDO_DEV_SHELL
}
$env:DWNDO_DATA_DIR = Join-Path $work "data"
$env:DWNDO_OFFSCREEN = "1"
Remove-Item Env:DWNDO_ZOOM -ErrorAction SilentlyContinue
Remove-Item Env:DWNDO_DEV_SHELL -ErrorAction SilentlyContinue

$proc = $null
try {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -PassThru -FilePath $Exe
    $startToWindow = $null
    $deadline = $sw.Elapsed.TotalSeconds + 20
    while ($sw.Elapsed.TotalSeconds -lt $deadline) {
        $proc.Refresh()
        if ($proc.HasExited) { throw "$exeName exited early (code $($proc.ExitCode))" }
        if ($proc.MainWindowHandle -ne [IntPtr]::Zero) {
            $startToWindow = $sw.Elapsed.TotalMilliseconds
            break
        }
        Start-Sleep -Milliseconds 10
    }
    if ($null -eq $startToWindow) { throw "no main window handle after 20 s" }

    # Wait out the measurement window, then read the counters once.
    $remaining = $Seconds - $sw.Elapsed.TotalSeconds
    if ($remaining -gt 0) { Start-Sleep -Seconds $remaining }
    $proc.Refresh()
    if ($proc.HasExited) { throw "$exeName exited during measurement (code $($proc.ExitCode))" }

    $ws = [double]$proc.WorkingSet64
    $privateWs = [double]$proc.PrivateMemorySize64
    $perf = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$($proc.Id)" -ErrorAction SilentlyContinue
    $wsPrivate = if ($perf -and $perf.WorkingSetPrivate) { [double]$perf.WorkingSetPrivate } else { 0.0 }
    $cpu = [double]$proc.TotalProcessorTime.TotalMilliseconds

    $result = [ordered]@{
        exe_bytes = [int64](Get-Item $Exe).Length
        idle_ws_mb = [math]::Round($ws / 1MB, 1)
        idle_private_ws_mb = [math]::Round($wsPrivate / 1MB, 1)
        idle_private_bytes_mb = [math]::Round($privateWs / 1MB, 1)
        idle_cpu_ms = [math]::Round($cpu, 1)
        start_to_window_ms = [math]::Round($startToWindow, 1)
        seconds = $Seconds
    }
    $json = $result | ConvertTo-Json
    $outDir = Split-Path -Parent $Out
    if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Path $outDir | Out-Null }
    Set-Content -Path $Out -Value $json -Encoding utf8
    $json
}
finally {
    if ($proc -and -not $proc.HasExited) {
        try { $proc.CloseMainWindow() | Out-Null } catch {}
        if (-not $proc.WaitForExit(2000)) {
            try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch {}
            try { $proc.WaitForExit(2000) | Out-Null } catch {}
        }
    }
    foreach ($k in $saved.Keys) {
        if ($null -eq $saved[$k]) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
        else { Set-Item "Env:$k" $saved[$k] }
    }
    Remove-Item -Recurse -Force -Path $work -ErrorAction SilentlyContinue
}
