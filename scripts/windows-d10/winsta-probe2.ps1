# D-10 probe 2: unnamed CreateWindowStationW with helper SDDL + actual station name.
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$code = @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class D10Probe2 {
  [DllImport("advapi32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern bool ConvertStringSecurityDescriptorToSecurityDescriptorW(string s, uint rev, out IntPtr sd, out uint size);
  [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr h);
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern IntPtr CreateWindowStationW(string name, uint flags, uint access, IntPtr sa);
  [DllImport("user32.dll", SetLastError=true)] static extern bool CloseWindowStation(IntPtr h);
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern bool GetUserObjectInformationW(IntPtr hObj, int nIndex, StringBuilder pvInfo, int nLength, out int lpnLengthNeeded);
  [StructLayout(LayoutKind.Sequential)] struct SECURITY_ATTRIBUTES { public uint nLength; public IntPtr lpSecurityDescriptor; public int bInheritHandle; }
  public static string TryUnnamed(string label, string sddl) {
    IntPtr sd = IntPtr.Zero; uint size; IntPtr saPtr = IntPtr.Zero;
    try {
      if (sddl != null) {
        if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, 1, out sd, out size))
          return label + ": ConvertSD FAIL err=" + Marshal.GetLastWin32Error();
        var sa = new SECURITY_ATTRIBUTES { nLength = (uint)Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES)), lpSecurityDescriptor = sd, bInheritHandle = 0 };
        saPtr = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES)));
        Marshal.StructureToPtr(sa, saPtr, false);
      }
      IntPtr h = CreateWindowStationW(null, 0, 0x37F, saPtr);
      int err = Marshal.GetLastWin32Error();
      if (h == IntPtr.Zero) return label + ": FAIL err=" + err;
      var sb = new StringBuilder(260); int n;
      bool ok = GetUserObjectInformationW(h, 2, sb, sb.Capacity * 2, out n);
      string name = ok ? sb.ToString() : "<name err=" + Marshal.GetLastWin32Error() + ">";
      CloseWindowStation(h);
      return label + ": OK name='" + name + "'";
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
    string sack = "D:P(A;;GA;;;" + user + ")(A;;GA;;;" + app + ")(A;;GA;;;SY)(A;;GA;;;BA)S:(ML;;NW;;;LW)";
    return "user_sid=" + user + "\n"
      + TryUnnamed("unnamed, no SD", null) + "\n"
      + TryUnnamed("unnamed, DACL only", dacl) + "\n"
      + TryUnnamed("unnamed, DACL+SACL(ML;LW) [helper SDDL]", full);
  }
}
'@
Add-Type -TypeDefinition $code
[DateTime]::UtcNow.ToString('o')
whoami
[D10Probe2]::Run()
