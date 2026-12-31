param([string]$OutputRoot='H:/FreeCAD-src/build/lamynus-launcher-live-update-tests')
# Explicit network + installed FreeCAD test; never invoked on a user's normal profile.
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot '../../launcher/Start-Lamynus.ps1')
$run=Join-Path $OutputRoot ([guid]::NewGuid().ToString('N'))
$profile=Join-Path $run 'profile';$cache=Join-Path $profile 'v1-1/Lamynus-launcher'
[IO.Directory]::CreateDirectory($cache)|Out-Null
[IO.File]::Copy((Join-Path $PSScriptRoot '../../launcher/Start-Lamynus.ps1'),(Join-Path $cache 'Start-Lamynus.ps1'))
$checks=@();$script:liveOwnedHost=$null
function Check($name,$value){$script:checks+=@{name=$name;passed=[bool]$value};if(-not $value){throw $name}}
$hostExe=Get-LamynusHost '' $profile
$update=Find-LamynusUpdate (Get-LamynusReleaseFeed) '0.0.2' 2
Check 'GitHub startup query finds an official newer release with checksum' ($update -and $update.checksum_url)
$env:LAMYNUS_LAUNCH_TEST_HIDDEN='1';$env:LAMYNUS_LAUNCH_TEST_CLOSE='1'
Add-Type -AssemblyName System.Windows.Forms
$ui=@{clicked=$false}
$timer=New-Object Windows.Forms.Timer;$timer.Interval=100
$timer.Add_Tick({foreach($form in @([Windows.Forms.Application]::OpenForms)){
 if($form.Text -eq 'Lamynus update'){
  $ui.clicked=$true;@($form.Controls|Where-Object{$_ -is [Windows.Forms.Button] -and $_.Text -eq 'Update'})[0].PerformClick()
 }
 if($form.Text -eq 'Updating Lamynus'){$form.Hide()}
}}.GetNewClosure())
$timer.Start()
try{
 Check 'actual Update button offers automatic download' ((Show-LamynusUpdate $update) -eq 'Update' -and $ui.clicked)
 $receipt=Invoke-LamynusUpdate $update $cache $hostExe
 Check 'public HTTPS archive downloads verifies and installs automatically' ($receipt.status -eq 'installed' -and (Read-LamynusManifest (Join-Path $cache 'launcher-manifest.json')).version -eq $update.version)
 $deadline=[DateTime]::UtcNow.AddSeconds(90)
 do{
  $reports=@(Get-ChildItem -LiteralPath $cache -Filter 'start-*.json')
  if($reports.Count){break};Start-Sleep -Milliseconds 300
 }while([DateTime]::UtcNow -lt $deadline)
 Check 'automatic updater starts real FreeCAD after installing' ($reports.Count -gt 0)
 $startup=Get-Content -LiteralPath $reports[0].FullName -Raw|ConvertFrom-Json
 $expectedData=(Join-Path $profile 'v1-1').TrimEnd('\','/')
 $actualData=[IO.Path]::GetFullPath($startup.user_data).TrimEnd('\','/')
 # Packaged Windows apps may resolve Local AppData into LocalCache. Match
 # FreeCAD's selected profile plus installed bytes rather than that alias.
 Check 'reopened application activates Lamynus from the isolated updated profile' ($startup.ok -and $startup.workbench -eq 'LamynusWorkbench' -and [string]::Equals($expectedData,$actualData,[StringComparison]::OrdinalIgnoreCase) -and (Get-LamynusHash $startup.module) -eq (Get-LamynusHash (Join-Path $profile 'v1-1/Mod/Lamynus/bin/LamynusGui.pyd')))
 Check 'reopened host uses official FreeCAD 1.1.4' (($startup.version[0..2] -join '.') -eq '1.1.4')
 @{ok=$true;checks=$checks;release=$update;receipt=$receipt;startup=$startup}|ConvertTo-Json -Depth 7|Set-Content (Join-Path $run 'results.json')
 Write-Output "Live Update + FreeCAD reopen PASS: $($checks.Count); $run"
}finally{$timer.Stop();$timer.Dispose()}
