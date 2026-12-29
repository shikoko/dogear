# Presses keys, and watches the small box's place on the screen, as often as it can. Says for each key when what's there
# changed, and when the box wasn't there.
param([string]$Pictures)
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
public static class Watch {
  delegate bool Each(IntPtr window, IntPtr nothing);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr nothing);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int most);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, int[] edges);
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr window);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint how, UIntPtr extra);
  [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr window);
  [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr window, IntPtr dc);
  [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr to, int x, int y, int w, int h, IntPtr from, int fx, int fy, uint how);

  public static IntPtr Find(string title) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((window, nothing) => {
      var text = new StringBuilder(200);
      GetWindowText(window, text, 200);
      if (IsWindowVisible(window) && text.ToString() == title) found = window;
      return found == IntPtr.Zero;
    }, IntPtr.Zero);
    return found;
  }
  static void Key(byte key, bool up) { keybd_event(key, 0, up ? 2u : 0u, UIntPtr.Zero); }
  static bool IsPanel(int c) {
    int r = (c >> 16) & 255, g = (c >> 8) & 255, b = c & 255;
    return Math.Abs(r - 0x12) < 5 && Math.Abs(g - 0x15) < 5 && Math.Abs(b - 0x1c) < 5;
  }
  public static void Front(string title) {
    Key(0x7E, false); Key(0x7E, true);
    SetForegroundWindow(Find(title));
  }
  public static string FrontTitle() {
    var text = new StringBuilder(200);
    GetWindowText(GetForegroundWindow(), text, 200);
    return text.ToString();
  }
  // The box is 24 from the left and the bottom of the app's window, and 520 wide.
  public static string Press(string app, string what, byte key, bool alt, int length, string picture) {
    var edges = new int[4];
    GetWindowRect(Find(app), edges);
    int x = edges[0] + 24 + 8, width = 480, height = 420, y = edges[3] - 24 - 8 - height;
    var bitmap = new Bitmap(width, height, PixelFormat.Format32bppRgb);
    var pixels = new int[width * height];
    var clock = new Stopwatch();
    var found = new List<string>();
    double pressed = -1, gone = 0, since = -1, first = -1, last = -1; long before = 0; int looks = 0; bool was = false; int tops = -1;
    clock.Start();
    while (clock.Elapsed.TotalMilliseconds < length + 60) {
      if (pressed < 0 && clock.Elapsed.TotalMilliseconds > 60) {
        pressed = clock.Elapsed.TotalMilliseconds;
        if (alt) Key(0x12, false);
        Key(key, false); Key(key, true);
        if (alt) Key(0x12, true);
      }
      using (var on = Graphics.FromImage(bitmap)) {
        IntPtr to = on.GetHdc(), screen = GetDC(IntPtr.Zero);
        BitBlt(to, 0, 0, width, height, screen, x, y, 0x00CC0020);
        ReleaseDC(IntPtr.Zero, screen);
        on.ReleaseHdc(to);
      }
      double now = clock.Elapsed.TotalMilliseconds - pressed;
      var data = bitmap.LockBits(new Rectangle(0, 0, width, height), ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
      Marshal.Copy(data.Scan0, pixels, 0, pixels.Length);
      bitmap.UnlockBits(data);
      // The bottom of the box always shows, and its own colour is most of it. Its top is where that colour begins.
      int own = 0, counted = 0;
      for (int row = height - 60; row < height; row += 3) for (int col = 0; col < width; col += 5) { counted++; if (IsPanel(pixels[row * width + col])) own++; }
      bool there = own * 2 > counted;
      int top = -1;
      if (there) { top = height; for (int row = height - 1; row >= 0 && row > top - 6; row--) if (IsPanel(pixels[row * width + 10])) top = row; }
      long hash = there ? 17 : 0;
      if (there) for (int row = top; row < height; row++) for (int col = 0; col < width; col += 2) hash = hash * 31 + pixels[row * width + col];
      looks++;
      if (pressed >= 0 && looks > 1 && hash != before) {
        if (first < 0) first = now;
        last = now;
        if (found.Count < 40) found.Add((there ? "shows" + (height - top) : "GONE") + "@" + now.ToString("0"));
      }
      if (pressed >= 0 && was && !there) since = now;
      if (there && !was && since >= 0) { gone += now - since; since = -1; }
      before = hash; was = there; tops = top;
    }
    if (picture != "") bitmap.Save(picture);
    return what.PadRight(34) + " first " + first.ToString("0").PadLeft(5) + "  settled " + last.ToString("0").PadLeft(5) + "  gone " + gone.ToString("0").PadLeft(5) + "  looks " + looks + "  | " + string.Join(" ", found);
  }
}
"@
$app = "Game"
function Press($what, $key, $alt = $false, $length = 1500) {
  $name = if ($Pictures) { "$Pictures\$(($script:n++).ToString('00')).png" } else { "" }
  Write-Output ([Watch]::Press($app, $what, $key, $alt, $length, $name))
}
$script:n = 0
[Watch]::Front($app); Start-Sleep -Seconds 4
Write-Output "In front: $([Watch]::FrontTitle())"
Press "Alt+A, the first time" 0x41 $true 3000
Write-Output "In front: $([Watch]::FrontTitle())"
foreach ($round in 1..2) {
  Press "right, to a tall step" 0x27
  Press "right, to a short one" 0x27
  Press "right, to a tall step" 0x27
  Press "left, to a short one" 0x25
  [Watch]::Front($app); Start-Sleep -Milliseconds 1200
  Press "Alt+A again, on a short one" 0x41 $true 2000
  Press "right, to a tall step" 0x27
  [Watch]::Front($app); Start-Sleep -Milliseconds 1200
  Press "Alt+A again, on a tall one" 0x41 $true 2000
  Press "Enter, to a short one" 0x0D
  Press "Enter, to a tall one" 0x0D
}
Press "Escape" 0x1B
[Watch]::Front($app); Start-Sleep -Milliseconds 1200
Press "Alt+A, opened again" 0x41 $true 2000
# To the steps with a note.
foreach ($at in 1..7) { Press "Enter" 0x0D }
