[Console]::OutputEncoding=[Text.Encoding]::UTF8
foreach($p in @('C:\','C:\Users','C:\Users\b8user\AppData\Local\Temp','C:\b8','C:\b8\d10')){
  try {
    $acl=Get-Acl -LiteralPath $p -ErrorAction Stop
    "== $p protected=$($acl.AreAccessRulesProtected)"
    foreach($r in $acl.Access){
      $sid=''; try{$sid=$r.IdentityReference.Translate([Security.Principal.SecurityIdentifier]).Value}catch{}
      if($sid -eq 'S-1-15-2-2'){ "   S122: $($r.AccessControlType) $($r.FileSystemRights) inh=$($r.IsInherited) prop=$($r.InheritanceFlags)" }
      if($sid -like 'S-1-15-2-1-*'){ "   perrun: $($r.AccessControlType) $($r.FileSystemRights) inh=$($r.IsInherited)" }
    }
  } catch { "ERR $p $_" }
}
