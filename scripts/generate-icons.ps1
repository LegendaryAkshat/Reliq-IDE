#!/usr/bin/env pwsh
# Generates Tauri application icons from the RELIQ brand logo.

$ErrorActionPreference = 'Stop'
$repoRoot = Join-Path $PSScriptRoot '..'
$logoPath = Join-Path $repoRoot 'assets\logo.png'

if (-not (Test-Path $logoPath)) {
    Write-Error "Logo not found at $logoPath"
    exit 1
}

Push-Location (Join-Path $repoRoot 'apps\desktop')
try {
    npm run tauri icon -- $logoPath
    Write-Host 'Tauri icons generated from brand logo.'
} finally {
    Pop-Location
}
