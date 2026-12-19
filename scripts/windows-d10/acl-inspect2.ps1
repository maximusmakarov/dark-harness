[Console]::OutputEncoding=[Text.Encoding]::UTF8
foreach($p in @('C:\','C:\Users','C:\Users\b8user\AppData\Local\Temp','C:\b8','C:\b8\d10')){
  try {
    $acl=Get-Acl -LiteralPath $p -ErrorAction Stop
    "== $p protected=$($acl.AreAccessRulesProtected)"
    ($acl.Sddl -split '\)' | Where-Object { $_ -match 'S-1-15-2-2' } | ForEach-Object { "  ..$_)" })
  } catch { "ERR $p $_" }
}
