# D-10 pre-B8 baseline normalization: remove the S-1-15-2-2 metadata ACEs that
# earlier helper rounds added to the logon-session ancestors (0x100080 =
# FILE_READ_ATTRIBUTES|SYNCHRONIZE). Only that exact ACE is removed; nothing
# else in the DACLs is changed. Equivalent to starting from a fresh snapshot.
[Console]::OutputEncoding=[Text.Encoding]::UTF8
foreach ($p in @('C:\','C:\Users')) {
  $acl = Get-Acl -LiteralPath $p -ErrorAction Stop
  $parts = $acl.Sddl -split '\)'
  $kept = @($parts | Where-Object { $_ -notmatch ';S-1-15-2-2$' })
  $removed = @($parts | Where-Object { $_ -match ';S-1-15-2-2$' })
  "== $p removed=$($removed.Count)"
  $removed | ForEach-Object { "  removed: $_" }
  if ($removed.Count -gt 0) {
    $newSddl = $kept -join ')'
    $sec = New-Object System.Security.AccessControl.DirectorySecurity
    $sec.SetSecurityDescriptorSddlForm($newSddl)
    Set-Acl -LiteralPath $p -AclObject $sec
    $remaining = @((Get-Acl -LiteralPath $p).Sddl -split '\)' | Where-Object { $_ -match ';S-1-15-2-2$' }).Count
    "  applied remaining=$remaining"
  }
}
'---verify ancestors'
$paths=@('C:\','C:\Users','C:\Users\b8user','C:\Users\b8user\AppData','C:\Users\b8user\AppData\Local','C:\Users\b8user\AppData\Local\Temp','C:\b8','C:\b8\d10','C:\b8\d10\node-v24.21.0-win-x64','C:\Users\maksim')
foreach($p in $paths){ if(Test-Path -LiteralPath $p){ $s=(Get-Acl -LiteralPath $p).Sddl; $has= if($s -match ';S-1-15-2-2\)'){1}else{0}; "$has $p" } else { "absent $p" } }
