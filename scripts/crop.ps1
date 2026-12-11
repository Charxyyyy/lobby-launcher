param([string]$Src, [string]$Dst, [int]$X, [int]$Y, [int]$W, [int]$H, [int]$Scale = 2)
Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Image]::FromFile($Src)
$rect = [System.Drawing.Rectangle]::new($X, $Y, $W, $H)
$tmp = [System.Drawing.Bitmap]::new($img)
$crop = $tmp.Clone($rect, $img.PixelFormat)
$bmp = [System.Drawing.Bitmap]::new([int]($W * $Scale), [int]($H * $Scale))
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
$g.DrawImage($crop, 0, 0, $W * $Scale, $H * $Scale)
$bmp.Save($Dst, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $crop.Dispose(); $tmp.Dispose(); $img.Dispose()
Write-Output "saved $Dst"
