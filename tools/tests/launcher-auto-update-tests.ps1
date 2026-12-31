param([string]$OutputRoot='H:/FreeCAD-src/build/lamynus-launcher-auto-update-tests')
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot '../../launcher/Start-Lamynus.ps1')
$realShowUpdate=(Get-Command Show-LamynusUpdate).ScriptBlock
$run=Join-Path $OutputRoot ([guid]::NewGuid().ToString('N'))
$cache=Join-Path $run 'profile/v1-1/Lamynus-launcher'
[IO.Directory]::CreateDirectory($cache)|Out-Null
[IO.File]::Copy((Join-Path $PSScriptRoot '../../launcher/Start-Lamynus.ps1'),(Join-Path $cache 'Start-Lamynus.ps1'))
$script:checks=@()
function Check($name,$value){$script:checks+=@{name=$name;passed=[bool]$value};[IO.File]::AppendAllText((Join-Path $run 'checkpoints.log'),($name+' = '+[bool]$value+[Environment]::NewLine));if(-not $value){throw $name}}
function Refuses($name,[scriptblock]$operation){$failed=$false;try{&$operation|Out-Null}catch{$failed=$true};Check $name $failed}
$release=[pscustomobject]@{tag_name='v0.0.4';draft=$false;prerelease=$true;html_url='https://github.com/MYuitsu/Lamynus/releases/tag/v0.0.4';assets=@(
 [pscustomobject]@{name='Lamynus-0.0.4-SetupLauncher-Windows-x64.zip';browser_download_url='https://github.com/MYuitsu/Lamynus/releases/download/v0.0.4/Lamynus-0.0.4-SetupLauncher-Windows-x64.zip'},
 [pscustomobject]@{name='SHA256SUMS.txt';browser_download_url='https://github.com/MYuitsu/Lamynus/releases/download/v0.0.4/SHA256SUMS.txt'})}
$update=Find-LamynusUpdate @($release) '0.0.3' 1
Check 'startup candidate identifies its matching official checksum asset' ($update.checksum_url -ceq 'https://github.com/MYuitsu/Lamynus/releases/download/v0.0.4/SHA256SUMS.txt' -and $update.asset_name -ceq 'Lamynus-0.0.4-SetupLauncher-Windows-x64.zip')
$missing=$release.PSObject.Copy();$missing.assets=@($release.assets[0])
Check 'release without checksum cannot be installed automatically' ($null -eq (Find-LamynusUpdate @($missing) '0.0.3' 1))
$bundle=Join-Path $run 'fixture';$payload=Join-Path $bundle 'Lamynus/bin'
[IO.Directory]::CreateDirectory($payload)|Out-Null
[IO.File]::WriteAllText((Join-Path $bundle 'Lamynus/InitGui.py'),'fixture bootstrap')
[IO.File]::WriteAllText((Join-Path $payload 'LamynusGui.pyd'),'new native')
[IO.File]::WriteAllText((Join-Path $payload 'LamynusThreeDmImportWorker.exe'),'fixture worker')
$bootstrap=@('Start-Lamynus.ps1','Start-Lamynus.cmd','Start-Lamynus.FCMacro','Lamynus.ico','README.md')
foreach($name in $bootstrap){[IO.File]::Copy((Join-Path $PSScriptRoot ('../../launcher/'+$name)),(Join-Path $bundle $name))}
$manifest=@{version='0.0.4';launcher_revision=1;freecad='1.1.4';files=@(
 @{path='InitGui.py';sha256=Get-LamynusHash (Join-Path $bundle 'Lamynus/InitGui.py')},
 @{path='bin/LamynusGui.pyd';sha256=Get-LamynusHash (Join-Path $payload 'LamynusGui.pyd')},
 @{path='bin/LamynusThreeDmImportWorker.exe';sha256=Get-LamynusHash (Join-Path $payload 'LamynusThreeDmImportWorker.exe')});launcher_files=@($bootstrap|ForEach-Object{@{path=$_;sha256=Get-LamynusHash (Join-Path $bundle $_)}})}
