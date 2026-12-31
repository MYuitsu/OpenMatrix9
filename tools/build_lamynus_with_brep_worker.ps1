# SPDX-License-Identifier: LGPL-2.1-or-later
# Build the contained restore worker first, then embed its image digest in Lamynus.
# This does not authenticate dependent native libraries or publish a release.
$ErrorActionPreference = 'Stop'
$repoRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$targetInput = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$targetPath = if ([System.IO.Path]::IsPathRooted($targetInput)) {
    [System.IO.Path]::GetFullPath($targetInput)
} else { [System.IO.Path]::GetFullPath((Join-Path $repoRoot $targetInput)) }
$component = [IO.DirectoryInfo]::new($targetPath)
while ($null -ne $component) {
    if ($component.Exists -and ($component.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
        throw 'The build target must not pass through a filesystem link.'
    }
    $component = $component.Parent
}
$fingerprints = Join-Path $targetPath 'debug/.fingerprint'
if ($targetPath -ne (Join-Path $repoRoot 'target') -and
    (-not (Test-Path -LiteralPath $fingerprints -PathType Container) -or
     -not (Get-ChildItem -LiteralPath $fingerprints -Filter 'lamynus-core-*' -Directory | Select-Object -First 1))) {
    throw 'An alternate target must already contain an Lamynus build.'
}
if (Get-Process -Name 'lamynus' -ErrorAction SilentlyContinue) {
    throw 'Lamynus is running. Close it before rebuilding the worker and application together.'
}
$priorTarget = $env:CARGO_TARGET_DIR
$priorDigest = $env:LAMYNUS_BREP_WORKER_SHA256
$priorNativeDigest = $env:LAMYNUS_NATIVE_BREP_WORKER_SHA256
try {
    $env:CARGO_TARGET_DIR = $targetPath
    Push-Location -LiteralPath $repoRoot
    try {
        & python tools/cargo_logged.py build -p lamynus-kernel --features isolated-brep-worker --bin lamynus-brep-restore-worker --bin lamynus-native-brep-worker -j 2
        if ($LASTEXITCODE -ne 0) { throw 'BRep worker build failed.' }
        $workerPath = Join-Path $targetPath 'debug/lamynus-brep-restore-worker.exe'
        $env:LAMYNUS_BREP_WORKER_SHA256 = (Get-FileHash -LiteralPath $workerPath -Algorithm SHA256).Hash.ToLowerInvariant()
        $nativeWorkerPath = Join-Path $targetPath 'debug/lamynus-native-brep-worker.exe'
        $env:LAMYNUS_NATIVE_BREP_WORKER_SHA256 = (Get-FileHash -LiteralPath $nativeWorkerPath -Algorithm SHA256).Hash.ToLowerInvariant()
        & python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2
        if ($LASTEXITCODE -ne 0) { throw 'Lamynus build failed.' }
        Write-Output "Built Lamynus with BRep worker image SHA-256 $env:LAMYNUS_BREP_WORKER_SHA256 and native BRep worker image SHA-256 $env:LAMYNUS_NATIVE_BREP_WORKER_SHA256"
    } finally {
        Pop-Location
    }
} finally {
    $env:CARGO_TARGET_DIR = $priorTarget
    $env:LAMYNUS_BREP_WORKER_SHA256 = $priorDigest
    $env:LAMYNUS_NATIVE_BREP_WORKER_SHA256 = $priorNativeDigest
}
