param(
  [string]$Src = "C:\Users\chachi\AppData\Local\Temp\mwc_ss8.jpg",
  [string]$Dst = "E:\Hry\a\Lobby Launcher\src\assets\covers\my-winter-car.jpg"
)
Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Image]::FromFile($Src)
$out = [System.Drawing.Bitmap]::new(600, 900)
$g = [System.Drawing.Graphics]::FromImage($out)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.DrawImage($img, (New-Object System.Drawing.Rectangle 0, 0, 600, 900), 840, 0, 720, 1080, [System.Drawing.GraphicsUnit]::Pixel)
$g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
$encoders = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders()
$enc = $encoders | Where-Object { $_.MimeType -eq 'image/jpeg' }
$ep = New-Object System.Drawing.Imaging.EncoderParameters 1
$ep.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter(
  [System.Drawing.Imaging.Encoder]::Quality, [int64]82)
$out.Save($Dst, $enc, $ep)
$g.Dispose(); $out.Dispose(); $img.Dispose()
Write-Output "saved $Dst"
