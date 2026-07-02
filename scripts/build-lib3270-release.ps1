#!/usr/bin/env pwsh
# Build or prepare a release lib3270.dll for embedding in reliq-desktop.
#
# The MinGW meson build compiles with -O3 but still embeds -ggdb3 debug symbols (~90 MB).
# Stripping produces a ~350 KB DLL with identical runtime behavior.
#
# Usage:
#   pwsh scripts/build-lib3270-release.ps1              # strip crates/lib3270-ffi/lib3270.dll in place
#   pwsh scripts/build-lib3270-release.ps1 -Rebuild     # meson compile sibling lib3270, then strip + copy
#   pwsh scripts/build-lib3270-release.ps1 -SourcePath D:\src\lib3270

param(
    [switch]$Rebuild,
    [string]$SourcePath = ""
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$DestDll = Join-Path $RepoRoot "crates\lib3270-ffi\lib3270.dll"
$MingwBin = "C:\msys64\mingw64\bin"
$Strip = Join-Path $MingwBin "strip.exe"
$Meson = Join-Path $MingwBin "meson.exe"

function Format-Mb([long]$Bytes) {
    return [math]::Round($Bytes / 1MB, 2)
}

function Strip-Lib3270Dll([string]$Path) {
    if (-not (Test-Path $Strip)) {
        throw "MinGW strip not found at $Strip (install MSYS2 mingw64)."
    }
    $before = (Get-Item $Path).Length
    & $Strip --strip-unneeded $Path
    if ($LASTEXITCODE -ne 0) {
        throw "strip failed for $Path"
    }
    $after = (Get-Item $Path).Length
    Write-Host "  stripped: $(Format-Mb $before) MB -> $(Format-Mb $after) MB"
}

function Resolve-Lib3270Source {
    param([string]$Override)
    if ($Override) {
        return (Resolve-Path $Override).Path
    }
    $candidate = Join-Path (Split-Path $RepoRoot -Parent) "lib3270"
    if (-not (Test-Path (Join-Path $candidate "meson.build"))) {
        throw "lib3270 source not found at $candidate. Pass -SourcePath."
    }
    return (Resolve-Path $candidate).Path
}

if ($Rebuild) {
    if (-not (Test-Path $Meson)) {
        throw "meson not found at $Meson (install MSYS2: pacman -S mingw-w64-x86_64-meson mingw-w64-x86_64-ninja)"
    }

    $LibSrc = Resolve-Lib3270Source -Override $SourcePath
    $BuildDir = Join-Path $LibSrc ".build-release"

    Write-Host "==> Building lib3270 from source (release)"
    Write-Host "    source: $LibSrc"
    Write-Host "    build:  $BuildDir"

    $env:PATH = "$MingwBin;$env:PATH"

    if (-not (Test-Path $BuildDir)) {
        & $Meson setup $BuildDir $LibSrc `
            --buildtype=release `
            --default-library=shared `
            --strip `
            -Ddebug=false
        if ($LASTEXITCODE -ne 0) { throw "meson setup failed" }
    }

    & $Meson compile -C $BuildDir
    if ($LASTEXITCODE -ne 0) { throw "meson compile failed" }

    $BuiltDll = Join-Path $BuildDir "lib3270.dll"
    if (-not (Test-Path $BuiltDll)) {
        throw "Expected output not found: $BuiltDll"
    }

    Copy-Item $BuiltDll $DestDll -Force
    $sizeMb = Format-Mb (Get-Item $DestDll).Length
    Write-Host "==> Copied to $DestDll ($sizeMb MB before final strip)"
    Strip-Lib3270Dll $DestDll
} else {
    if (-not (Test-Path $DestDll)) {
        throw "Missing $DestDll - run with -Rebuild first or copy a lib3270.dll there."
    }
    Write-Host "==> Stripping embedded lib3270.dll"
    Strip-Lib3270Dll $DestDll
}

$finalMb = Format-Mb (Get-Item $DestDll).Length
Write-Host "==> Done: $DestDll ($finalMb MB)"
Write-Host "    Rebuild reliq-desktop to embed the smaller DLL: cargo build -p reliq-desktop --release"
