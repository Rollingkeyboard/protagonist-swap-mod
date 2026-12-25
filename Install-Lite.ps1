param([switch]$Apply,[switch]$Rollback)
$ErrorActionPreference='Stop'
if($Apply -and $Rollback){throw 'Choose one action'}
if(($Apply -or $Rollback) -and (Get-Process -Name darner -ErrorAction SilentlyContinue)){throw 'Exit Darner first'}
$root=Join-Path $env:LOCALAPPDATA 'darner\mods'
$dll=Join-Path $root 'protagonist-swap.dll'
$bak="$dll.before-lite2.bak"
$src=Join-Path $PSScriptRoot 'protagonist-swap.dll'
$old='3c22a35a7f5ec1aa9cf485d57494033f777668fe3bbc0c041136008e88ee60a5'
$new=(Get-Content "$src.sha256" -Raw).Trim()
function Confirm-File($path,$expected){
 if((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $expected){throw "Unexpected version: $path"}
}
$vicki=Join-Path $root 'vicki-voice.pack'
$voiceSrc=Join-Path $PSScriptRoot 'vicki-voice.pack'
$voiceHash='0f6a6bd5c85db7aae0c88dc4d403f85e1da4f607a14eeca34c281a8188473506'
if(!$Rollback){
 Confirm-File (Join-Path $root 'mandy-voice.pack') 'F35B1858719DDBD5D811FC9C5E4A6AB9751A04EC88A5C8E847FC3DD17C23B473'
 Confirm-File (Join-Path $root 'vicki-fx.pack') 'C7F18EC0B0CA00458F4918412D27698FD0754AB8FD6ACA2B12D709E58EAE5BAC'
 if(Test-Path (Join-Path $root 'BodyMix\voices\vicki.pack')){throw 'Conflicting nested pack'}
 Confirm-File $voiceSrc $voiceHash
 if(Test-Path -LiteralPath $vicki){throw 'Existing vicki-voice.pack, refusing to overwrite'}
}else{
 Confirm-File $vicki $voiceHash
}
$addons=@{
 'vicki-fx.pack'='C7F18EC0B0CA00458F4918412D27698FD0754AB8FD6ACA2B12D709E58EAE5BAC'
 'BodyMixPickup.asi'='9356F8FBFE7F67192EEB7B92A8EF448A611CC3951BD8CECA5D5261FFA559C32A'
 'BodyMixStory.asi'='888222289255117CF4E1787D1D14FC9C811AEE2B9582A05EA4271469B17CA1BB'
}
$changes=@{}
foreach($name in $addons.Keys){
 $active=Join-Path $root $name
 $disabled="$active.lite2.bak"
 if($Rollback){$from=$disabled;$to=$active}else{$from=$active;$to=$disabled}
 if(Test-Path -LiteralPath $to){throw "Conflict: $to"}
 if(Test-Path -LiteralPath $from){Confirm-File $from $addons[$name];$changes[$from]=$to}
}
if($Rollback){
 Confirm-File $dll $new
 Confirm-File $bak $old
 $replace=$bak
 $save="$dll.$([guid]::NewGuid()).bak"
}else{
 Confirm-File $dll $old
 Confirm-File $src $new
 Confirm-File (Join-Path $root 'ViceHook.dll') '46392D8109BB86EBF2135725B2AD0A5AEFC13C855D362841B74A8F68CBEB6DB0'
 if(Test-Path -LiteralPath $bak){throw 'Backup already exists'}
 if(!$Apply){"Preflight OK: $root";return}
 $replace="$dll.$([guid]::NewGuid()).tmp"
 $save=$bak
 [IO.File]::Copy($src,$replace)
 Confirm-File $replace $new
}
if($Rollback){
 $changes[$vicki]="$vicki.$([guid]::NewGuid()).bak"
}else{
 $voiceTmp="$vicki.$([guid]::NewGuid()).tmp"
 [IO.File]::Copy($voiceSrc,$voiceTmp)
 Confirm-File $voiceTmp $voiceHash
 $changes[$voiceTmp]=$vicki
}
$moved=@()
try{
 foreach($from in $changes.Keys){[IO.File]::Move($from,$changes[$from]);$moved+=$from}
 [IO.File]::Replace($replace,$dll,$save)
}catch{
 foreach($from in $moved){[IO.File]::Move($changes[$from],$from)}
 throw
}
if($Rollback){Confirm-File $dll $old;'Restored previous build'}else{Confirm-File $dll $new;'Installed BodyMix Lite 2'}