$manifest|ConvertTo-Json -Depth 6|Set-Content (Join-Path $bundle 'launcher-manifest.json') -Encoding UTF8
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip=Join-Path $run $update.asset_name
[IO.Compression.ZipFile]::CreateFromDirectory($bundle,$zip)
$sum=Join-Path $run 'SHA256SUMS.txt';[IO.File]::WriteAllText($sum,((Get-LamynusHash $zip)+'  '+$update.asset_name+"`n"))
# Only the external GitHub transport is replaced: real ZIP, validation and installer run below.
function Save-LamynusReleaseAsset($Url,$Path,$Limit,$Progress){
 if($Url -ceq $update.download_url){[IO.File]::Copy($zip,$Path)}
 elseif($Url -ceq $update.checksum_url){[IO.File]::Copy($sum,$Path)}
 else{throw 'Unexpected download request'}
}
$prepared=Get-LamynusUpdateBundle $update $cache
Check 'downloaded ZIP is verified and extracted without browser or manual extraction' ([IO.File]::ReadAllText((Join-Path $prepared 'Lamynus/bin/LamynusGui.pyd')) -eq 'new native')
$originalSum=[IO.File]::ReadAllText($sum)
[IO.File]::WriteAllText($sum,(('0'*64)+'  '+$update.asset_name+"`n"))
Refuses 'wrong archive checksum rejects update' {Get-LamynusUpdateBundle $update $cache}
[IO.File]::WriteAllText($sum,$originalSum)
$wrongVersion=$update.PSObject.Copy();$wrongVersion.version='0.0.5'
Refuses 'selected release must match downloaded manifest' {Get-LamynusUpdateBundle $wrongVersion $cache}
$badZip=Join-Path $run 'traversal.zip'
$archive=[IO.Compression.ZipFile]::Open($badZip,[IO.Compression.ZipArchiveMode]::Create)
$entry=$archive.CreateEntry('../outside.txt');$writer=New-Object IO.StreamWriter($entry.Open());$writer.Write('escape');$writer.Dispose();$archive.Dispose()
Refuses 'ZIP path traversal rejected before any extraction' {Expand-LamynusUpdateArchive $badZip (Join-Path $run 'bad')}
Check 'ZIP cannot write outside staging root' (-not [IO.File]::Exists((Join-Path $run 'outside.txt')))
foreach($case in @(@{name='duplicate';paths=@('InitGui.py','initgui.py')},@{name='device';paths=@('NUL.txt')},@{name='trimmed';paths=@('InitGui.py.')})){
 $path=Join-Path $run ($case.name+'.zip');$archive=[IO.Compression.ZipFile]::Open($path,[IO.Compression.ZipArchiveMode]::Create)
 foreach($name in $case.paths){$entry=$archive.CreateEntry($name);$writer=New-Object IO.StreamWriter($entry.Open());$writer.Write('bad');$writer.Dispose()};$archive.Dispose()
 Refuses ('ambiguous Windows ZIP paths rejected: '+$case.name) {Expand-LamynusUpdateArchive $path (Join-Path $run ($case.name+'-out'))}
}
Check 'insecure download redirects rejected' (-not (Test-LamynusDownloadUri ([uri]'http://github.com/file')) -and -not (Test-LamynusDownloadUri ([uri]'https://github.com.evil.example/file')) -and -not (Test-LamynusDownloadUri ([uri]'https://user@github.com/file')))
Check 'official GitHub signed asset redirects allowed' (Test-LamynusDownloadUri ([uri]'https://release-assets.githubusercontent.com/github-production-release-asset/file?sig=example'))
# An unsignalled response handle models a connection that never returns headers.
$pending=[pscustomobject]@{AsyncWaitHandle=(New-Object Threading.ManualResetEvent($false))}
$timeoutObserved=$false
try{Wait-LamynusDownloadResponse $pending $null 25|Out-Null}catch{$timeoutObserved=$_.Exception -is [TimeoutException]}
finally{$pending.AsyncWaitHandle.Dispose()}
Check 'stalled asynchronous connection terminates with an explicit timeout' $timeoutObserved
$goodZip=Join-Path $run 'good.zip';[IO.File]::Copy($zip,$goodZip)
[IO.File]::WriteAllText((Join-Path $payload 'LamynusGui.pyd'),'tampered bytes');[IO.File]::Delete($zip)
[IO.Compression.ZipFile]::CreateFromDirectory($bundle,$zip)
[IO.File]::WriteAllText($sum,((Get-LamynusHash $zip)+'  '+$update.asset_name+"`n"))
Refuses 'valid archive checksum cannot hide damaged payload manifest hashes' {Get-LamynusUpdateBundle $update $cache}
[IO.File]::Delete($zip);[IO.File]::Copy($goodZip,$zip);[IO.File]::WriteAllText($sum,$originalSum)
$userRoot=Join-Path $run 'profile'
$destination=Join-Path $userRoot 'v1-1/Mod/Lamynus'
[IO.Directory]::CreateDirectory((Join-Path $destination 'bin'))|Out-Null
[IO.File]::WriteAllText((Join-Path $destination 'bin/LamynusGui.pyd'),'old native')
[IO.File]::WriteAllText((Join-Path $userRoot 'v1-1/user.cfg'),'user settings')
function Get-LamynusRunningFreeCAD {return @()}
$receipt=Install-LamynusUpdateBundle $prepared $update $cache 'C:\stock\FreeCAD.exe'
Check 'automatic install replaces module and persistent launcher together' ($receipt.updated -and [IO.File]::ReadAllText((Join-Path $destination 'bin/LamynusGui.pyd')) -eq 'new native' -and (Read-LamynusManifest (Join-Path $cache 'launcher-manifest.json')).version -eq '0.0.4')
Check 'automatic install retains settings and exact previous module backup' ([IO.File]::ReadAllText((Join-Path $userRoot 'v1-1/user.cfg')) -eq 'user settings' -and [IO.File]::ReadAllText((Join-Path $receipt.backup 'bin/LamynusGui.pyd')) -eq 'old native')
$downgrade=$update.PSObject.Copy();$downgrade.version='0.0.3';$downgrade.asset_name='Lamynus-0.0.3-SetupLauncher-Windows-x64.zip';$downgrade.download_url='https://github.com/MYuitsu/Lamynus/releases/download/v0.0.3/'+$downgrade.asset_name;$downgrade.checksum_url='https://github.com/MYuitsu/Lamynus/releases/download/v0.0.3/SHA256SUMS.txt'
Refuses 'stale update cannot downgrade a newer installed version' {Install-LamynusUpdateBundle $prepared $downgrade $cache 'C:\stock\FreeCAD.exe'}
function Get-LamynusReleaseFeed {return @($release)}
function Show-LamynusUpdate {return 'Later'}
$available=Invoke-LamynusUpdateCheck $cache '0.0.3' 1 $false
Check 'Later keeps update available for next startup' ($available.status -eq 'available')
$silent=Invoke-LamynusUpdateCheck $cache '0.0.3' 1 $true
Check 'silent startup check never downloads or installs' ($silent.status -eq 'available')
Add-Type -AssemblyName System.Windows.Forms
Set-Item Function:Show-LamynusUpdate $realShowUpdate
$ui=@{clicked=$false;waiting=$false;cancel=$false}
$timer=New-Object Windows.Forms.Timer;$timer.Interval=100
$timer.Add_Tick({
 foreach($form in @([Windows.Forms.Application]::OpenForms)){
  if($form.Text -eq 'Lamynus update'){
   $button=@($form.Controls|Where-Object{$_ -is [Windows.Forms.Button] -and $_.Text -eq 'Update'})[0]
   $ui.clicked=$true;$button.PerformClick()
  }
  if($form.Text -eq 'Updating Lamynus'){
   $label=@($form.Controls|Where-Object{$_ -is [Windows.Forms.Label]})[0]
   if($label.Text -like 'Download verified. Save*'){
    $ui.waiting=$true
    if($ui.cancel){@($form.Controls|Where-Object{$_ -is [Windows.Forms.Button] -and $_.Text -eq 'Cancel'})[0].PerformClick()}
   }
   # PerformClick cannot activate a button whose parent is hidden. Keep the
   # cancellation form visible until its real Cancel button has been clicked.
   if(-not $ui.cancel){$form.Hide()}
  }
 }
}.GetNewClosure())
$timer.Start()
try{
 $answer=Show-LamynusUpdate $update
 Check 'real Windows Update button selects automatic installation' ($ui.clicked -and $answer -eq 'Update')
 [IO.File]::WriteAllText((Join-Path $destination 'bin/LamynusGui.pyd'),'before cancelled update')
 function Get-LamynusRunningFreeCAD {return @(123)}
 $ui.cancel=$true
 Refuses 'Cancel while waiting closes updater without installing' {Invoke-LamynusUpdate $update $cache 'C:\stock\FreeCAD.exe'}
 Check 'waiting for close keeps current native intact on cancel' ($ui.waiting -and [IO.File]::ReadAllText((Join-Path $destination 'bin/LamynusGui.pyd')) -eq 'before cancelled update')
 $ui.cancel=$false;$ui.waiting=$false
 $script:ownedWait=Start-Process -FilePath (Join-Path $env:SystemRoot 'System32/WindowsPowerShell/v1.0/powershell.exe') -ArgumentList '-NoProfile -Command Start-Sleep -Seconds 2' -WindowStyle Hidden -PassThru
 function Get-LamynusRunningFreeCAD {if(-not $script:ownedWait.HasExited){return @($script:ownedWait)};return @()}
 # Native host reopening is covered separately with the real FreeCAD bundle.
 function Start-LamynusUpdatedHost {}
 $completedUpdate=Invoke-LamynusUpdate $update $cache 'C:\stock\FreeCAD.exe'
 Check 'updater waits for owned process exit then installs automatically' ($ui.waiting -and $completedUpdate.status -eq 'installed' -and $script:ownedWait.HasExited -and [IO.File]::ReadAllText((Join-Path $destination 'bin/LamynusGui.pyd')) -eq 'new native')
 $freshCache=Join-Path $run 'fresh-profile/v1-1/Lamynus-launcher';[IO.Directory]::CreateDirectory($freshCache)|Out-Null
 function Get-LamynusRunningFreeCAD {throw 'Unrelated host must not block a fresh isolated profile'}
 $freshUpdate=Invoke-LamynusUpdate $update $freshCache 'C:\stock\FreeCAD.exe'
 Check 'fresh isolated profile does not wait for unrelated FreeCAD sessions' ($freshUpdate.status -eq 'installed')
}finally{$timer.Stop();$timer.Dispose();if($script:ownedWait -and -not $script:ownedWait.HasExited){$script:ownedWait.Kill()}}
@{ok=$true;checks=$script:checks}|ConvertTo-Json -Depth 6|Set-Content (Join-Path $run 'results.json')
Write-Output "Launcher auto-update tests PASS: $($script:checks.Count); $run"
