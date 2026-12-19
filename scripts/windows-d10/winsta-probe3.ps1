# D-10 probe 3: concurrent unnamed stations + duplicate desktop names.
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$code = @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class D10Probe3 {
  [DllImport("advapi32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern bool ConvertStringSecurityDescriptorToSecurityDescriptorW(string s, uint rev, out IntPtr sd, out uint size);
  [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr h);
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern IntPtr CreateWindowStationW(string name, uint flags, uint access, IntPtr sa);
  [DllImport("user32.dll", SetLastError=true)] static extern bool CloseWindowStation(IntPtr h);
  [DllImport("user32.dll", SetLastError=true)] static extern IntPtr GetProcessWindowStation();
  [DllImport("user32.dll", SetLastError=true)] static extern bool SetProcessWindowStation(IntPtr h);
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern IntPtr CreateDesktopW(string name, IntPtr device, IntPtr devmode, uint flags, uint access, IntPtr sa);
  [DllImport("user32.dll", SetLastError=true)] static extern bool CloseDesktop(IntPtr h);
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  static extern bool GetUserObjectInformationW(IntPtr hObj, int nIndex, StringBuilder pvInfo, int nLength, out int lpnLengthNeeded);
  [StructLayout(LayoutKind.Sequential)] struct SECURITY_ATTRIBUTES { public uint nLength; public IntPtr lpSecurityDescriptor; public int bInheritHandle; }
  static IntPtr MakeSa(string sddl, out IntPtr sd, out IntPtr saPtr) {
    uint size; saPtr = IntPtr.Zero;
    if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, 1, out sd, out size)) throw new Exception("ConvertSD err " + Marshal.GetLastWin32Error());
    var sa = new SECURITY_ATTRIBUTES { nLength = (uint)Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES)), lpSecurityDescriptor = sd, bInheritHandle = 0 };
    saPtr = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES)));
    Marshal.StructureToPtr(sa, saPtr, false);
    return saPtr;
  }
  static string NameOf(IntPtr h) { var sb = new StringBuilder(260); int n; return GetUserObjectInformationW(h, 2, sb, sb.Capacity*2, out n) ? sb.ToString() : "<err " + Marshal.GetLastWin32Error() + ">"; }
  public static string Run() {
    string user = System.Security.Principal.WindowsIdentity.GetCurrent().User.Value;
    string app1 = "S-1-15-2-1111111111-2222222222-3333333333-4444444444-5555555555-6666666666-7777777777";
    string app2 = "S-1-15-2-7777777777-6666666666-5555555555-4444444444-3333333333-2222222222-1111111111";
    string sd1 = "D:P(A;;GA;;;" + user + ")(A;;GA;;;" + app1 + ")(A;;GA;;;SY)(A;;GA;;;BA)S:(ML;;NW;;;LW)";
    string sd2 = "D:P(A;;GA;;;" + user + ")(A;;GA;;;" + app2 + ")(A;;GA;;;SY)(A;;GA;;;BA)S:(ML;;NW;;;LW)";
    IntPtr sdA=IntPtr.Zero, saA=IntPtr.Zero, sdB=IntPtr.Zero, saB=IntPtr.Zero;
    IntPtr s1=IntPtr.Zero, s2=IntPtr.Zero, d1=IntPtr.Zero, d2=IntPtr.Zero, d3=IntPtr.Zero;
    var log = new StringBuilder();
    try {
      MakeSa(sd1, out sdA, out saA); MakeSa(sd2, out sdB, out saB);
      s1 = CreateWindowStationW(null, 0, 0x37F, saA); int e1 = Marshal.GetLastWin32Error();
      log.AppendLine("s1 err=" + e1 + " name=" + (s1==IntPtr.Zero ? "-" : NameOf(s1)));
      s2 = CreateWindowStationW(null, 0, 0x37F, saB); int e2 = Marshal.GetLastWin32Error();
      log.AppendLine("s2 (while s1 open) err=" + e2 + " name=" + (s2==IntPtr.Zero ? "-" : NameOf(s2)) + " same_handle=" + (s1==s2));
      IntPtr old = GetProcessWindowStation();
      SetProcessWindowStation(s1);
      d1 = CreateDesktopW("Default", IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero); int ed1 = Marshal.GetLastWin32Error();
      log.AppendLine("d1 Default err=" + ed1 + " ok=" + (d1!=IntPtr.Zero));
      d2 = CreateDesktopW("Default", IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero); int ed2 = Marshal.GetLastWin32Error();
      log.AppendLine("d2 Default again err=" + ed2 + " ok=" + (d2!=IntPtr.Zero));
      d3 = CreateDesktopW("dshr-probe-unique-1", IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero); int ed3 = Marshal.GetLastWin32Error();
      log.AppendLine("d3 unique err=" + ed3 + " ok=" + (d3!=IntPtr.Zero));
      SetProcessWindowStation(old);
      return log.ToString();
    } finally {
      if (d1 != IntPtr.Zero) CloseDesktop(d1);
      if (d2 != IntPtr.Zero) CloseDesktop(d2);
      if (d3 != IntPtr.Zero) CloseDesktop(d3);
      if (s1 != IntPtr.Zero) CloseWindowStation(s1);
      if (s2 != IntPtr.Zero) CloseWindowStation(s2);
      if (saA != IntPtr.Zero) Marshal.FreeHGlobal(saA);
      if (saB != IntPtr.Zero) Marshal.FreeHGlobal(saB);
      if (sdA != IntPtr.Zero) LocalFree(sdA);
      if (sdB != IntPtr.Zero) LocalFree(sdB);
    }
  }
}
'@
Add-Type -TypeDefinition $code
[DateTime]::UtcNow.ToString('o')
whoami
[D10Probe3]::Run()
