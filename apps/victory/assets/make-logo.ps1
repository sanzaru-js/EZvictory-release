param([string]$Out)
Add-Type -AssemblyName System.Drawing
$W = 1200; $H = 660
$bmp = New-Object System.Drawing.Bitmap($W, $H, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'
$g.TextRenderingHint = 'AntiAliasGridFit'
$g.Clear([System.Drawing.Color]::Transparent)

$cyan = [System.Drawing.Color]::FromArgb(255, 34, 230, 255)
$pink = [System.Drawing.Color]::FromArgb(255, 255, 60, 172)
$orange = [System.Drawing.Color]::FromArgb(255, 255, 170, 60)
$dark = [System.Drawing.Color]::FromArgb(255, 18, 10, 30)

function New-Grad([float]$x0, [float]$x1, [float]$y) {
    $b = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        (New-Object System.Drawing.PointF($x0, $y)), (New-Object System.Drawing.PointF($x1, $y)), $cyan, $orange)
    $blend = New-Object System.Drawing.Drawing2D.ColorBlend(3)
    $blend.Colors = @($cyan, $pink, $orange)
    $blend.Positions = @([float]0, [float]0.5, [float]1)
    $b.InterpolationColors = $blend
    return $b
}

function Glow($path, [System.Drawing.Color]$c, [int[]]$widths, [int]$alpha) {
    foreach ($w in $widths) {
        $p = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb($alpha, $c), $w)
        $p.LineJoin = 'Round'
        $g.DrawPath($p, $path)
        $p.Dispose()
    }
}

# --- Diamond with the EZ monogram -------------------------------------------
$cx = 600; $cy = 180; $r = 150
$diamond = New-Object System.Drawing.Drawing2D.GraphicsPath
$diamond.AddPolygon([System.Drawing.PointF[]]@(
    (New-Object System.Drawing.PointF($cx, ($cy - $r))),
    (New-Object System.Drawing.PointF(($cx + $r), $cy)),
    (New-Object System.Drawing.PointF($cx, ($cy + $r))),
    (New-Object System.Drawing.PointF(($cx - $r), $cy))))
$inner = New-Object System.Drawing.Drawing2D.GraphicsPath
$ri = $r - 22
$inner.AddPolygon([System.Drawing.PointF[]]@(
    (New-Object System.Drawing.PointF($cx, ($cy - $ri))),
    (New-Object System.Drawing.PointF(($cx + $ri), $cy)),
    (New-Object System.Drawing.PointF($cx, ($cy + $ri))),
    (New-Object System.Drawing.PointF(($cx - $ri), $cy))))

# Dark plate inside the diamond so the letters read over any sky.
$g.FillPath((New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(170, 18, 10, 30))), $diamond)
Glow $diamond $pink @(46, 34, 24) 22
$pd = New-Object System.Drawing.Pen($dark, 20); $pd.LineJoin = 'Miter'; $g.DrawPath($pd, $diamond)
$grad = New-Grad ($cx - $r) ($cx + $r) $cy
$pg = New-Object System.Drawing.Pen($grad, 10); $pg.LineJoin = 'Miter'; $g.DrawPath($pg, $diamond)
$pi = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(150, 255, 255, 255), 2); $g.DrawPath($pi, $inner)

# Horizon lines either side of the diamond.
foreach ($side in @(-1, 1)) {
    for ($k = 0; $k -lt 3; $k++) {
        $y = $cy + 18 + $k * 16
        $len = 250 - $k * 60
        $x0 = $cx + $side * ($r + 24 - $k * 0)
        $x1 = $x0 + $side * $len
        $lb = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
            (New-Object System.Drawing.PointF($x0, $y)), (New-Object System.Drawing.PointF($x1, $y)),
            [System.Drawing.Color]::FromArgb(230 - $k * 50, $(if ($side -lt 0) { $cyan } else { $orange })),
            [System.Drawing.Color]::FromArgb(0, $(if ($side -lt 0) { $cyan } else { $orange })))
        $lp = New-Object System.Drawing.Pen($lb, (5 - $k)); $g.DrawLine($lp, $x0, $y, $x1, $y)
        $lp.Dispose(); $lb.Dispose()
    }
}

