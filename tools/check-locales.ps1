# Checks the language files in crates\heft-i18n\locales against en.ftl.
# Usage: powershell -File tools\check-locales.ps1 [codes...]   (no codes: every file, plus the sources)
# Exit code 1 when anything is wrong; each problem is one "ERROR" line.
# Checks keys, placeholders, CLDR plural forms (Arabic six, Hebrew one/two/other, Persian and Urdu one/other),
# empty values, syntax, direction control characters (U+200E/F, U+061C, U+202A-E, U+2066-9: Heft sets the
# direction itself, docs/TRANSLATING.md) and, on a full run, the keys the code uses.
# Elsewhere (macOS): cargo run -q -p heft-i18n --bin check-locales -- [codes...]
$root = Split-Path -Parent $PSScriptRoot
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $root "target\pt" }
Push-Location $root
try {
    cargo run -q -p heft-i18n --bin check-locales -- @args
    $code = $LASTEXITCODE
} finally {
    Pop-Location
}
exit $code
