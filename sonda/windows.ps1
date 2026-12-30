$PSNativeCommandUseErrorActionPreference=$false; $ErrorActionPreference='Continue'
function Libero { '{0:N0} MB liberi' -f ((Get-PSDrive C).Free/1MB) }
(Get-CimInstance Win32_OperatingSystem).Caption + ' ' + [Environment]::OSVersion.Version
"amministratore: " + ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators')
"=== guida di DISM"; dism /English /Online /Cleanup-Image /?
"=== quanto pesa"; $t=Get-Date; dism /English /Online /Cleanup-Image /AnalyzeComponentStore; "[esito $LASTEXITCODE, $([int]((Get-Date)-$t).TotalSeconds) s]"
"=== senza amministratore"; runas /trustlevel:0x20000 "cmd /c dism /English /Online /Cleanup-Image /AnalyzeComponentStore > %PUBLIC%\u.txt 2>&1 & echo esito !errorlevel! >> %PUBLIC%\u.txt"; Start-Sleep 15; Get-Content "$env:PUBLIC\u.txt"
"=== altri strumenti"; Get-Command cleanmgr,powercfg,vssadmin,dism,Delete-DeliveryOptimizationCache,Get-DeliveryOptimizationStatus,SystemPropertiesProtection -ErrorAction SilentlyContinue | Format-Table Name,Source,CommandType -AutoSize
Get-Help Delete-DeliveryOptimizationCache | Out-String | Select-Object -First 1
"=== ibernazione"; powercfg /a; powercfg /? | Select-String -Pattern hibern -Context 0,2; Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Power' | Select-Object Hibernate*,HiberFile* | Format-List
powercfg /hibernate /?
Get-Item C:\hiberfil.sys -Force -ErrorAction SilentlyContinue
"=== punti di ripristino"; vssadmin list shadowstorage
"=== cartelle"; foreach($d in 'C:\Windows\SoftwareDistribution\Download','C:\Windows\SoftwareDistribution\DeliveryOptimization','C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache','C:\Windows.old','C:\$WINDOWS.~BT'){ if(Test-Path $d){ "$d  $([int]((Get-ChildItem $d -Recurse -Force -File -EA 0|Measure-Object Length -Sum).Sum/1MB)) MB" } else { "$d  non c'e" } }
"=== pulizia, come processo a parte con richiesta di amministratore"; Libero; $t=Get-Date
$p=Start-Process "$env:windir\System32\Dism.exe" '/Online /Cleanup-Image /StartComponentCleanup /NoRestart /Quiet' -Verb RunAs -WindowStyle Hidden -PassThru
if($p.WaitForExit(25*60*1000)){ "[esito $($p.ExitCode), $([int]((Get-Date)-$t).TotalSeconds) s]" } else { "non finito in 25 minuti" }
Libero
dism /English /Online /Cleanup-Image /AnalyzeComponentStore
exit 0
