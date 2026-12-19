# Remove the S-1-15-2-2 metadata ACE (0x100080) from the ancestors the strict
# B8 test inspects (added by earlier helper runs). Only that ACE is removed.
[Console]::OutputEncoding=[Text.Encoding]::UTF8
$targets=@('C:\Users\b8user','C:\Users\b8user\AppData','C:\Users\b8user\AppData\Local','C:\Users\b8user\AppData\Local\Temp','C:\b8','C:\b8\d10')
foreach ($p in $targets) {
  if (-not (Test-Path -LiteralPath $p)) { "absent $p"; continue }
  $acl = Get-Acl -LiteralPath $p -ErrorAction Stop
  $parts = $acl.Sddl -split '\)'
  $removed = @($parts | Where-Object { $_ -match ';S-1-15-2-2$' })
  if ($removed.Count -gt 0) {
    $kept = @($parts | Where-Object { $_ -notmatch ';S-1-15-2-2$' })
    $sec = New-Object System.Security.AccessControl.DirectorySecurity
    $sec.SetSecurityDescriptorSddlForm(($kept -join ')'))
    Set-Acl -LiteralPath $p -AclObject $sec
  }
  $left = @((Get-Acl -LiteralPath $p).Sddl -split '\)' | Where-Object { $_ -match ';S-1-15-2-2$' }).Count
  "cleaned $p removed=$($removed.Count) remaining=$left"
}
'---verify ancestors'
$paths=@('C:\','C:\Users','C:\Users\b8user','C:\Users\b8user\AppData','C:\Users\b8user\AppData\Local','C:\Users\b8user\AppData\Local\Temp','C:\b8','C:\b8\d10','C:\b8\d10\node-v24.21.0-win-x64','C:\Users\maksim')
foreach($p in $paths){ if(Test-Path -LiteralPath $p){ $s=(Get-Acl -LiteralPath $p).Sddl; $has= if($s -match ';S-1-15-2-2\)'){1}else{0}; "$has $p" } else { "absent $p" } }