$fam = New-Object System.Drawing.FontFamily('Segoe UI Black')
$style = [int][System.Drawing.FontStyle]::Italic
$fmt = [System.Drawing.StringFormat]::GenericTypographic

function Text-Path([string]$s, [float]$size, [float]$cxText, [float]$top) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $p.AddString($s, $fam, $style, $size, (New-Object System.Drawing.PointF(0, 0)), $fmt)
    $b = $p.GetBounds()
    $m = New-Object System.Drawing.Drawing2D.Matrix
    $m.Translate(($cxText - $b.X - $b.Width / 2), ($top - $b.Y))
    $p.Transform($m)
    return $p
}

$ez = Text-Path 'EZ' 150 ($cx - 4) ($cy - 56)
$po = New-Object System.Drawing.Pen($dark, 16); $po.LineJoin = 'Round'; $g.DrawPath($po, $ez)
$eb = $ez.GetBounds()
$g.FillPath((New-Grad $eb.Left $eb.Right $cy), $ez)
$pw = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(110, 255, 255, 255), 1.5); $g.DrawPath($pw, $ez)

# --- Wordmark ---------------------------------------------------------------
$word = Text-Path 'EZvictory' 178 600 380
$wb = $word.GetBounds()
Glow $word $pink @(52, 38, 26) 20
$po2 = New-Object System.Drawing.Pen($dark, 22); $po2.LineJoin = 'Round'; $g.DrawPath($po2, $word)
$g.FillPath((New-Grad $wb.Left $wb.Right ($wb.Top + $wb.Height / 2)), $word)
# Light sheen on the top half of the letters.
$g.SetClip($word)
$sheen = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
    (New-Object System.Drawing.PointF(0, $wb.Top)), (New-Object System.Drawing.PointF(0, ($wb.Top + $wb.Height * 0.55))),
    [System.Drawing.Color]::FromArgb(120, 255, 255, 255), [System.Drawing.Color]::FromArgb(0, 255, 255, 255))
$g.FillRectangle($sheen, $wb.Left, $wb.Top, $wb.Width, ($wb.Height * 0.55))
$g.ResetClip()
$g.DrawPath($pw, $word)

# --- Crop to what was drawn, with a margin -----------------------------------
$minX = $W; $minY = $H; $maxX = 0; $maxY = 0
$data = $bmp.LockBits((New-Object System.Drawing.Rectangle(0, 0, $W, $H)), 'ReadOnly', $bmp.PixelFormat)
$bytes = New-Object byte[] ($data.Stride * $H)
[System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, $bytes.Length)
$bmp.UnlockBits($data)
for ($y = 0; $y -lt $H; $y++) {
    $row = $y * $data.Stride
    for ($x = 0; $x -lt $W; $x++) {
        if ($bytes[$row + $x * 4 + 3] -gt 8) {
            if ($x -lt $minX) { $minX = $x }; if ($x -gt $maxX) { $maxX = $x }
            if ($y -lt $minY) { $minY = $y }; if ($y -gt $maxY) { $maxY = $y }
        }
    }
}
$pad = 6
$minX = [Math]::Max(0, $minX - $pad); $minY = [Math]::Max(0, $minY - $pad)
$maxX = [Math]::Min($W - 1, $maxX + $pad); $maxY = [Math]::Min($H - 1, $maxY + $pad)
$crop = $bmp.Clone((New-Object System.Drawing.Rectangle($minX, $minY, ($maxX - $minX + 1), ($maxY - $minY + 1))), $bmp.PixelFormat)
$crop.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
"saved {0}x{1} (bounds x {2}-{3}, y {4}-{5})" -f $crop.Width, $crop.Height, $minX, $maxX, $minY, $maxY
