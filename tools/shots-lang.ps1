# Screenshots of the main screens in one language, for translators and reviewers.
# Usage: powershell -File tools\shots-lang.ps1 <code> [-Exe <heft.exe>] [-Folder <folder to scan>] [-Size <w>x<h>]
#   <code>: en, ru, de, ... or qps (pseudo-locale: stretched English, to find clipped text).
# Runs a copy of the exe as heft-t.exe with a clean temporary profile (HEFT_DATA_DIR), the made-up
# assistant findings (HEFT_AI_DEMO=1) and without taking focus (HEFT_NO_ACTIVATE=1); the mouse and
# keyboard are not touched. Pictures go to target\pt\lang\<code>\: main, chat, settings, about,
# delete, start.
param(
    [Parameter(Mandatory = $true, Position = 0)][string]$Code,
    [string]$Exe = "",
    [string]$Folder = "",
    # Other steps of HEFT_AI_SCRIPT (list in crates/heft/src/ai_dev.rs), e.g. "lang:ru;wait:1;shot:switched;quit".
    [string]$Steps = "",
    # Window size in logical pixels (the default profile opens at 1280x820), e.g. 1000x700 for a narrow toolbar.
    [string]$Size = ""
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not $Exe) {
    $Exe = @("$root\target\pt\debug\heft.exe", "$root\target\pt\release\heft.exe", "$root\target\debug\heft.exe") |
        Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $Exe) { throw "No heft.exe: build first (cargo build -p heft with CARGO_TARGET_DIR=target\pt)" }
}
if (-not $Folder) { $Folder = $root }
$out = Join-Path $root "target\pt\lang\$Code"
New-Item -ItemType Directory -Force $out | Out-Null
Get-ChildItem $out -Filter *.png -ErrorAction SilentlyContinue | Remove-Item -Force

$work = Join-Path $env:TEMP "heft-shots-$Code-$PID"
New-Item -ItemType Directory -Force "$work\data" | Out-Null
if ($Size -match '^(\d+)x(\d+)$') {
    Set-Content -Path "$work\data\settings.txt" -Value "win_w=$($Matches[1])`nwin_h=$($Matches[2])" -Encoding ascii
}
$copy = Join-Path $work "heft-t.exe"
Copy-Item $Exe $copy -Force
# Engine data and the bundle next to the exe are not needed: the demo hub runs without the engine.

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public class HeftLangShot {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  public struct RECT { public int L, T, R, B; }
}
'@
[HeftLangShot]::SetProcessDPIAware() | Out-Null

function Save-Window($proc, $file) {
    $proc.Refresh()
    $h = $proc.MainWindowHandle
    if ($h -eq 0) { Write-Warning "no window for $file"; return }
    $r = New-Object HeftLangShot+RECT
    [HeftLangShot]::GetWindowRect($h, [ref]$r) | Out-Null
    $bmp = New-Object System.Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $dc = $g.GetHdc(); [HeftLangShot]::PrintWindow($h, $dc, 2) | Out-Null; $g.ReleaseHdc($dc)
    $tmp = "$file.tmp.png"
    $bmp.Save($tmp, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    Move-Item $tmp $file -Force
}

$script = if ($Steps) { $Steps } else { "wait:2;shot:main;view:chat;wait:1;shot:chat;view:settings;wait:1;shot:settings;view:insights;" +
    "about;wait:1;shot:about;about-close;confirm;wait:2;shot:delete;close-dialog;home;wait:2;shot:start;quit" }
$envs = @{
    HEFT_LANG = $Code; HEFT_NO_ACTIVATE = "1"; HEFT_DATA_DIR = "$work\data"; HEFT_AI_DEMO = "1";
    HEFT_SHOT_DIR = $out; HEFT_AI_SCRIPT = $script
}
$saved = @{}
foreach ($k in $envs.Keys) { $saved[$k] = [Environment]::GetEnvironmentVariable($k); [Environment]::SetEnvironmentVariable($k, $envs[$k]) }
$log = Join-Path $work "stderr.log"
try {
    $proc = Start-Process -FilePath $copy -ArgumentList "`"$Folder`"" -PassThru -RedirectStandardError $log -RedirectStandardOutput "$work\stdout.log"
} finally {
    foreach ($k in $envs.Keys) { [Environment]::SetEnvironmentVariable($k, $saved[$k]) }
}
$done = @{}
$deadline = (Get-Date).AddMinutes(4)
while (-not $proc.HasExited -and (Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 200
    if (-not (Test-Path $log)) { continue }
    $lines = Get-Content $log -ErrorAction SilentlyContinue | Where-Object { $_.Contains("[shot] ") }
    foreach ($l in $lines) {
        $name = ($l -split "\[shot\] ", 2)[1].Trim()
        if ($name -and -not $done.ContainsKey($name)) {
            Start-Sleep -Milliseconds 400
            Save-Window $proc (Join-Path $out "$name.png")
            $done[$name] = $true
            "  $name.png"
        }
    }
}
if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force; Write-Warning "timed out; log: $log" }
"saved $($done.Count) pictures to $out"
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
