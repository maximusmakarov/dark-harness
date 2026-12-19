# D-10 diagnostic probe: reproduce the window-station creation the AppContainer
# helper performs (vendor/sandboxrs-windows PrivateDesktop::create) and isolate
# which part of the security descriptor a standard user cannot pass.
# Runs inside b8user's interactive session via the session agent.
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$code = @'
using System;
using System.Runtime.InteropServices;
public static class D10Probe {
  [DllImport("advapi32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern bool ConvertStringSecurityDescriptorToSecurityDescriptorW(string s, uint rev, out IntPtr sd, out uint size);
  [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr h);
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern IntPtr CreateWindowStationW(string name, uint flags, uint access, IntPtr sa);
  [DllImport("user32.dll", SetLastError=true)] static extern bool CloseWindowStation(IntPtr h);
  [StructLayout(LayoutKind.Sequential)] struct SECURITY_ATTRIBUTES { public uint nLength; public IntPtr lpSecurityDescriptor; public int bInheritHandle; }
  public static string Try(string label, string sddl, bool useSd) {
    IntPtr sd = IntPtr.Zero; uint size; IntPtr saPtr = IntPtr.Zero;
    try {
      if (useSd) {
        if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, 1, out sd, out size))
          return label + ": ConvertSD FAIL err=" + Marshal.GetLastWin32Error();
        var sa = new SECURITY_ATTRIBUTES { nLength = (uint)Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES)), lpSecurityDescriptor = sd, bInheritHandle = 0 };
        saPtr = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES)));
        Marshal.StructureToPtr(sa, saPtr, false);
      }
      string n = "dshr-probe-" + Guid.NewGuid().ToString("N").Substring(0, 10);
      IntPtr h = CreateWindowStationW(n, 0, 0x37F, saPtr);
      int err = Marshal.GetLastWin32Error();
      if (h != IntPtr.Zero) { CloseWindowStation(h); return label + ": OK"; }
      return label + ": FAIL err=" + err;
    } finally {
      if (saPtr != IntPtr.Zero) Marshal.FreeHGlobal(saPtr);
      if (sd != IntPtr.Zero) LocalFree(sd);
    }
  }
  public static string Run() {
    string user = System.Security.Principal.WindowsIdentity.GetCurrent().User.Value;
    string app = "S-1-15-2-1111111111-2222222222-3333333333-4444444444-5555555555-6666666666-7777777777";
    string full = "D:P(A;;GA;;;" + user + ")(A;;GA;;;" + app + ")(A;;GA;;;SY)(A;;GA;;;BA)S:(ML;;NW;;;LW)";
    string dacl = "D:P(A;;GA;;;" + user + ")(A;;GA;;;" + app + ")(A;;GA;;;SY)(A;;GA;;;BA)";
    string lowonly = "D:P(A;;GA;;;" + user + ")(A;;GA;;;" + app + ")(A;;GA;;;SY)(A;;GA;;;BA)S:(ML;;NW;;;LW)";
    return "user_sid=" + user + "\n"
      + Try("named, no SD", "", false) + "\n"
      + Try("named, DACL only (no SACL)", dacl, true) + "\n"
      + Try("named, DACL+SACL(ML;LW) [helper SDDL]", full, true);
  }
}
'@
Add-Type -TypeDefinition $code
[DateTime]::UtcNow.ToString('o')
whoami
[D10Probe]::Run()
