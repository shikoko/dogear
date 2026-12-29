# Only on this branch: what each thread with a window of these processes is up to.
param([Parameter(Mandatory)][string]$Ids)
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Threads {
  [StructLayout(LayoutKind.Sequential)] public struct Info {
    public int size; public uint flags; public IntPtr active, focus, capture, menu, move, caret; public int left, top, right, bottom;
  }
  delegate bool Each(IntPtr window, IntPtr nothing);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr nothing);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr window, Each each, IntPtr nothing);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
  [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint thread, ref Info info);
  [DllImport("user32.dll")] static extern bool IsHungAppWindow(IntPtr window);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int most);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int InternalGetWindowText(IntPtr window, StringBuilder text, int most);
  [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr window, uint message, IntPtr one, IntPtr two, uint how, uint wait, out IntPtr answer);
  [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
  static string Named(IntPtr window) {
    if (window == IntPtr.Zero) return "none";
    StringBuilder of = new StringBuilder(200), text = new StringBuilder(200);
    GetClassName(window, of, 200); InternalGetWindowText(window, text, 200);
    uint process; var thread = GetWindowThreadProcessId(window, out process);
    return window.ToInt64().ToString("x") + " " + of + " '" + text + "' of " + process + "/" + thread;
  }
  public static void Say(HashSet<uint> processes) {
    Console.WriteLine("in front: " + Named(GetForegroundWindow()));
    foreach (var key in new[] { 0x10, 0x11, 0x12, 0x41, 0x1B }) Console.WriteLine("key " + key.ToString("x") + ": " + GetAsyncKeyState(key).ToString("x"));
    var threads = new Dictionary<uint, uint>();
    Each see = null;
    see = (window, nothing) => {
      uint process; var thread = GetWindowThreadProcessId(window, out process);
      if (!processes.Contains(process)) return true;
      threads[thread] = process;
      IntPtr answer;
      var answers = SendMessageTimeout(window, 0, IntPtr.Zero, IntPtr.Zero, 2, 1000, out answer) != IntPtr.Zero;
      if (IsWindowVisible(window) || !answers) Console.WriteLine("window " + Named(window) + (answers ? "" : " DOESN'T ANSWER") + (IsHungAppWindow(window) ? " HUNG" : ""));
      return true;
    };
    EnumWindows((window, nothing) => { see(window, nothing); EnumChildWindows(window, see, nothing); return true; }, IntPtr.Zero);
    foreach (var one in threads) {
      var info = new Info(); info.size = Marshal.SizeOf(info);
      if (!GetGUIThreadInfo(one.Key, ref info)) continue;
      Console.WriteLine("thread " + one.Value + "/" + one.Key + ": flags " + info.flags.ToString("x") + ", active " + Named(info.active) + ", focus " + Named(info.focus) + ", capture " + Named(info.capture) + ", menu " + Named(info.menu) + ", move " + Named(info.move));
    }
  }
}
"@
$all = New-Object 'System.Collections.Generic.HashSet[uint32]'
$Ids -split "," | ForEach-Object { [void]$all.Add([uint32]$_) }
[Threads]::Say($all)
