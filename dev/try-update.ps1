# The open windows of some programs, as a person sees them, and a hand to press their buttons.
# try-update.ps1 list <programs>    every visible window of theirs, with its texts, buttons and boxes, as JSON
# try-update.ps1 press <window> <mouse|message|enter>   press a button: with the mouse, or without it
# try-update.ps1 fill <window> <text>
# try-update.ps1 close <programs>   what the cross in the corner does
param([string]$do, [string]$what, [string]$text)
Add-Type -TypeDefinition @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class W {
  public delegate bool Each(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each f, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h, Each f, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr h);
  [DllImport("user32.dll")] public static extern int GetDlgCtrlID(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint how);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, StringBuilder s, uint how, uint ms, out IntPtr r);
  [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "SendMessageTimeoutW")] static extern IntPtr SendText(IntPtr h, uint m, IntPtr w, string s, uint how, uint ms, out IntPtr r);
  [StructLayout(LayoutKind.Sequential)] public struct Box { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] public struct At { public int x, y; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out Box b);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(At p);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, uint x, uint y, uint d, IntPtr e);
  /// Clicks with the mouse, unless something else is in front.
  public static string Click(IntPtr h) {
    Box b; GetWindowRect(h, out b); var p = new At { x = Math.Min(b.l + 40, (b.l + b.r) / 2), y = (b.t + b.b) / 2 };
    var over = WindowFromPoint(p);
    if (GetAncestor(over, 2) != GetAncestor(h, 2)) return "something is in front of it: " + Class(over) + " " + Text(GetAncestor(over, 2));
    SetCursorPos(p.x, p.y); System.Threading.Thread.Sleep(200); mouse_event(2, 0, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(80); mouse_event(4, 0, 0, 0, IntPtr.Zero);
    return "clicked at " + p.x + ", " + p.y;
  }
  public static string Class(IntPtr h) { var s = new StringBuilder(200); GetClassName(h, s, 200); return s.ToString(); }
  public static string Text(IntPtr h) { var s = new StringBuilder(4000); IntPtr r; SendMessageTimeout(h, 0x000D, (IntPtr)4000, s, 2, 2000, out r); return s.ToString(); }
  public static bool Checked(IntPtr h) { IntPtr r; SendMessageTimeout(h, 0x00F0, IntPtr.Zero, null, 2, 2000, out r); return r == (IntPtr)1; }
  public static void Fill(IntPtr h, string t) { IntPtr r; SendText(h, 0x000C, IntPtr.Zero, t, 2, 5000, out r); }
  public static List<IntPtr> Top() { var l = new List<IntPtr>(); EnumWindows((h, p) => { l.Add(h); return true; }, IntPtr.Zero); return l; }
  public static List<IntPtr> In(IntPtr w) { var l = new List<IntPtr>(); EnumChildWindows(w, (h, p) => { l.Add(h); return true; }, IntPtr.Zero); return l; }
}
'@
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
function Tops {
  foreach ($h in [W]::Top()) {
    if (-not [W]::IsWindowVisible($h)) { continue }
    $id = [uint32]0
    [void][W]::GetWindowThreadProcessId($h, [ref]$id)
    $p = Get-Process -Id $id -ErrorAction SilentlyContinue
    if ($p -and $p.ProcessName -match $what) { [pscustomobject]@{ h = $h; by = $p.ProcessName } }
  }
}
switch ($do) {
  'list' {
    $all = @(Tops | ForEach-Object {
      $in = @([W]::In($_.h) | Where-Object { [W]::IsWindowVisible($_) } | ForEach-Object {
        $kind = [W]::Class($_)
        @{ h = [int64]$_; id = [W]::GetDlgCtrlID($_); kind = $kind; text = [W]::Text($_); on = [W]::IsWindowEnabled($_); checked = ($kind -eq 'Button' -and [W]::Checked($_)) }
      })
      @{ h = [int64]$_.h; by = $_.by; kind = [W]::Class($_.h); title = [W]::Text($_.h); on = [W]::IsWindowEnabled($_.h); in = $in }
    })
    ConvertTo-Json -Compress -Depth 5 -InputObject $all
  }
  'press' {
    $h = [IntPtr][int64]$what
    [void][W]::SetForegroundWindow([W]::GetAncestor($h, 2))
    Start-Sleep -Milliseconds 300
    if ($text -eq 'mouse') { [W]::Click($h) }
    elseif ($text -eq 'enter') { Add-Type -AssemblyName System.Windows.Forms; [Windows.Forms.SendKeys]::SendWait('{ENTER}'); 'pressed Enter' }
    else { [void][W]::PostMessage($h, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero); 'sent it a click' }
  }
  'fill' { [W]::Fill([IntPtr][int64]$what, $text) }
  # Only the window with a name. Tao has one more, without one, that nobody sees and that its event loop needs.
  'close' { Tops | Where-Object { [W]::Text($_.h) } | ForEach-Object { [void][W]::PostMessage($_.h, 0x0112, [IntPtr]0xF060, [IntPtr]::Zero) } }
}
