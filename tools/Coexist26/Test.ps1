$ErrorActionPreference='Stop'
$t=Join-Path $env:TEMP ('BMfixture-'+[guid]::NewGuid().ToString('N'))
$m=Join-Path $t 'AppData\Local\darner\mods'
New-Item -ItemType Directory "$m\Kerosene" -Force | Out-Null
Set-Content "$m\Kerosene\wear_look.ini" 'lucia_on=0'
Set-Content "$m\Kerosene\restore_point.ini" 'repair_auto=1'
Set-Content "$m\Kerosene\settings.ini" 'remember_options=1'
Set-Content "$m\ViceHook.dll" 'old'
Set-Content "$m\protagonist-swap.dll" 'body'
Copy-Item "$PSScriptRoot\Kerosene-0.14.2-victory-darner.zip" $t
$script=(Get-Content "$PSScriptRoot\Coexist.ps1" -Raw).Replace('$env:USERPROFILE','$PSScriptRoot').Replace('04AF576632F46B8BF00313E077DF9554799886E1E3B0014E2B7B402E3FBAAC45',(Get-FileHash "$m\protagonist-swap.dll").Hash)
if(!$script.Contains('$mods=Join-Path $PSScriptRoot ')){throw 'Fixture isolation failed'}
Set-Content "$t\run.ps1" $script -Encoding ascii
function Invoke-WebRequest {throw 'Fixture network disabled'}
function Get-FixtureHashes { (Get-ChildItem $m -Recurse -File | Sort-Object FullName | Get-FileHash).Hash -join ',' }
$before=Get-FixtureHashes
& "$t\run.ps1"
if(!(Test-Path "$m\Kerosene.asi") -or !(Select-String -Path "$m\Kerosene\settings.ini" -Pattern '^remember\.wardrobe\.Keep Changes in Save=0$')){throw 'bad install'}
foreach($setting in 'repair_auto=0','hold_saves_model=1'){
 if((Get-Content "$m\Kerosene\restore_point.ini") -notcontains $setting){throw "Missing $setting"}
}
& "$t\run.ps1" -Restore
if($before -ne (Get-FixtureHashes)){throw 'restore mismatch'}
Add-Content "$t\Kerosene-0.14.2-victory-darner.zip" "corrupt"
try {& "$t\run.ps1";throw "not blocked"}catch{if($_.Exception.Message -ne 'Release digest mismatch'){throw}}
if($before -ne (Get-FixtureHashes)){throw 'bad archive modified mods'}
'PASS'
