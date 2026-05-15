Add-Type -AssemblyName System.Drawing

$src = Join-Path $PSScriptRoot '..\bukva-b-200.png'
$outIco = Join-Path $PSScriptRoot 'icon.ico'
$outPng = Join-Path $PSScriptRoot 'icon.png'

$source = [System.Drawing.Image]::FromFile((Resolve-Path $src))

# Pad to square (256x256) with transparent background, centered
$square = New-Object System.Drawing.Bitmap 256, 256
$g = [System.Drawing.Graphics]::FromImage($square)
$g.Clear([System.Drawing.Color]::Transparent)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
$g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality

# Fit source (200x150) inside 256x256 maintaining aspect ratio
$srcW = $source.Width
$srcH = $source.Height
$scale = [Math]::Min(256.0 / $srcW, 256.0 / $srcH)
$drawW = [int]($srcW * $scale)
$drawH = [int]($srcH * $scale)
$x = [int](([double]256 - $drawW) / 2)
$y = [int](([double]256 - $drawH) / 2)
$g.DrawImage($source, $x, $y, $drawW, $drawH)
$g.Dispose()
$source.Dispose()

# Save the 256x256 PNG (for Linux/Mac fallbacks)
$square.Save($outPng, [System.Drawing.Imaging.ImageFormat]::Png)

# Generate per-size PNGs and build a multi-resolution .ico (PNG-encoded entries, Vista+)
$sizes = @(16, 24, 32, 48, 64, 128, 256)
$pngBytesList = @()
foreach ($s in $sizes) {
    $bmp = New-Object System.Drawing.Bitmap $s, $s
    $gg = [System.Drawing.Graphics]::FromImage($bmp)
    $gg.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $gg.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $gg.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $gg.Clear([System.Drawing.Color]::Transparent)
    $gg.DrawImage($square, 0, 0, $s, $s)
    $gg.Dispose()

    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngBytesList += , $ms.ToArray()
    $bmp.Dispose()
    $ms.Dispose()
}
$square.Dispose()

# Build ICO container
$count = $sizes.Count
$headerSize = 6
$entrySize = 16
$dataOffset = $headerSize + ($entrySize * $count)

$out = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter $out

# ICONDIR
$bw.Write([uint16]0)        # Reserved
$bw.Write([uint16]1)        # Type = 1 (ICO)
$bw.Write([uint16]$count)   # Count

# ICONDIRENTRY[]
$offsets = @()
$running = $dataOffset
for ($i = 0; $i -lt $count; $i++) {
    $s = $sizes[$i]
    $bytes = $pngBytesList[$i]
    $w = if ($s -ge 256) { 0 } else { [byte]$s }
    $h = if ($s -ge 256) { 0 } else { [byte]$s }
    $bw.Write([byte]$w)        # Width
    $bw.Write([byte]$h)        # Height
    $bw.Write([byte]0)         # Color count
    $bw.Write([byte]0)         # Reserved
    $bw.Write([uint16]1)       # Planes
    $bw.Write([uint16]32)      # Bit count
    $bw.Write([uint32]$bytes.Length)  # Size of image data
    $bw.Write([uint32]$running)        # Offset
    $offsets += $running
    $running += $bytes.Length
}

# Image data
foreach ($bytes in $pngBytesList) {
    $bw.Write($bytes)
}

$bw.Flush()
[System.IO.File]::WriteAllBytes($outIco, $out.ToArray())
$bw.Dispose()
$out.Dispose()

Write-Output "Wrote $outIco"
Write-Output "Wrote $outPng"
