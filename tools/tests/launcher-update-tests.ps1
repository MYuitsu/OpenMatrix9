param([string]$OutputRoot='H:/FreeCAD-src/build/lamynus-launcher-update-tests')
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot '../../launcher/Start-Lamynus.ps1')
$run=Join-Path $OutputRoot ([guid]::NewGuid().ToString('N'));[IO.Directory]::CreateDirectory($run)|Out-Null
[IO.File]::Copy((Join-Path $PSScriptRoot '../../launcher/Start-Lamynus.ps1'),(Join-Path $run 'Start-Lamynus.ps1'))
$script:checks=@()
function Check($name,$value){$script:checks+=@{name=$name;passed=[bool]$value};if(-not $value){throw $name}}
function Release($version,$revision=1,$draft=$false){
 $name="Lamynus-$version-SetupLauncher";if($revision -gt 1){$name+="-r$revision"};$name+='-Windows-x64.zip'
 return [pscustomobject]@{tag_name="v$version";draft=$draft;prerelease=$true;html_url="https://github.com/MYuitsu/Lamynus/releases/tag/v$version";assets=@([pscustomobject]@{name=$name;browser_download_url="https://github.com/MYuitsu/Lamynus/releases/download/v$version/$name"},[pscustomobject]@{name='SHA256SUMS.txt';browser_download_url="https://github.com/MYuitsu/Lamynus/releases/download/v$version/SHA256SUMS.txt"})}
}
$timestamped=Find-LamynusUpdate @((Release '0.3.4-202610121234')) '0.0.3' 1
Check 'timestamp version is offered to a legacy installation' ($timestamped.version -eq '0.3.4-202610121234')
Check 'later build timestamp is offered' ((Find-LamynusUpdate @((Release '0.3.4-202610121235')) '0.3.4-202610121234' 1).version -eq '0.3.4-202610121235')
Check 'earlier build timestamp cannot downgrade' ($null -eq (Find-LamynusUpdate @((Release '0.3.4-202610121233')) '0.3.4-202610121234' 1))
Check 'numeric spec revision sorts before timestamp' ((Find-LamynusUpdate @((Release '0.3.9-202610131234'),(Release '0.3.10-202610121234')) '0.0.3' 1).version -eq '0.3.10-202610121234')
Check 'legacy same-triplet release sorts before timestamp build' ((Find-LamynusUpdate @((Release '0.3.4-202610121234')) '0.3.4' 9).version -eq '0.3.4-202610121234')
Check 'same timestamp launcher revision update is offered' ((Find-LamynusUpdate @((Release '0.3.4-202610121234' 2)) '0.3.4-202610121234' 1).revision -eq 2)
foreach($invalid in @('0.3.4-202602291200','0.3.4-202613011200','0.3.4-202610122460','0.3.4-20261012','00.3.4-202610121234')){
 Check ('malformed timestamp release is ignored: '+$invalid) ($null -eq (Find-LamynusUpdate @((Release $invalid)) '0.0.3' 1))
}
$manifest=Join-Path $run 'timestamp-manifest.json'
@{version='0.3.4-202610121234';freecad='1.1.4';files=@(@{path='InitGui.py';sha256=('a'*64)},@{path='bin/LamynusGui.pyd';sha256=('b'*64)},@{path='bin/LamynusThreeDmImportWorker.exe';sha256=('c'*64)})}|ConvertTo-Json -Depth 4|Set-Content -LiteralPath $manifest
Check 'timestamp bundle manifest is accepted' ((Read-LamynusManifest $manifest).version -eq '0.3.4-202610121234')
$same=Release '0.0.2' 2
Check 'installed release has no update' ($null -eq (Find-LamynusUpdate @($same) '0.0.2' 2))
Check 'older development release cannot trigger downgrade' ($null -eq (Find-LamynusUpdate @((Release '0.0.1')) '0.0.2' 2))
$new=Find-LamynusUpdate @((Release '0.0.3')) '0.0.2' 2
Check 'new application version is offered' ($new.version -eq '0.0.3' -and $new.prerelease)
Check 'launcher revision update is offered' ((Find-LamynusUpdate @((Release '0.0.2' 3)) '0.0.2' 2).revision -eq 3)
Check 'draft release is excluded' ($null -eq (Find-LamynusUpdate @((Release '0.0.3' 1 $true)) '0.0.2' 2))
$wrong=Release '0.0.4';$wrong.html_url=$wrong.html_url.Replace('MYuitsu/Lamynus','MYuitsu/OtherRepo')
Check 'a release page from another repository is excluded' ($null -eq (Find-LamynusUpdate @($wrong) '0.0.2' 2))
$wrong=Release '0.0.4';$wrong.assets[1].browser_download_url=$wrong.assets[1].browser_download_url.Replace('MYuitsu/Lamynus','MYuitsu/OtherRepo')
Check 'a checksum from another repository is excluded' ($null -eq (Find-LamynusUpdate @($wrong) '0.0.2' 2))
$wrong=Release '0.0.4';$wrong.assets[0].browser_download_url='https://example.com/foreign.zip'
Check 'foreign download endpoint is excluded' ($null -eq (Find-LamynusUpdate @($wrong) '0.0.2' 2))
$wrong=Release '0.0.4';$wrong.assets[0].name='Lamynus-0.0.4-Linux.zip'
Check 'unsupported platform asset is excluded' ($null -eq (Find-LamynusUpdate @($wrong) '0.0.2' 2))
Check 'versions compare numerically' ((Find-LamynusUpdate @((Release '0.0.9'),(Release '0.0.10')) '0.0.2' 2).version -eq '0.0.10')
function Get-LamynusReleaseFeed {throw 'offline test'}
$offline=Invoke-LamynusUpdateCheck $run '0.0.2' 2 $true
Check 'offline check returns status without breaking launch' ($offline.status -eq 'unavailable')
Check 'offline diagnostic is recorded' (([IO.File]::ReadAllText((Join-Path $run 'update-check.json'))|ConvertFrom-Json).status -eq 'unavailable')
function Get-LamynusReleaseFeed {return @((Release '0.0.3'))}
$script:notifications=0
function Show-LamynusUpdate($Update){$script:notifications++;return 'Later'}
$available=Invoke-LamynusUpdateCheck $run '0.0.2' 2 $true
Check 'silent check records available update without UI' ($available.status -eq 'available' -and $script:notifications -eq 0)
Invoke-LamynusUpdateCheck $run '0.0.2' 2 $false|Out-Null
Check 'new release notification appears at startup' ($script:notifications -eq 1)
Invoke-LamynusUpdateCheck $run '0.0.2' 2 $false|Out-Null
Check 'declined update remains available on next startup' ($script:notifications -eq 2)
$desktop=Join-Path $run 'Desktop';$menu=Join-Path $run 'Programs/Lamynus'
$first=New-LamynusShortcut $run $desktop 'C:\stock\FreeCAD.exe' $run $true
$second=New-LamynusStartMenuShortcut $run $menu 'C:\stock\FreeCAD.exe' $run $true
$shell=New-Object -ComObject WScript.Shell;$a=$shell.CreateShortcut($first);$b=$shell.CreateShortcut($second)
Check 'Desktop and Start Menu shortcuts both exist' ([IO.File]::Exists($first) -and [IO.File]::Exists($second))
Check 'both shortcuts use the same persistent launcher and icon' ($a.Arguments -eq $b.Arguments -and $a.IconLocation -eq $b.IconLocation -and $a.Arguments -match '\-Installed')
$redirectTarget=Join-Path $run 'ProgramsTarget';[IO.Directory]::CreateDirectory($redirectTarget)|Out-Null
$redirect=Join-Path $run 'RedirectedPrograms';New-Item -ItemType Junction -Path $redirect -Target $redirectTarget|Out-Null
function Get-LamynusProgramsFolder {return $redirect}
try {
 $redirected=New-LamynusStartMenuShortcut $run '' 'C:\stock\FreeCAD.exe' $run $true
 Check 'redirected Windows Programs Known Folder creates a working shortcut' ([IO.File]::Exists((Join-Path $redirectTarget 'Lamynus/Lamynus.lnk')))
 $c=$shell.CreateShortcut($redirected)
 Check 'redirected Start Menu still uses the persistent launcher' ($c.Arguments -eq $a.Arguments)
} finally{[IO.Directory]::Delete($redirect)}
@{ok=$true;checks=$script:checks}|ConvertTo-Json -Depth 5|Set-Content (Join-Path $run 'results.json')
Write-Output "Launcher update tests PASS: $($script:checks.Count); $run"
