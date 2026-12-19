[Console]::OutputEncoding=[Text.Encoding]::UTF8
$cv = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
[pscustomobject]@{ ProductName=$cv.ProductName; DisplayVersion=$cv.DisplayVersion; CurrentBuild=$cv.CurrentBuild; UBR=$cv.UBR; EditionID=$cv.EditionID; InstallationType=$cv.InstallationType; ProductId=$cv.ProductId } | ConvertTo-Json -Compress
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber,OSArchitecture | ConvertTo-Json -Compress
[DateTime]::UtcNow.ToString('o')
(Get-Process -Id $PID).SessionId
whoami
