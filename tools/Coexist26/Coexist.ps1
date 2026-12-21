[CmdletBinding()]
param([switch]$Restore,[switch]$Check,[switch]$PrepareOnly)
$ErrorActionPreference='Stop'
$mods=Join-Path $env:USERPROFILE 'AppData\Local\darner\mods'
$root=Join-Path $PSScriptRoot 'snapshots'
$body='04AF576632F46B8BF00313E077DF9554799886E1E3B0014E2B7B402E3FBAAC45'
$names=@('Kerosene','ViceHook.dll','Kerosene.asi')
function Require-Closed {
 if(Get-Process -Name darner,game_scarlett_master -ErrorAction SilentlyContinue){throw 'Exit Darner before installation or rollback.'}
}
function Set-Option($file,$key,$value) {
 $raw=[IO.File]::ReadAllText($file)
 $pattern='(?im)^'+[regex]::Escape($key)+'[ \t]*=[^\r\n]*'
 if($raw -match $pattern){$raw=[regex]::Replace($raw,$pattern,"$key=$value")}
 else{$raw+="`r`n$key=$value`r`n"}
 [IO.File]::WriteAllText($file,$raw,[Text.UTF8Encoding]::new($false))
}
function Get-ReleaseTree {
 $archive=Join-Path $PSScriptRoot 'Kerosene-0.14.2-victory-darner.zip'
 # Digest of the Darner archive verified by the previous GitHub API download.
 $sha='795374E9C9D84B3A0470026432A3198B2F6694AD4A0E81983F935CD711BD38CF'
 if(!(Test-Path -LiteralPath $archive)){
  $meta=Invoke-RestMethod -Uri 'https://api.github.com/repos/ACDevkit/Kerosene/releases/tags/v0.14.2-alpha' -Headers @{'User-Agent'='BodyMix-Coexist'} -TimeoutSec 40
  $items=@($meta.assets | Where-Object {$_.name -match 'victory-darner\.zip$'})
  if($items.Count -ne 1 -or $items[0].digest -ne "sha256:$sha"){throw 'Release metadata mismatch'}
  Invoke-WebRequest -UseBasicParsing -Uri $items[0].browser_download_url -OutFile $archive -TimeoutSec 240
 }
 if((Get-FileHash -LiteralPath $archive).Hash -ne $sha){throw 'Release digest mismatch'}
 $unpacked=Join-Path $run 'release'
 Expand-Archive -LiteralPath $archive -DestinationPath $unpacked
 $choices=@(Get-ChildItem $unpacked -Filter Kerosene.asi -File -Recurse | Where-Object {Test-Path (Join-Path $_.DirectoryName 'ViceHook.dll')})
 if($choices.Count -gt 1){$choices=@($choices | Where-Object {$_.DirectoryName -match '\\darner(\\|$)'})}
 if($choices.Count -ne 1){throw 'Unexpected release layout'}
 return $choices[0].DirectoryName
}
function Test-Tree($folder){
 foreach($n in $names){
  $path=Join-Path $folder $n
  if(Test-Path -LiteralPath $path){
   if((Get-Item -Force -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint){throw "Link: $path"}
   if($n -eq 'Kerosene' -and (Get-ChildItem -LiteralPath $path -Force -Recurse -Attributes ReparsePoint)){throw 'Linked subfolder found'}
  }
 }
}
if($Check){
 foreach($name in 'Kerosene.asi','ViceHook.dll'){
  if(Test-Path "$mods\$name"){Write-Output "$name $((Get-Item -LiteralPath "$mods\$name").VersionInfo.ProductVersion)"}
  else{Write-Output "$name absent"}
 }
 Select-String -Path "$mods\Kerosene\restore_point.ini","$mods\Kerosene\settings.ini" -Pattern '^(repair_auto|hold_saves_model|remember\.wardrobe\.Keep Changes in Save)=' | ForEach-Object {$_.Line}
 $proc=Get-Process darner -ErrorAction SilentlyContinue | Select-Object -First 1
 if(!$proc){Write-Output 'Darner is not running. No live verification.';return}
 $log="$mods\ViceHook.log"
 if((Get-Item $log).LastWriteTime -lt $proc.StartTime){throw 'No current ViceHook log yet'}
 Select-String -Path $log -Pattern 'ViceHook 0\.|Kerosene|failsafe:|no .asi' | Select-Object -Last 14 | ForEach-Object {$_.Line}
 $lines=Get-Content "$mods\protagonist-swap.log"
 $start=$lines | Select-String -SimpleMatch "(pid $($proc.Id))" | Select-Object -Last 1
 if(!$start){throw 'No plugin log for this process yet'}
 $lines | Select-Object -Skip ($start.LineNumber-1) | Select-String 'BodyMix 2.6 Darner Fix|hooks placed|NOT placed|VirtualProtect failed|preset fallback|own model 3853' | Select-Object -Last 10
 return
}
Require-Closed
if((Get-Item $mods).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Mod directory changed to a link'}
Test-Tree $mods
if((Get-FileHash "$mods\protagonist-swap.dll").Hash -ne $body){throw 'Expected BodyMix 2.6'}
$run=Join-Path $root ([guid]::NewGuid().ToString('N'))
$stage=Join-Path $run 'stage'
$old=Join-Path $run 'original'
$marker=Join-Path $PSScriptRoot 'active.txt'
New-Item -ItemType Directory -Path $stage,$old | Out-Null
if($Restore){
 $id=(Get-Content $marker -Raw).Trim()
 if($id -notmatch '^[a-f0-9]{32}$'){throw 'Invalid backup id'}
 $backup=Join-Path (Join-Path $root $id) 'original'
 Test-Tree $backup
 if(!(Test-Path "$backup\ViceHook.dll") -or !(Test-Path "$backup\Kerosene\restore_point.ini")){throw 'Incomplete backup'}
 foreach($n in $names){if(Test-Path "$backup\$n"){Copy-Item -LiteralPath "$backup\$n" -Destination $stage -Recurse -Force}}
}else{
 if(Test-Path $marker){throw 'Already installed. Use -Check or -Restore.'}
 if(Test-Path "$mods\Kerosene.asi"){throw 'Kerosene already enabled, inspect first'}
 if(!(Test-Path "$mods\Kerosene\wear_look.ini")){throw 'Expected existing Kerosene profile'}
 if(Select-String -Path "$mods\Kerosene\wear_look.ini" -Pattern '^(lucia|jason)_(on|guard|record)=1'){throw 'Revert Wear Their Look first'}
 $src=Get-ReleaseTree
 Test-Tree $src
 if((Get-Item -LiteralPath "$src\Kerosene.asi").VersionInfo.ProductVersion -ne '0.14.2-alpha'){throw 'Unexpected Kerosene version'}
 if((Get-Item -LiteralPath "$src\ViceHook.dll").VersionInfo.ProductVersion -ne '0.28.1'){throw 'Unexpected ViceHook version'}
 Copy-Item -LiteralPath "$mods\Kerosene" -Destination $stage -Recurse -Force
 Get-ChildItem "$src\Kerosene" -Force | Where-Object {$_.Name -notin @('settings.ini','restore_point.ini','wear_look.ini','outfits.ini','state.ini')} | Copy-Item -Destination "$stage\Kerosene" -Recurse -Force
 foreach($n in $names[1..2]){Copy-Item -LiteralPath "$src\$n" -Destination $stage}
 # Avoid carrying stale runtime metadata from 0.14.1.
 [IO.File]::WriteAllText("$stage\Kerosene\version.txt",'0.14.2-alpha',[Text.Encoding]::ASCII)
 Set-Option "$stage\Kerosene\restore_point.ini" 'repair_auto' 0
 Set-Option "$stage\Kerosene\restore_point.ini" 'hold_saves_model' 1
 Set-Option "$stage\Kerosene\settings.ini" 'remember.wardrobe.Keep Changes in Save' 0
}
if($PrepareOnly){Write-Output "Staged at $stage";return}
Require-Closed
$done=@()
try{
 foreach($n in $names){
  if(Test-Path "$mods\$n"){Move-Item -LiteralPath "$mods\$n" -Destination $old}
  $done+=$n
  if(Test-Path "$stage\$n"){Move-Item -LiteralPath "$stage\$n" -Destination $mods}
 }
 if($Restore){Move-Item -LiteralPath $marker -Destination $run}
 else{[IO.File]::WriteAllText($marker,(Split-Path $run -Leaf))}
}catch{
 [array]::Reverse($done)
 foreach($n in $done){
  if(Test-Path "$mods\$n"){Move-Item -LiteralPath "$mods\$n" -Destination $stage}
  if(Test-Path "$old\$n"){Move-Item -LiteralPath "$old\$n" -Destination $mods}
 }
 throw
}
Write-Output "Done. Previous files retained at $old"
