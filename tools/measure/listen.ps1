# Watches Dogear's small box while somebody uses it, and says how long each part of an answer takes. It presses nothing, keeps
# no picture and reads no words. Of the keys, it only looks at the box's own: Alt+A, Enter, the arrows, Escape and Backspace.
param([int]$Seconds = 120, [string]$Out = "$env:TEMP\dogear-listen.txt", [string]$Root = "$env:USERPROFILE\Dogear", [byte]$Shortcut = 0x41)
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
public static class Listen {
  delegate bool Each(IntPtr window, IntPtr nothing);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr nothing);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Each each, IntPtr nothing);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int most);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int most);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, int[] edges);
  [DllImport("user32.dll")] static extern int GetWindowRgnBox(IntPtr window, int[] edges);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
  [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr window, uint message, IntPtr a, IntPtr b, uint how, uint most, out IntPtr answer);
  [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr how);
  [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr window);
  [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr window, IntPtr dc);
  [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr to, int x, int y, int w, int h, IntPtr from, int fx, int fy, uint how);
  [DllImport("winmm.dll")] static extern uint timeBeginPeriod(uint ms);

  static readonly Stopwatch clock = Stopwatch.StartNew();
  static readonly List<string> said = new List<string>();
  static volatile bool over = false;
  static double Now() { return clock.Elapsed.TotalMilliseconds; }
  static void Say(double at, string what) { lock (said) said.Add(at.ToString("0.0").PadLeft(10) + "  " + what); }

  static IntPtr Find(string title, uint process) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((window, nothing) => {
      uint its; GetWindowThreadProcessId(window, out its);
      if (its != process) return true;
      var text = new StringBuilder(200);
      GetWindowText(window, text, 200);
      if (text.ToString() == title) found = window;
      return found == IntPtr.Zero;
    }, IntPtr.Zero);
    return found;
  }
  // Which thread doesn't answer: Dogear's own, or the one of its page.
  static void Answers(IntPtr window, string name) {
    while (!over) {
      double begun = Now(); IntPtr answer;
      IntPtr went = SendMessageTimeout(window, 0, IntPtr.Zero, IntPtr.Zero, 0, 5000, out answer);
      double took = Now() - begun;
      if (took > 25) Say(begun, "SLOW " + name + " didn't answer for " + took.ToString("0") + " ms" + (went == IntPtr.Zero ? " (gave up)" : ""));
      Thread.Sleep(8);
    }
  }
  static void Load(Dictionary<int, string> programs) {
    var before = new Dictionary<int, double>(); double at = Now();
    while (!over) {
      Thread.Sleep(200);
      double now = Now(); var line = new StringBuilder();
      foreach (var it in programs) {
        double used; try { used = Process.GetProcessById(it.Key).TotalProcessorTime.TotalMilliseconds; } catch { continue; }
        double was; if (before.TryGetValue(it.Key, out was)) { double share = (used - was) * 100 / (now - at); if (share >= 40) line.Append(" " + it.Value + " " + share.ToString("0") + "%"); }
        before[it.Key] = used;
      }
      if (line.Length > 0) Say(at, "busy" + line);
      at = now;
    }
  }
  public static void Run(uint process, int seconds, string root, int shortcut, string programs) {
    try { SetProcessDpiAwarenessContext(new IntPtr(-4)); } catch { }
    timeBeginPeriod(1);
    IntPtr note = Find("Dogear note", process), book = Find("Dogear", process), page = IntPtr.Zero;
    EnumChildWindows(note, (window, nothing) => { var name = new StringBuilder(200); GetClassName(window, name, 200); if (name.ToString().StartsWith("Chrome_WidgetWin")) page = window; return page == IntPtr.Zero; }, IntPtr.Zero);
    Say(Now(), "began. note window " + (note != IntPtr.Zero) + ", its page " + (page != IntPtr.Zero) + ", notebook open " + IsWindowVisible(book));
    var all = new Dictionary<int, string>();
    foreach (var it in programs.Split(new[] { ';' }, StringSplitOptions.RemoveEmptyEntries)) { var two = it.Split('='); all[int.Parse(two[0])] = two[1]; }
    new Thread(() => Answers(note, "Dogear")) { IsBackground = true }.Start();
    if (page != IntPtr.Zero) new Thread(() => Answers(page, "the page's window")) { IsBackground = true }.Start();
    new Thread(() => Load(all)) { IsBackground = true }.Start();
    var files = new FileSystemWatcher(root) { IncludeSubdirectories = true, InternalBufferSize = 65536, NotifyFilter = NotifyFilters.FileName | NotifyFilters.LastWrite };
    FileSystemEventHandler wrote = (from, it) => {
      double at = Now(); string path = it.Name.Replace('/', '\\');
      if (path.StartsWith(".live") || Directory.Exists(it.FullPath)) return;
      string kind = path.Contains("\\plans\\") ? "a plan's " + Path.GetExtension(path) : path.Contains("\\") ? "a note's " + Path.GetExtension(path) : path;
      Say(at, "file " + it.ChangeType.ToString().ToLower() + ": " + kind);
    };
    files.Created += wrote; files.Changed += wrote; files.Renamed += (from, it) => wrote(from, it);
    files.EnableRaisingEvents = true;
    int[] keys = { 0x0D, 0x25, 0x27, 0x1B, 0x08 }; string[] names = { "Enter", "left", "right", "Escape", "Backspace" };
    var down = new bool[keys.Length]; bool pressed = false, was = false, front = false; long before = 0; int tall = -1;
    int width = 0, height = 0; Bitmap bitmap = null; int[] pixels = null; double last = Now(), slowest = 0; long looks = 0;
    var edges = new int[4]; var part = new int[4];
    while (Now() < seconds * 1000.0) {
      double began = Now();
      bool alt = (GetAsyncKeyState(0x12) & 0x8000) != 0, key = (GetAsyncKeyState(shortcut) & 0x8000) != 0;
      if (alt && key && !pressed) Say(began, "KEY the shortcut");
      pressed = alt && key;
      bool shows = IsWindowVisible(note), has = GetForegroundWindow() == note;
      if (shows != was) Say(began, shows ? "window shows" : "window hides");
      if (has != front) Say(began, has ? "has the keyboard" : "hasn't the keyboard any more");
      front = has;
      for (int i = 0; i < keys.Length; i++) { bool now = shows && has && (GetAsyncKeyState(keys[i]) & 0x8000) != 0; if (now && !down[i]) Say(began, "KEY " + names[i]); down[i] = now; }
      if (shows) {
        GetWindowRect(note, edges);
        int w = Math.Max(16, edges[2] - edges[0] - 16), whole = edges[3] - edges[1];
        int cut = GetWindowRgnBox(note, part) == 0 ? whole : part[3] - part[1];
        if (cut != tall) { Say(began, "box is " + cut + " of " + whole + " tall"); tall = cut; }
        int h = Math.Max(16, cut - 16);
        if (bitmap == null || w != width || h != height) { if (bitmap != null) bitmap.Dispose(); width = w; height = h; bitmap = new Bitmap(w, h, PixelFormat.Format32bppRgb); pixels = new int[w * h]; }
        double shot = Now();
        using (var on = Graphics.FromImage(bitmap)) {
          IntPtr to = on.GetHdc(), screen = GetDC(IntPtr.Zero);
          BitBlt(to, 0, 0, width, height, screen, edges[0] + 8, edges[3] - 8 - height, 0x00CC0020);
          ReleaseDC(IntPtr.Zero, screen); on.ReleaseHdc(to);
        }
        slowest = Math.Max(slowest, Now() - shot);
        var data = bitmap.LockBits(new Rectangle(0, 0, width, height), ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
        Marshal.Copy(data.Scan0, pixels, 0, pixels.Length); bitmap.UnlockBits(data);
        // The app behind shows through the box's folded corner, so that's left out.
        long hash = 17; int own = 0, counted = 0;
        for (int i = 0; i < pixels.Length; i += 7) { if (i / width < 64 && i % width > width - 64) continue; int c = pixels[i]; hash = hash * 31 + c; counted++; if (Math.Abs(((c >> 16) & 255) - 0x12) < 6 && Math.Abs(((c >> 8) & 255) - 0x15) < 6 && Math.Abs((c & 255) - 0x1c) < 6) own++; }
        if (hash != before) { Say(Now(), "pixels changed, " + (own * 100 / counted) + "% the box's own colour"); before = hash; }
        looks++;
      } else { before = 0; }
      was = shows;
      double took = Now() - began; if (took > 60) Say(began, "this script itself took " + took.ToString("0") + " ms for one look");
      Thread.Sleep(shows ? 4 : 2);
    }
    over = true; Thread.Sleep(300);
    Say(Now(), "done. " + looks + " looks at the box, the slowest picture took " + slowest.ToString("0") + " ms");
  }
  public static string[] All() { lock (said) { var all = said.ToArray(); Array.Sort(all, StringComparer.Ordinal); return all; } }
}
"@
$dogear = Get-CimInstance Win32_Process -Filter "Name='dogear.exe'" | Where-Object { $_.CommandLine -notmatch '\smcp\b' } | Select-Object -First 1
if (-not $dogear) { throw "Dogear isn't running." }
$every = Get-CimInstance Win32_Process
$names = @("$($dogear.ProcessId)=dogear")
$its = @($dogear.ProcessId)
do { $more = $every | Where-Object { $_.ParentProcessId -in $its -and $_.ProcessId -notin $its -and $_.Name -eq 'msedgewebview2.exe' }; $its += @($more.ProcessId) } while ($more)
$every | Where-Object { $_.ProcessId -in $its -and $_.Name -eq 'msedgewebview2.exe' } | ForEach-Object {
  $kind = if ($_.CommandLine -match '--type=([\w-]+)') { $Matches[1] } else { 'browser' }
  $names += "$($_.ProcessId)=$kind-$($_.ProcessId)"
}
$every | Where-Object { $_.Name -in 'dwm.exe', 'UnrealEditor.exe', 'MsMpEng.exe' } | ForEach-Object { $names += "$($_.ProcessId)=$($_.Name)" }
[Listen]::Run([uint32]$dogear.ProcessId, $Seconds, $Root, $Shortcut, ($names -join ';'))
[Listen]::All() | Set-Content -Encoding UTF8 $Out
Write-Output "Written to $Out"
