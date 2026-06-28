$ErrorActionPreference = 'Stop'
$iconDir = Join-Path (Join-Path $PSScriptRoot '..') 'apps\desktop\src-tauri\icons'
New-Item -ItemType Directory -Force -Path $iconDir | Out-Null

Add-Type -AssemblyName System.Drawing

function New-ReliqBitmap([int]$size) {
    $bitmap = New-Object System.Drawing.Bitmap($size, $size)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $graphics.Clear([System.Drawing.Color]::FromArgb(255, 30, 64, 175))

    $brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 56, 189, 248))
    $penWidth = [Math]::Max(2, [int]($size / 16))
    $pen = New-Object System.Drawing.Pen($brush, $penWidth)
    $margin = [int]($size * 0.2)
    $graphics.DrawLine($pen, $margin, [int]($size * 0.35), [int]($size * 0.5), [int]($size * 0.2))
    $graphics.DrawLine($pen, [int]($size * 0.5), [int]($size * 0.2), [int]($size - $margin), [int]($size * 0.35))
    $graphics.DrawLine($pen, $margin, [int]($size * 0.55), [int]($size * 0.5), [int]($size * 0.75))
    $graphics.DrawLine($pen, [int]($size * 0.5), [int]($size * 0.75), [int]($size - $margin), [int]($size * 0.55))

    $graphics.Dispose()
    $pen.Dispose()
    $brush.Dispose()
    return $bitmap
}

@{
    '32x32.png' = 32
    '128x128.png' = 128
    '128x128@2x.png' = 256
}.GetEnumerator() | ForEach-Object {
    $bitmap = New-ReliqBitmap $_.Value
    $path = Join-Path $iconDir $_.Key
    $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
    Write-Host "Created $path"
}

$iconBitmap = New-ReliqBitmap 256
$iconPath = Join-Path $iconDir 'icon.ico'
$icon = [System.Drawing.Icon]::FromHandle($iconBitmap.GetHicon())
$fileStream = [System.IO.File]::Create($iconPath)
$icon.Save($fileStream)
$fileStream.Close()
$icon.Dispose()
$iconBitmap.Dispose()

Copy-Item $iconPath (Join-Path $iconDir 'icon.icns') -ErrorAction SilentlyContinue
Write-Host "Created $iconPath"
Write-Host 'Icon generation complete.'
