# Installs (or updates) Heft outside the build folder, so a rebuild never touches the running copy.
#   powershell -File tools\install.ps1                 build release, then install
#   powershell -File tools\install.ps1 -From <exe>     install an already built exe
# A running Heft keeps working: its exe is renamed aside (Windows allows that) and the new one
# takes its place; the next start runs the new version. The desktop shortcut points at the install.
# The folder is under the user profile, not AppData: writes to AppData from inside a packaged
# (MSIX) app such as a terminal or an IDE may be redirected into that app's package.
param([string]$From = "", [string]$Dest = "$env:USERPROFILE\Programs\Heft")
$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
if (-not $From) {
    Push-Location $repo
    try { cargo build --release; if ($LASTEXITCODE -ne 0) { throw "build failed" } } finally { Pop-Location }
    $From = Join-Path $repo "target\release\heft.exe"
}
$From = (Resolve-Path $From).Path
New-Item -ItemType Directory -Force $Dest | Out-Null
$exe = Join-Path $Dest "heft.exe"
# First next to the target (a full disk stops here, the old copy untouched), then two renames.
# Heft knows these names and removes leftovers.
$stamp = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
$new = Join-Path $Dest "heft.$stamp.download"
$old = Join-Path $Dest "heft.$stamp.old"
try {
    Copy-Item $From $new
    if (Test-Path $exe) { Move-Item $exe $old }
    for ($try = 1; ; $try++) {
        try { Move-Item $new $exe; break }
        catch { if ($try -ge 5) { throw }; Start-Sleep -Seconds 1 } # an antivirus may be reading the new file
    }
} catch {
    if ((Test-Path $old) -and -not (Test-Path $exe)) { Move-Item $old $exe }
    Remove-Item $new -Force -ErrorAction SilentlyContinue
    throw
}
# Copies set aside by this and earlier updates; the ones still running stay until the next time.
Get-ChildItem $Dest -Filter "heft.*.old" | Remove-Item -Force -ErrorAction SilentlyContinue
# Local settings (heft.env, read by the web search tool): tools\local.env if present (untracked),
# else HEFT_RUSTXNG from the environment; nothing to write keeps an existing heft.env.
$envFile = Join-Path $Dest "heft.env"
$local = Join-Path $PSScriptRoot "local.env"
if (Test-Path $local) { Copy-Item $local $envFile -Force }
elseif ($env:HEFT_RUSTXNG) { Set-Content -Path $envFile -Value "HEFT_RUSTXNG=$env:HEFT_RUSTXNG" -Encoding ascii }
$version = (git -C $repo rev-parse --short HEAD) + " " + (Get-Date -Format "yyyy-MM-dd HH:mm")
Set-Content -Path (Join-Path $Dest "version.txt") -Value $version -Encoding ascii
$shell = New-Object -ComObject WScript.Shell
$desktop = [Environment]::GetFolderPath("Desktop")
$links = @(Get-ChildItem $desktop -Filter "*.lnk" | Where-Object { $shell.CreateShortcut($_.FullName).TargetPath -like "*\heft.exe" })
if ($links.Count -eq 0) { $links = @([pscustomobject]@{ FullName = (Join-Path $desktop "Heft.lnk") }) }
foreach ($l in $links) {
    $s = $shell.CreateShortcut($l.FullName)
    $s.TargetPath = $exe
    $s.WorkingDirectory = $Dest
    $s.IconLocation = "$exe,0"
    $s.Save()
    Write-Output ("shortcut: " + $l.FullName)
}
Write-Output ("installed " + $version + " -> " + $exe)
