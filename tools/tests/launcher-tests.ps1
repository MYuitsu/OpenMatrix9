param([string]$OutputRoot='H:/FreeCAD-src/build/lamynus-launcher-tests')
$ErrorActionPreference='Stop'
$source=Join-Path $PSScriptRoot '../../launcher/Start-Lamynus.ps1'
if(-not (Test-Path -LiteralPath $source)){throw 'RED: approved installer/launcher has not been implemented'}
. $source
$run=Join-Path $OutputRoot ([guid]::NewGuid().ToString('N'));[IO.Directory]::CreateDirectory($run)|Out-Null
$bundle=Join-Path $run 'bundle';$lamynusUserRoot=Join-Path $run 'profile'
[IO.Directory]::CreateDirectory((Join-Path $bundle 'Lamynus/bin'))|Out-Null
$payload=Join-Path $bundle 'Lamynus'
[IO.File]::WriteAllText((Join-Path $payload 'InitGui.py'),'test bootstrap')
[IO.File]::WriteAllText((Join-Path $payload 'bin/LamynusGui.pyd'),'test native version 1')
[IO.File]::WriteAllText((Join-Path $payload 'bin/LamynusThreeDmImportWorker.exe'),'test worker')
[IO.File]::WriteAllText((Join-Path $payload 'bin/obsolete-helper.dll'),'test removed helper')
function Write-Manifest {
 $files=@(Get-ChildItem -LiteralPath $payload -File -Recurse|ForEach-Object{[ordered]@{path=$_.FullName.Substring($payload.Length+1).Replace('\','/');sha256=Get-LamynusHash $_.FullName}})
 [ordered]@{version='0.0.2';freecad='1.1.4';files=$files}|ConvertTo-Json -Depth 5|Set-Content -LiteralPath (Join-Path $bundle 'launcher-manifest.json') -Encoding UTF8
}
$script:checks=@()
function Check($name,$value){$script:checks+=@{name=$name;passed=[bool]$value};if(-not $value){throw $name}}
function Refuses($name,[scriptblock]$operation){$failed=$false;try{&$operation|Out-Null}catch{$failed=$true};Check $name $failed}
Write-Manifest
$future=Get-Content -LiteralPath (Join-Path $bundle 'launcher-manifest.json') -Raw|ConvertFrom-Json
$future.version='0.0.3'
$future|ConvertTo-Json -Depth 5|Set-Content -LiteralPath (Join-Path $bundle 'launcher-manifest.json') -Encoding UTF8
Check 'new release manifest is accepted for a matching supported host' ((Read-LamynusManifest (Join-Path $bundle 'launcher-manifest.json')).version -eq '0.0.3')
Write-Manifest
Check 'different host without this module does not block installation' (-not (Test-LamynusHostProcess ([pscustomobject]@{Path='H:\dev\FreeCAD.exe';Modules=@()}) 'C:\stock\FreeCAD.exe' 'C:\profile\LamynusGui.pyd'))
Check 'target host process blocks update' (Test-LamynusHostProcess ([pscustomobject]@{Path='C:\stock\FreeCAD.exe';Modules=@()}) 'C:\stock\FreeCAD.exe')
function Get-LamynusRunningFreeCAD {return @(123)}
$first=Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot
Check 'first run installs a complete bundle' ($first.updated -and (Test-Path (Join-Path $first.destination 'bin/LamynusThreeDmImportWorker.exe')))
Check 'new isolated installation is allowed while another host is open' $first.updated
function Get-LamynusRunningFreeCAD {return @()}
$config=Join-Path $lamynusUserRoot 'v1-1/user.cfg';[IO.File]::WriteAllText($config,'user settings must remain')
$second=Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot
Check 'unchanged bundle avoids copy and backup' (-not $second.updated -and -not $second.backup)
[IO.File]::WriteAllText((Join-Path $payload 'bin/LamynusGui.pyd'),'test native version 2');Write-Manifest
$third=Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot
Check 'update installs new native and preserves prior module' ($third.updated -and [IO.File]::ReadAllText((Join-Path $third.backup 'bin/LamynusGui.pyd')) -eq 'test native version 1')
Check 'user settings survive installation and update' ([IO.File]::ReadAllText($config) -eq 'user settings must remain')
$before=Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')
$metadata=Read-LamynusManifest (Join-Path $bundle 'launcher-manifest.json');$metadata|Add-Member launcher_revision 2
$metadata|ConvertTo-Json -Depth 5|Set-Content (Join-Path $bundle 'launcher-manifest.json') -Encoding UTF8
function Get-LamynusRunningFreeCAD {return @(123)}
$metadataOnly=Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot
Check 'launcher-only update does not replace loaded native module' (-not $metadataOnly.updated -and -not $metadataOnly.backup)
Check 'launcher metadata change preserves installed native hash' ((Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')) -eq $before)
function Get-LamynusRunningFreeCAD {return @()}
[IO.File]::Delete((Join-Path $payload 'bin/obsolete-helper.dll'));Write-Manifest
function Get-LamynusRunningFreeCAD {return @(123)}
Refuses 'removed bundled helper is a real payload update and respects host guard' {Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot}
Check 'host refusal retains previous helper and native' ([IO.File]::Exists((Join-Path $third.destination 'bin/obsolete-helper.dll')) -and (Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')) -eq $before)
function Get-LamynusRunningFreeCAD {return @()}
$removed=Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot
Check 'complete payload replacement removes obsolete bundled helper' ($removed.updated -and -not [IO.File]::Exists((Join-Path $third.destination 'bin/obsolete-helper.dll')))
[IO.File]::WriteAllText((Join-Path $payload 'bin/LamynusGui.pyd'),'truncated invalid bytes')
Refuses 'corrupt bundle is rejected before destination mutation' {Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot}
Check 'corrupt source leaves installed native intact' ((Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')) -eq $before)
Write-Manifest
Refuses 'failed promotion rolls back complete previous module' {Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot -BeforePromote {throw 'injected failure'}}
Check 'rollback restores exact native and settings' (((Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')) -eq $before) -and [IO.File]::ReadAllText($config) -eq 'user settings must remain')
function Get-LamynusRunningFreeCAD {return @(123)}
Refuses 'update refuses while FreeCAD is open' {Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot}
Check 'running host rejection leaves installed module intact' ((Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')) -eq $before)
function Get-LamynusRunningFreeCAD {return @()}
function Get-LamynusHost {return 'C:\stock\FreeCAD.exe'}
$BundleRoot=$bundle;$UserHome=$lamynusUserRoot;$InstallOnly=$true;$NoShortcut=$true
Refuses 'entry rejects incomplete launcher bundle' {Start-Lamynus}
Check 'incomplete bootstrap cannot replace installed native' ((Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')) -eq $before)
$cache=Join-Path $lamynusUserRoot 'v1-1/Lamynus-launcher'
$bootstrap=@('Start-Lamynus.ps1','Start-Lamynus.cmd','Start-Lamynus.FCMacro','Lamynus.ico','README.md')
foreach($name in $bootstrap){[IO.File]::Copy((Join-Path (Split-Path $source) $name),(Join-Path $bundle $name))}
$manifest=Read-LamynusManifest (Join-Path $bundle 'launcher-manifest.json')
$manifest|Add-Member launcher_files @($bootstrap|ForEach-Object{@{path=$_;sha256=Get-LamynusHash (Join-Path $bundle $_)}})
$manifest|ConvertTo-Json -Depth 5|Set-Content (Join-Path $bundle 'launcher-manifest.json') -Encoding UTF8
foreach($name in ($bootstrap+@('launcher-manifest.json'))){[IO.File]::WriteAllText((Join-Path $cache $name),('old cache '+$name))}
$DesktopPath=Join-Path $run 'Desktop';[IO.Directory]::CreateDirectory($DesktopPath)|Out-Null
$shortcut=Join-Path $DesktopPath 'Lamynus.lnk';[IO.File]::WriteAllText($shortcut,'existing shortcut')
function Copy-LamynusCacheFile($Source,$Target){if($Target.EndsWith('Start-Lamynus.FCMacro')){throw 'injected cache write failure'};[IO.File]::Copy($Source,$Target,$true)}
Refuses 'cache promotion failure rejects complete entry update' {Start-Lamynus}
Check 'cache failure restores installed native and every old cache file' (((Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')) -eq $before) -and -not @($bootstrap+@('launcher-manifest.json')|Where-Object{[IO.File]::ReadAllText((Join-Path $cache $_)) -ne ('old cache '+$_)}).Count)
Check 'failed entry leaves existing shortcut unchanged' ([IO.File]::ReadAllText($shortcut) -eq 'existing shortcut')
function Copy-LamynusCacheFile($Source,$Target){[IO.File]::Copy($Source,$Target,$true)}
Start-Lamynus
Check 'complete entry updates plugin and persistent bootstrap together' ((Get-LamynusHash (Join-Path $third.destination 'bin/LamynusGui.pyd')) -eq (Get-LamynusHash (Join-Path $payload 'bin/LamynusGui.pyd')) -and (Get-LamynusHash (Join-Path $cache 'launcher-manifest.json')) -eq (Get-LamynusHash (Join-Path $bundle 'launcher-manifest.json')))
$bad=@{version='0.0.2';freecad='1.1.4';files=@(@{path='../escape';sha256=('0'*64)})}
$bad|ConvertTo-Json -Depth 5|Set-Content -LiteralPath (Join-Path $bundle 'launcher-manifest.json')
Refuses 'manifest path traversal is rejected' {Invoke-LamynusInstall -BundleRoot $bundle -UserHome $lamynusUserRoot}
Check 'backups and failed stages stay outside Mod' (-not @(Get-ChildItem (Join-Path $lamynusUserRoot 'v1-1/Mod') -Directory|Where-Object Name -ne 'Lamynus').Count)
@{ok=$true;checks=$script:checks}|ConvertTo-Json -Depth 5|Set-Content -LiteralPath (Join-Path $run 'results.json')
Write-Output "Launcher tests PASS: $($script:checks.Count); $run"
