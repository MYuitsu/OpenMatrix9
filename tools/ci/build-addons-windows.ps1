# SPDX-License-Identifier: LGPL-2.1-or-later
# Build the add-on packages shipped beside the standalone ZIP (installed from Tools > Add-ons).
# The DLL is compiled here and only ever lives in the build output, never in the repository.
param([string]$OutDir = (Join-Path $PSScriptRoot '../../build/ci/standalone/addons'))
$ErrorActionPreference = 'Stop'
$source = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$OutDir = [IO.Path]::GetFullPath($OutDir)
. (Join-Path $PSScriptRoot 'msvc.ps1')
Initialize-LamynusMsvc
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $source 'target' }
$env:CARGO_TARGET_DIR = [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR)
$release = Join-Path $env:CARGO_TARGET_DIR 'release'
# Native add-ons: cargo package, DLL name, add-on id, version (zip name) and the menu the
# smoke test lists. Every Matrix-style command ships in ONE package (lamynus_matrix): one
# Windows x64 DLL beside its manifest, the help pages (commands/<Menu>/<Code>.md), the
# README and the icons.
$native = @(
    @{ crate = 'lamynus-addon-matrix'; dll = 'lamynus_matrix.dll'; dir = 'matrix'; id = 'lamynus_matrix' }
)
Push-Location $source
try {
    foreach ($a in $native) {
        & python tools/cargo_logged.py build --locked --release -p $a.crate --lib --features export -j 2
        if ($LASTEXITCODE -ne 0) { throw "$($a.dir) add-on build failed" }
        & python tools/verify_addon_exports.py (Join-Path $release $a.dll) (Join-Path $source "addons/$($a.dir)/addon/lamynus_addon.toml")
        if ($LASTEXITCODE -ne 0) { throw "$($a.dir) native command table does not match the package" }
    }
    & python tools/cargo_logged.py build --locked --release -p lamynus-addons --features native --bin lamynus-addon -j 2
    if ($LASTEXITCODE -ne 0) { throw 'lamynus-addon packaging tool build failed' }
} finally { Pop-Location }

$tool = Join-Path $release 'lamynus-addon.exe'
$catalog = Join-Path $source 'Resources/menu/layout.json'
$stage = Join-Path $OutDir 'stage'
Remove-Item -Recurse -Force $OutDir -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null

$packages = @()
foreach ($a in $native) {
    $src = Join-Path $source "addons/$($a.dir)/addon"
    $dst = Join-Path $stage $a.dir
    New-Item -ItemType Directory -Force $dst | Out-Null
    $text = (Get-Content -Raw -LiteralPath (Join-Path $src 'lamynus_addon.toml')).Replace('@PLATFORM@', 'windows-x64').Replace('@ENTRY@', $a.dll)
    [IO.File]::WriteAllText((Join-Path $dst 'lamynus_addon.toml'), $text, (New-Object Text.UTF8Encoding $false))
    Copy-Item (Join-Path $release $a.dll) (Join-Path $dst $a.dll)
    foreach ($extra in @('icons', 'commands', 'lang')) {
        if (Test-Path (Join-Path $src $extra)) {
            Copy-Item -Recurse (Join-Path $src $extra) (Join-Path $dst $extra)
        }
    }
    foreach ($guide in @('README.md', 'curve-input.md', 'surface-input.md', 'tools-input.md')) {
        if (Test-Path (Join-Path $src $guide)) {
            Copy-Item (Join-Path $src $guide) (Join-Path $dst $guide)
        }
    }
    $version = ([regex]::Match($text, '(?m)^version\s*=\s*"([^"]+)"')).Groups[1].Value
    if (-not $version) { throw "$($a.dir): no version in manifest" }
    $a.zip = "$($a.id)-$version-windows-x64.zip"
    $packages += @{ src = $dst; out = $a.zip }
}
$packages += @{ src = Join-Path $source 'addons/ring_sizes'; out = 'ring_sizes-1.0.0.zip' }
foreach ($p in $packages) {
    $zip = Join-Path $OutDir $p.out
    & $tool --catalog $catalog build $p.src -o $zip
    if ($LASTEXITCODE -ne 0) { throw "Packaging $($p.out) failed" }
    & $tool --catalog $catalog validate $zip
    if ($LASTEXITCODE -ne 0) { throw "Validation of $($p.out) failed" }
}

# Smoke test in a throw-away config: install, enable (each native DLL really loads and
# answers its command list), list the Gems menu, uninstall.
$config = Join-Path $OutDir 'smoke-config'
foreach ($a in $native) {
    & $tool --catalog $catalog --config $config install (Join-Path $OutDir $a.zip) --enable --yes
    if ($LASTEXITCODE -ne 0) { throw "$($a.id) install/enable smoke test failed" }
}
foreach ($menu in @('Gems', 'Clayoo', 'Surface', 'Tools')) {
    & $tool --catalog $catalog --config $config menu $menu
    if ($LASTEXITCODE -ne 0) { throw "$menu command listing failed" }
}
foreach ($a in $native) {
    & $tool --catalog $catalog --config $config uninstall $a.id
    if ($LASTEXITCODE -ne 0) { throw "$($a.id) uninstall smoke test failed" }
}
Remove-Item -Recurse -Force $stage, $config

Push-Location $OutDir
try {
    Get-ChildItem -Filter *.zip | Sort-Object Name | ForEach-Object {
        '{0}  {1}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant(), $_.Name
    } | Set-Content -LiteralPath 'SHA256SUMS.txt' -Encoding ascii
} finally { Pop-Location }
Get-ChildItem $OutDir | Format-Table Name, Length
