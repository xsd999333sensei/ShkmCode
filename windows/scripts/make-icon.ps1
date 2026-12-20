
Add-Type -AssemblyName System.Drawing
$size = 256
$bmp = New-Object System.Drawing.Bitmap($size, $size)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.Clear([System.Drawing.Color]::Transparent)
$rect = New-Object System.Drawing.Rectangle(10, 10, 236, 236)
$path = New-Object System.Drawing.Drawing2D.GraphicsPath
$r = 54
$path.AddArc($rect.X, $rect.Y, $r, $r, 180, 90)
$path.AddArc($rect.Right - $r, $rect.Y, $r, $r, 270, 90)
$path.AddArc($rect.Right - $r, $rect.Bottom - $r, $r, $r, 0, 90)
$path.AddArc($rect.X, $rect.Bottom - $r, $r, $r, 90, 90)
$path.CloseFigure()
$bgBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush($rect, [System.Drawing.Color]::FromArgb(255, 24, 20, 32), [System.Drawing.Color]::FromArgb(255, 12, 14, 20), 45)
$g.FillPath($bgBrush, $path)
$pen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255, 192, 139, 232), 4)
$g.DrawPath($pen, $path)
$font = New-Object System.Drawing.Font('Consolas', 92, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
$textBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush((New-Object System.Drawing.Rectangle(0,0,256,256)), [System.Drawing.Color]::FromArgb(255, 192, 139, 232), [System.Drawing.Color]::FromArgb(255, 143, 169, 236), 90)
$g.DrawString('>_', $font, $textBrush, 32, 68)
$bmp.Save('assets/icon.png', [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
