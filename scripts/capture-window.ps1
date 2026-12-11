param([string]$OutPath = "C:\Users\chachi\AppData\Local\Temp\lobby_native.png")

Add-Type -AssemblyName System.Drawing

$sig = @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class Cap {
  public delegate bool EnumProc(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr p);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  public static IntPtr Find(uint pid, string title) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((h, p) => {
      uint id; GetWindowThreadProcessId(h, out id);
      if (id != pid) return true;
      var t = new StringBuilder(512); GetWindowTextW(h, t, 512);
      if (t.ToString() == title) { found = h; return false; }
      return true;
    }, IntPtr.Zero);
    return found;
  }
  public static bool Visible(IntPtr h) { return IsWindowVisible(h); }
  public static int[] Rect(IntPtr h) {
    RECT r; GetWindowRect(h, out r);
    return new int[] { r.L, r.T, r.R - r.L, r.B - r.T };
  }
  public static bool Print(IntPtr h, IntPtr hdc) { return PrintWindow(h, hdc, 2); }
}
"@
Add-Type -TypeDefinition $sig

$p = Get-Process "Lobby Launcher" -ErrorAction SilentlyContinue
if (-not $p) { $p = Get-Process Lobby -ErrorAction SilentlyContinue }
if (-not $p) { "no process"; exit 1 }

$h = [Cap]::Find([uint32]$p.Id, "Lobby")
if ($h -eq [IntPtr]::Zero) { "window not found"; exit 1 }

$visible = [Cap]::Visible($h)
$r = [Cap]::Rect($h)
"handle=$h visible=$visible size=$($r[2])x$($r[3])"

if ($visible -and $r[2] -gt 0 -and $r[3] -gt 0) {
  $bmp = New-Object System.Drawing.Bitmap $r[2], $r[3]
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $hdc = $g.GetHdc()
  [void][Cap]::Print($h, $hdc)
  $g.ReleaseHdc($hdc)
  $g.Dispose()
  $bmp.Save($OutPath, [System.Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
  "saved $OutPath"
}
