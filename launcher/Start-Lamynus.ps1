# SPDX-License-Identifier: LGPL-2.1-or-later
# Windows installation/shortcut/process bootstrap only; Lamynus model logic stays in Rust.
param([string]$BundleRoot=$PSScriptRoot,[string]$FreeCADPath='',
      [string]$UserHome='',[string]$DesktopPath='',[string]$StartMenuPath='',
      [switch]$Installed,[switch]$InstallOnly,[switch]$NoShortcut,[switch]$NoDialogs,
      [switch]$CheckUpdatesOnly,[switch]$SkipUpdateCheck)
$ErrorActionPreference='Stop'
if($PSVersionTable.PSVersion.Major -lt 6){$env:PSModulePath="$PSHOME\Modules;$env:SystemRoot\System32\WindowsPowerShell\v1.0\Modules"}

function Get-LamynusHash([string]$Path) {
 $stream=[IO.File]::OpenRead($Path);$sha=[Security.Cryptography.SHA256]::Create()
 try{return ([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()}
 finally{$sha.Dispose();$stream.Dispose()}
}
function Assert-LamynusPlainPath([string]$Path) {
 $current=[IO.Path]::GetFullPath($Path)
 while($current){
  if([IO.Directory]::Exists($current) -or [IO.File]::Exists($current)){
   if(([IO.File]::GetAttributes($current) -band [IO.FileAttributes]::ReparsePoint) -ne 0){throw "Linked path is unsupported: $current"}
  }
  $current=[IO.Path]::GetDirectoryName($current)
 }
}
function Get-LamynusSafeFile([string]$Root,[string]$Relative) {
 $name=$Relative.Replace('\','/')
 if(-not $name -or $name.Contains(':') -or $name.StartsWith('/') -or @($name.Split('/')|Where-Object{$_ -eq '..' -or $_ -eq '.' -or $_ -eq ''}).Count){throw "Invalid bundle path: $Relative"}
 $prefix=[IO.Path]::GetFullPath($Root).TrimEnd('\','/')+[IO.Path]::DirectorySeparatorChar
 $path=[IO.Path]::GetFullPath((Join-Path $Root $name))
 if(-not $path.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase)){throw 'Bundle path escapes module directory'}
 Assert-LamynusPlainPath $path
 return $path
}
function Read-LamynusManifest([string]$Path) {
 $manifest=[IO.File]::ReadAllText($Path)|ConvertFrom-Json
 if($null -eq (ConvertTo-LamynusVersion ([string]$manifest.version)) -or $manifest.freecad -ne '1.1.4' -or @($manifest.files).Count -gt 10000){throw 'Unsupported or incomplete Lamynus bundle manifest'}
 $seen=@{}
 foreach($row in $manifest.files){
  $key=([string]$row.path).Replace('\','/').ToLowerInvariant()
  if($seen.ContainsKey($key) -or $row.sha256 -notmatch '^[a-f0-9]{64}$'){throw 'Invalid or duplicate bundle file record'}
  $seen[$key]=$true
 }
 foreach($required in @('initgui.py','bin/lamynusgui.pyd','bin/lamynusthreedmimportworker.exe')){if(-not $seen.ContainsKey($required)){throw "Required bundled file missing: $required"}}
 return $manifest
}
function Get-LamynusPayloadHash($Manifest) {
 $rows=@($Manifest.files|ForEach-Object{([string]$_.path).Replace('\','/').ToLowerInvariant()+' '+$_.sha256}|Sort-Object)
 $sha=[Security.Cryptography.SHA256]::Create()
 try{return ([BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes(($rows -join "`n"))))).Replace('-','').ToLowerInvariant()}
 finally{$sha.Dispose()}
}
function Test-LamynusHostProcess($Process,[string]$HostExecutable,[string]$NativeTarget='') {
 if(-not $HostExecutable -or -not $Process.Path){return $true}
 if([string]::Equals($Process.Path,$HostExecutable,[StringComparison]::OrdinalIgnoreCase)){return $true}
 # An alternate host can share the same plugin folder; check its loaded module too.
 if($NativeTarget){try{foreach($module in $Process.Modules){if([string]::Equals($module.FileName,$NativeTarget,[StringComparison]::OrdinalIgnoreCase)){return $true}}}catch{return $true}}
 return $false
}
function Get-LamynusRunningFreeCAD([string]$HostExecutable='', [string]$NativeTarget='') {
 return @(Get-Process -Name FreeCAD -ErrorAction SilentlyContinue|Where-Object{Test-LamynusHostProcess $_ $HostExecutable $NativeTarget})
}
function Invoke-LamynusInstall([string]$BundleRoot,[string]$UserHome,[scriptblock]$BeforePromote=$null,[string]$HostExecutable='') {
 $bundle=[IO.Path]::GetFullPath($BundleRoot);$payload=Join-Path $bundle 'Lamynus'
 $manifestPath=Join-Path $bundle 'launcher-manifest.json'
 Assert-LamynusPlainPath $bundle
 $manifest=Read-LamynusManifest $manifestPath;$manifestHash=Get-LamynusHash $manifestPath
 $versionRoot=Join-Path ([IO.Path]::GetFullPath($UserHome)) 'v1-1'
 $destination=Join-Path $versionRoot 'Mod/Lamynus';Assert-LamynusPlainPath $destination
 foreach($row in $manifest.files){
  $source=Get-LamynusSafeFile $payload $row.path
  if(-not [IO.File]::Exists($source) -or (Get-LamynusHash $source) -ne $row.sha256){throw "Bundled file is missing or damaged: $($row.path)"}
 }
 $payloadHash=Get-LamynusPayloadHash $manifest
 $marker=Join-Path $destination '.lamynus-install.json';$same=$false;$stored=$null
 if([IO.File]::Exists($marker)){
  try{$stored=[IO.File]::ReadAllText($marker)|ConvertFrom-Json;$same=($stored.payload_sha256 -eq $payloadHash -or (-not $stored.payload_sha256 -and $stored.manifest_sha256 -eq $manifestHash))}catch{$same=$false}
 }
 # Legacy install markers use the previous cached manifest as complete inventory.
 if(-not $same -and -not $stored.payload_sha256){
  try{
   $oldPath=Get-LamynusSafeFile (Join-Path $versionRoot 'Lamynus-launcher') 'launcher-manifest.json'
   if([IO.File]::Exists($oldPath)){$same=((Get-LamynusPayloadHash (Read-LamynusManifest $oldPath)) -eq $payloadHash)}
  }catch{$same=$false}
 }
 # Compare the complete file set before skipping, then verify every current byte.
 if($same){
  foreach($row in $manifest.files){$file=Get-LamynusSafeFile $destination $row.path;if(-not [IO.File]::Exists($file) -or (Get-LamynusHash $file) -ne $row.sha256){$same=$false;break}}
 }
 if($same){return [pscustomobject]@{updated=$false;destination=$destination;backup=$null;manifest=$manifest;manifest_sha256=$manifestHash}}
 if([IO.Directory]::Exists($destination) -and @(Get-LamynusRunningFreeCAD $HostExecutable (Join-Path $destination 'bin/LamynusGui.pyd')).Count){throw 'Please close the FreeCAD instance using this Lamynus installation before updating it. Save your work first.'}
 $id=[guid]::NewGuid().ToString('N')
 # Stages and backups are outside Mod: FreeCAD must never discover them as workbenches.
 $stage=Join-Path $versionRoot "Lamynus-staging/$id/Lamynus"
 $backup=$null;Assert-LamynusPlainPath $stage;[IO.Directory]::CreateDirectory($stage)|Out-Null
 foreach($row in $manifest.files){
  $target=Get-LamynusSafeFile $stage $row.path
  [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))|Out-Null
  [IO.File]::Copy((Get-LamynusSafeFile $payload $row.path),$target,$false)
  if((Get-LamynusHash $target) -ne $row.sha256){throw "Staged file verification failed: $($row.path)"}
 }
 [IO.File]::WriteAllText((Join-Path $stage '.lamynus-install.json'),(@{version=$manifest.version;manifest_sha256=$manifestHash;payload_sha256=$payloadHash}|ConvertTo-Json))
 [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($destination))|Out-Null
 try {
  if([IO.Directory]::Exists($destination)){
   $backup=Join-Path $versionRoot "Lamynus-backups/Lamynus-$id";Assert-LamynusPlainPath $backup
   [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($backup))|Out-Null
   [IO.Directory]::Move($destination,$backup)
  }
  if($BeforePromote){&$BeforePromote}
  [IO.Directory]::Move($stage,$destination)
 } catch {
  if($backup -and [IO.Directory]::Exists($backup) -and -not [IO.Directory]::Exists($destination)){[IO.Directory]::Move($backup,$destination)}
  throw
 }
 return [pscustomobject]@{updated=$true;destination=$destination;backup=$backup;manifest=$manifest;manifest_sha256=$manifestHash}
}
function Copy-LamynusCacheFile([string]$Source,[string]$Target) {[IO.File]::Copy($Source,$Target,$true)}
function Invoke-LamynusBundleInstall([string]$BundleRoot,[string]$lamynusUserRoot,[string]$Cache,[string]$HostExecutable) {
 $manifest=Read-LamynusManifest (Join-Path $BundleRoot 'launcher-manifest.json')
 $names=@('Start-Lamynus.ps1','Start-Lamynus.cmd','Start-Lamynus.FCMacro','Lamynus.ico','README.md')
 # Preflight the whole bootstrap before replacing any installed plugin or cache file.
 foreach($name in $names){
  $rows=@($manifest.launcher_files|Where-Object{$_.path -ceq $name})
  $file=Get-LamynusSafeFile $BundleRoot $name
  if($rows.Count -ne 1 -or $rows[0].sha256 -notmatch '^[a-f0-9]{64}$' -or -not [IO.File]::Exists($file) -or (Get-LamynusHash $file) -ne $rows[0].sha256){throw "Launcher bundle is incomplete or damaged: $name"}
 }
 $transaction=Join-Path $lamynusUserRoot ('v1-1/Lamynus-staging/'+[guid]::NewGuid().ToString('N')+'/launcher')
 Assert-LamynusPlainPath $transaction;[IO.Directory]::CreateDirectory($transaction)|Out-Null
 $names+=@('launcher-manifest.json');$previous=@{};$changed=@();$install=$null
 foreach($name in $names){
  $file=Get-LamynusSafeFile $BundleRoot $name;$staged=Join-Path $transaction $name
  [IO.File]::Copy($file,$staged,$false)
  if((Get-LamynusHash $file) -ne (Get-LamynusHash $staged)){throw "Launcher staging failed: $name"}
  $target=Get-LamynusSafeFile $Cache $name
  $previous[$name]=[IO.File]::Exists($target)
  if($previous[$name]){[IO.File]::Copy($target,(Join-Path $transaction ($name+'.previous')),$false)}
 }
 try {
  $install=Invoke-LamynusInstall -BundleRoot $BundleRoot -UserHome $lamynusUserRoot -HostExecutable $HostExecutable
  foreach($name in $names){
   $changed+=@($name)
   Copy-LamynusCacheFile (Join-Path $transaction $name) (Join-Path $Cache $name)
  }
 } catch {
  $failure=$_
  foreach($name in $changed){
   $target=Join-Path $Cache $name
   if($previous[$name]){[IO.File]::Copy((Join-Path $transaction ($name+'.previous')),$target,$true)}
   elseif([IO.File]::Exists($target)){[IO.File]::Delete($target)}
  }
  if($install -and $install.updated){
   [IO.Directory]::Move($install.destination,(Join-Path $transaction 'failed-plugin'))
   if($install.backup){[IO.Directory]::Move($install.backup,$install.destination)}
  }
  throw $failure
 }
 return $install
}
function Get-LamynusHost([string]$Requested,[string]$lamynusUserRoot) {
 $exe=$Requested
 if(-not $exe){$exe=Join-Path $env:ProgramFiles 'FreeCAD 1.1/bin/FreeCAD.exe'}
 $exe=[IO.Path]::GetFullPath($exe);$python=Join-Path ([IO.Path]::GetDirectoryName($exe)) 'python.exe'
 if(-not [IO.File]::Exists($exe) -or -not [IO.File]::Exists($python)){throw 'Install official FreeCAD 1.1.4 Windows x64 first. See README.md for the download link.'}
 $info=New-Object Diagnostics.ProcessStartInfo
 $info.FileName=$python;$info.Arguments='-c "import FreeCAD as A,json;print(json.dumps(A.Version()[:3]))"'
 $info.UseShellExecute=$false;$info.CreateNoWindow=$true;$info.RedirectStandardOutput=$true;$info.RedirectStandardError=$true
 foreach($key in @('PYTHONHOME','PYTHONPATH','QT_PLUGIN_PATH','QT_QPA_PLATFORM_PLUGIN_PATH')){$info.EnvironmentVariables.Remove($key)}
 $info.EnvironmentVariables['FREECAD_USER_HOME']=Join-Path $lamynusUserRoot 'v1-1'
 $info.EnvironmentVariables['PATH']=[IO.Path]::GetDirectoryName($exe)+';'+$env:SystemRoot+'\System32;'+$env:SystemRoot
 $probe=[Diagnostics.Process]::Start($info)
 try {
  if(-not $probe.WaitForExit(30000)){$probe.Kill();throw 'FreeCAD version probe timed out'}
  $text=$probe.StandardOutput.ReadToEnd();$errors=$probe.StandardError.ReadToEnd()
  if($probe.ExitCode -ne 0){throw ('FreeCAD version probe failed: '+$errors)}
  $last=@($text -split '[\r\n]'|Where-Object{$_})[-1];$version=$last|ConvertFrom-Json
  if(($version -join '.') -ne '1.1.4'){throw ('This Lamynus bundle requires FreeCAD 1.1.4; found '+($version -join '.'))}
 } finally{$probe.Dispose()}
 return $exe
}
function New-LamynusShortcut([string]$Cache,[string]$Desktop,[string]$HostPath,[string]$lamynusUserRoot,[bool]$CustomHome,[switch]$TrustedKnownFolder) {
 # The Windows Known Folder may be a OneDrive cloud reparse directory. Only a
 # single shortcut is written there; no recursive copy, move or cleanup occurs.
 if(-not $Desktop){$Desktop=[Environment]::GetFolderPath('Desktop')}
 elseif(-not $TrustedKnownFolder){Assert-LamynusPlainPath $Desktop}
 [IO.Directory]::CreateDirectory($Desktop)|Out-Null
 $path=Join-Path $Desktop 'Lamynus.lnk'
 if([IO.File]::Exists($path)){
  $old=Join-Path $Cache ('shortcut-backup-'+[guid]::NewGuid().ToString('N')+'.lnk')
  [IO.File]::Copy($path,$old,$false)
 }
 $shell=New-Object -ComObject WScript.Shell
 $link=$shell.CreateShortcut($path)
 $link.TargetPath=Join-Path $env:SystemRoot 'System32/WindowsPowerShell/v1.0/powershell.exe'
 $link.Arguments='-NoLogo -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "'+(Join-Path $Cache 'Start-Lamynus.ps1')+'" -Installed -FreeCADPath "'+$HostPath+'"'
 if($CustomHome){$link.Arguments+=' -UserHome "'+$lamynusUserRoot+'"'}
 $link.WorkingDirectory=$Cache;$link.IconLocation=(Join-Path $Cache 'Lamynus.ico')+',0';$link.Description='Start Lamynus in FreeCAD 1.1.4';$link.Save()
 return $path
}
function Get-LamynusProgramsFolder {return [Environment]::GetFolderPath('Programs')}
function New-LamynusStartMenuShortcut([string]$Cache,[string]$Menu,[string]$HostPath,[string]$lamynusUserRoot,[bool]$CustomHome) {
 $knownFolder=-not $Menu
 if($knownFolder){$Menu=Join-Path (Get-LamynusProgramsFolder) 'Lamynus'}
 return New-LamynusShortcut $Cache $Menu $HostPath $lamynusUserRoot $CustomHome -TrustedKnownFolder:$knownFolder
}
function ConvertTo-LamynusVersion([string]$Text) {
 if($Text -cnotmatch '^(?<base>(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*))(?:-(?<stamp>[0-9]{12}))?$'){return $null}
 $baseText=$Matches.base;$stampText=$Matches.stamp
 $base=$null
 if(-not [version]::TryParse($baseText,[ref]$base)){return $null}
 $stamp=0L
 if($stampText){
  $date=[DateTime]::MinValue
  if(-not [DateTime]::TryParseExact($stampText,'yyyyMMddHHmm',[Globalization.CultureInfo]::InvariantCulture,[Globalization.DateTimeStyles]::None,[ref]$date)){return $null}
  $stamp=[long]$stampText
 }
 return [pscustomobject]@{text=$Text;base=$base;stamp=$stamp}
}
function Compare-LamynusVersion($Left,$Right) {
 $order=$Left.base.CompareTo($Right.base)
 if($order -ne 0){return $order}
 return $Left.stamp.CompareTo($Right.stamp)
}
function Find-LamynusUpdate($Releases,[string]$CurrentVersion,[int]$CurrentRevision) {
 $current=ConvertTo-LamynusVersion $CurrentVersion
 if($null -eq $current){throw 'Unsupported current Lamynus version'}
 $best=$null;$bestVersion=$null
 foreach($release in $Releases){
  if($release.draft -or -not ([string]$release.tag_name).StartsWith('v',[StringComparison]::Ordinal)){continue}
  $number=([string]$release.tag_name).Substring(1);$version=ConvertTo-LamynusVersion $number
  if($null -eq $version){continue}
  $page='https://github.com/MYuitsu/Lamynus/releases/tag/v'+$number
  if($release.html_url -cne $page){continue}
  $checksum='https://github.com/MYuitsu/Lamynus/releases/download/v'+$number+'/SHA256SUMS.txt'
  if(@($release.assets|Where-Object{$_.name -ceq 'SHA256SUMS.txt' -and $_.browser_download_url -ceq $checksum}).Count -ne 1){continue}
  foreach($asset in $release.assets){
   $pattern='^Lamynus-'+[regex]::Escape($number)+'-SetupLauncher(?:-r([1-9][0-9]{0,3}))?-Windows-x64\.zip$'
   if($asset.name -notmatch $pattern){continue}
   $revision=if($Matches[1]){[int]$Matches[1]}else{1}
   $download='https://github.com/MYuitsu/Lamynus/releases/download/v'+$number+'/'+$asset.name
   if($asset.browser_download_url -cne $download){continue}
   $currentOrder=Compare-LamynusVersion $version $current
   if($currentOrder -lt 0 -or ($currentOrder -eq 0 -and $revision -le $CurrentRevision)){continue}
   $bestOrder=if($best){Compare-LamynusVersion $version $bestVersion}else{1}
   if(-not $best -or $bestOrder -gt 0 -or ($bestOrder -eq 0 -and $revision -gt $best.revision)){
    $best=[pscustomobject]@{version=$number;revision=$revision;prerelease=[bool]$release.prerelease;release_url=$page;download_url=$download;checksum_url=$checksum;asset_name=$asset.name;digest=$asset.digest;key=($number+'/r'+$revision)}
    $bestVersion=$version
   }
  }
 }
 return $best
}
function Get-LamynusReleaseFeed {
 [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
 $request=[Net.HttpWebRequest]::Create('https://api.github.com/repos/MYuitsu/Lamynus/releases?per_page=20')
 $request.UserAgent='Lamynus-Windows-Launcher';$request.Accept='application/vnd.github+json'
 $request.Timeout=3000;$request.ReadWriteTimeout=3000;$request.AllowAutoRedirect=$false
 $response=$null;$reader=$null
 try {
  $response=$request.GetResponse();$reader=New-Object IO.StreamReader($response.GetResponseStream())
  $text=New-Object Text.StringBuilder;$buffer=New-Object char[] 4096
  while(($count=$reader.Read($buffer,0,$buffer.Length)) -gt 0){
   if($text.Length+$count -gt 1048576){throw 'Update response too large'}
   $text.Append($buffer,0,$count)|Out-Null
  }
  return ($text.ToString()|ConvertFrom-Json)
 } finally{if($reader){$reader.Dispose()};if($response){$response.Dispose()}}
}
function Show-LamynusUpdate($Update) {
 Add-Type -AssemblyName System.Windows.Forms
 $kind=if($Update.prerelease){' (experimental)'}else{''}
 $form=New-Object Windows.Forms.Form
 $form.Text='Lamynus update';$form.ClientSize=New-Object Drawing.Size(460,180)
 $form.StartPosition='CenterScreen';$form.FormBorderStyle='FixedDialog';$form.MaximizeBox=$false;$form.MinimizeBox=$false
 $label=New-Object Windows.Forms.Label;$label.Location=New-Object Drawing.Point(18,16);$label.Size=New-Object Drawing.Size(424,105)
 $label.Text='Lamynus '+$Update.version+' / launcher r'+$Update.revision+$kind+' is available.'+[Environment]::NewLine+[Environment]::NewLine+'Update downloads, verifies and installs the new version. Save and close Lamynus when asked; it will reopen after installation.'
 $form.Controls.Add($label)
 $apply=New-Object Windows.Forms.Button;$apply.Text='Update';$apply.Location=New-Object Drawing.Point(240,135);$apply.DialogResult=[Windows.Forms.DialogResult]::OK
 $later=New-Object Windows.Forms.Button;$later.Text='Later';$later.Location=New-Object Drawing.Point(350,135);$later.DialogResult=[Windows.Forms.DialogResult]::Cancel
 $form.Controls.Add($apply);$form.Controls.Add($later);$form.CancelButton=$later
 try{if($form.ShowDialog() -eq [Windows.Forms.DialogResult]::OK){return 'Update'};return 'Later'}finally{$form.Dispose()}
}
function Assert-LamynusUpdate($Update) {
 if($null -eq (ConvertTo-LamynusVersion ([string]$Update.version)) -or $Update.revision -lt 1 -or $Update.revision -gt 9999){throw 'Invalid update version'}
 $suffix=if($Update.revision -gt 1){'-r'+$Update.revision}else{''}
 $name='Lamynus-'+$Update.version+'-SetupLauncher'+$suffix+'-Windows-x64.zip'
 $base='https://github.com/MYuitsu/Lamynus/releases/download/v'+$Update.version+'/'
 if($Update.asset_name -cne $name -or $Update.download_url -cne ($base+$name) -or $Update.checksum_url -cne ($base+'SHA256SUMS.txt')){throw 'Update must use official Lamynus release assets'}
 if($Update.digest -and $Update.digest -cnotmatch '^sha256:[a-f0-9]{64}$'){throw 'Unsupported GitHub asset digest'}
}
function Test-LamynusDownloadUri([uri]$Uri) {
 return ($Uri.Scheme -ceq 'https' -and $Uri.Port -eq 443 -and -not $Uri.UserInfo -and $Uri.Host -in @('github.com','release-assets.githubusercontent.com','objects.githubusercontent.com'))
}
function Wait-LamynusDownloadResponse($Pending,[scriptblock]$Progress=$null,[int]$TimeoutMilliseconds=30000) {
 $clock=[Diagnostics.Stopwatch]::StartNew()
 while(-not $Pending.AsyncWaitHandle.WaitOne(100)){
  if($clock.ElapsedMilliseconds -ge $TimeoutMilliseconds){throw [TimeoutException]::new('GitHub download connection timed out; installed version was retained')}
  if($Progress){&$Progress 'Connecting to GitHub...'}
 }
}
function Save-LamynusReleaseAsset([string]$Url,[string]$Path,[long]$Limit,[scriptblock]$Progress=$null) {
 [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
 $uri=[uri]$Url;$response=$null;$stream=$null;$output=$null
 $part=$Path+'.part';Assert-LamynusPlainPath $part
 try {
  for($hop=0;$hop -lt 5;$hop++){
   if(-not (Test-LamynusDownloadUri $uri)){throw 'Unsupported release download redirect'}
   $request=[Net.HttpWebRequest]::Create($uri);$request.UserAgent='Lamynus-Windows-Launcher'
   $request.Timeout=30000;$request.ReadWriteTimeout=30000;$request.AllowAutoRedirect=$false
   $pending=$request.BeginGetResponse($null,$null)
   try{Wait-LamynusDownloadResponse $pending $Progress;$response=$request.EndGetResponse($pending)}
   catch{$request.Abort();throw}finally{$pending.AsyncWaitHandle.Close()}
   if([int]$response.StatusCode -in @(301,302,303,307,308)){
    $next=New-Object Uri($uri,$response.Headers['Location']);$response.Dispose();$response=$null;$uri=$next;continue
   }
   break
  }
  if(-not $response -or [int]$response.StatusCode -ne 200){throw 'Release download did not return a file'}
  if($response.ContentLength -gt $Limit){throw 'Release download exceeds size limit'}
  $stream=$response.GetResponseStream();$output=[IO.File]::Open($part,[IO.FileMode]::CreateNew)
  $buffer=New-Object byte[] 65536;$total=0L
  while(($count=$stream.Read($buffer,0,$buffer.Length)) -gt 0){
   $total+=$count;if($total -gt $Limit){throw 'Release download exceeds size limit'}
   $output.Write($buffer,0,$count)
   if($Progress){&$Progress ('Downloading: '+[Math]::Round($total/1MB,1)+' MB')}
  }
  if($response.ContentLength -ge 0 -and $total -ne $response.ContentLength){throw 'Release download was truncated'}
  $output.Dispose();$output=$null;[IO.File]::Move($part,$Path)
 } finally {
  if($output){$output.Dispose()};if($stream){$stream.Dispose()};if($response){$response.Dispose()}
  if([IO.File]::Exists($part)){[IO.File]::Delete($part)}
 }
}
function Expand-LamynusUpdateArchive([string]$Archive,[string]$Root,[scriptblock]$Progress=$null) {
 Add-Type -AssemblyName System.IO.Compression.FileSystem
 Assert-LamynusPlainPath $Root
 if([IO.Directory]::Exists($Root)){throw 'Update extraction requires a fresh folder'}
 if((Get-Item -LiteralPath $Archive).Length -gt 256MB){throw 'Update archive exceeds size limit'}
 $zip=[IO.Compression.ZipFile]::OpenRead($Archive)
 try {
  if($zip.Entries.Count -gt 12000){throw 'Too many update archive entries'}
  $seen=@{};$total=0L
  # Validate the complete archive before writing the first file.
  foreach($entry in $zip.Entries){
   $name=$entry.FullName.Replace('\','/');$relative=$name.TrimEnd('/')
   $target=Get-LamynusSafeFile $Root $relative
   foreach($component in $relative.Split('/')){
    if($component.IndexOfAny([IO.Path]::GetInvalidFileNameChars()) -ge 0 -or $component.TrimEnd('.',' ') -cne $component -or $component -match '^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\.|$)'){throw 'Invalid Windows archive filename'}
   }
   if($seen.ContainsKey($relative.ToLowerInvariant())){throw 'Duplicate update archive path'};$seen[$relative.ToLowerInvariant()]=$true
   if(($entry.ExternalAttributes -band 0x400) -ne 0 -or (($entry.ExternalAttributes -shr 16) -band 0xF000) -eq 0xA000){throw 'Linked archive entry is unsupported'}
   $total+=$entry.Length;if($total -gt 1GB){throw 'Expanded update exceeds size limit'}
  }
  [IO.Directory]::CreateDirectory($Root)|Out-Null
  foreach($entry in $zip.Entries){
   if($Progress){&$Progress 'Extracting verified update...'}
   $name=$entry.FullName.Replace('\','/');$target=Get-LamynusSafeFile $Root $name.TrimEnd('/')
   if($name.EndsWith('/')){[IO.Directory]::CreateDirectory($target)|Out-Null;continue}
   [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))|Out-Null
   [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$target,$false)
  }
 } finally{$zip.Dispose()}
}
function Get-LamynusUpdateBundle($Update,[string]$Cache,[scriptblock]$Progress=$null) {
 Assert-LamynusUpdate $Update
 $folder=Join-Path $Cache ('updates/'+[guid]::NewGuid().ToString('N'));Assert-LamynusPlainPath $folder
 [IO.Directory]::CreateDirectory($folder)|Out-Null
 $checksum=Join-Path $folder 'SHA256SUMS.txt';$archive=Join-Path $folder $Update.asset_name
 Save-LamynusReleaseAsset $Update.checksum_url $checksum 65536 $Progress
 $matches=@([IO.File]::ReadAllLines($checksum)|Where-Object{$_ -cmatch ('^[a-f0-9]{64}  '+[regex]::Escape($Update.asset_name)+'$')})
 if($matches.Count -ne 1){throw 'Release checksum does not identify exactly one launcher archive'}
 Save-LamynusReleaseAsset $Update.download_url $archive 256MB $Progress
 $expected=$matches[0].Substring(0,64);$hash=Get-LamynusHash $archive
 if($hash -cne $expected -or ($Update.digest -and $Update.digest -cne ('sha256:'+$hash))){throw 'Downloaded release checksum mismatch; installation was not changed'}
 $bundle=Join-Path $folder 'bundle';Expand-LamynusUpdateArchive $archive $bundle $Progress
 $manifest=Read-LamynusManifest (Join-Path $bundle 'launcher-manifest.json')
 if($manifest.version -cne $Update.version -or [int]$manifest.launcher_revision -ne $Update.revision){throw 'Downloaded manifest does not match the selected release'}
 # Check every payload and bootstrap byte before asking the user to close Lamynus.
 foreach($row in $manifest.files){$file=Get-LamynusSafeFile (Join-Path $bundle 'Lamynus') $row.path;if(-not [IO.File]::Exists($file) -or (Get-LamynusHash $file) -cne $row.sha256){throw 'Downloaded plugin file is damaged'}}
 foreach($name in @('Start-Lamynus.ps1','Start-Lamynus.cmd','Start-Lamynus.FCMacro','Lamynus.ico','README.md')){
  $rows=@($manifest.launcher_files|Where-Object{$_.path -ceq $name});$file=Get-LamynusSafeFile $bundle $name
  if($rows.Count -ne 1 -or (Get-LamynusHash $file) -cne $rows[0].sha256){throw 'Downloaded launcher file is damaged'}
 }
 return $bundle
}
function Install-LamynusUpdateBundle([string]$Bundle,$Update,[string]$Cache,[string]$HostExecutable) {
 Assert-LamynusUpdate $Update
 $lamynusUserRoot=[IO.Path]::GetDirectoryName([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($Cache)))
 $lockHash=[BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($lamynusUserRoot.ToLowerInvariant()))).Replace('-','')
 $mutex=New-Object Threading.Mutex($false,('Local\LAMYNUS-Launcher-'+$lockHash));$locked=$false
 try{
  $locked=$mutex.WaitOne(0);if(-not $locked){throw 'Another Lamynus launcher is running; please retry the update'}
  $oldPath=Join-Path $Cache 'launcher-manifest.json'
  if([IO.File]::Exists($oldPath)){
   $current=Read-LamynusManifest $oldPath
   $order=Compare-LamynusVersion (ConvertTo-LamynusVersion $current.version) (ConvertTo-LamynusVersion $Update.version)
   if($order -gt 0 -or ($order -eq 0 -and [int]$current.launcher_revision -gt $Update.revision)){throw 'A newer version is already installed; downgrade refused'}
  }
  $manifest=Read-LamynusManifest (Join-Path $Bundle 'launcher-manifest.json')
  if($manifest.version -cne $Update.version -or [int]$manifest.launcher_revision -ne $Update.revision){throw 'Update version changed before installation'}
  return Invoke-LamynusBundleInstall $Bundle $lamynusUserRoot $Cache $HostExecutable
 }finally{if($locked){$mutex.ReleaseMutex()};$mutex.Dispose()}
}
function Start-LamynusUpdatedHost([string]$Cache,[string]$HostExecutable) {
 $lamynusUserRoot=[IO.Path]::GetDirectoryName([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($Cache)))
 $powershell=Join-Path $env:SystemRoot 'System32/WindowsPowerShell/v1.0/powershell.exe'
 $arguments='-NoLogo -NoProfile -ExecutionPolicy Bypass -File "'+(Join-Path $Cache 'Start-Lamynus.ps1')+'" -Installed -SkipUpdateCheck -FreeCADPath "'+$HostExecutable+'" -UserHome "'+$lamynusUserRoot+'"'
 Start-Process $powershell -ArgumentList $arguments -WindowStyle Hidden|Out-Null
}
function Invoke-LamynusUpdate($Update,[string]$Cache,[string]$HostExecutable) {
 Add-Type -AssemblyName System.Windows.Forms
 $form=New-Object Windows.Forms.Form;$form.Text='Updating Lamynus';$form.ClientSize=New-Object Drawing.Size(470,145)
 $form.StartPosition='CenterScreen';$form.FormBorderStyle='FixedDialog';$form.MaximizeBox=$false;$form.MinimizeBox=$false
 $label=New-Object Windows.Forms.Label;$label.Location=New-Object Drawing.Point(18,18);$label.Size=New-Object Drawing.Size(434,70);$form.Controls.Add($label)
 $cancel=New-Object Windows.Forms.Button;$cancel.Text='Cancel';$cancel.Location=New-Object Drawing.Point(350,100);$form.Controls.Add($cancel)
 $state=@{cancelled=$false};$cancel.Add_Click({$state.cancelled=$true}.GetNewClosure())
 $form.Add_FormClosing({$state.cancelled=$true}.GetNewClosure());$form.Show()
 $progress={param($message) $label.Text=$message;[Windows.Forms.Application]::DoEvents();if($state.cancelled){throw [OperationCanceledException]::new('Update cancelled; installed version was retained')}}.GetNewClosure()
 try{
  $lamynusUserRoot=[IO.Path]::GetDirectoryName([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($Cache)))
  if(-not $HostExecutable){$HostExecutable=Get-LamynusHost '' $lamynusUserRoot}
  $bundle=Get-LamynusUpdateBundle $Update $Cache $progress
  $native=Join-Path $lamynusUserRoot 'v1-1/Mod/Lamynus/bin/LamynusGui.pyd'
  $destination=Join-Path $lamynusUserRoot 'v1-1/Mod/Lamynus'
  $deadline=[DateTime]::UtcNow.AddMinutes(30)
  while([IO.Directory]::Exists($destination) -and @(Get-LamynusRunningFreeCAD $HostExecutable $native).Count){
   &$progress 'Download verified. Save your work and close Lamynus / FreeCAD. Installation and reopening will follow automatically.'
   if([DateTime]::UtcNow -gt $deadline){throw 'Update wait timed out; installed version was retained. Retry on the next Lamynus launch.'}
   Start-Sleep -Milliseconds 250
  }
  &$progress 'Installing verified update...';$cancel.Enabled=$false;$form.ControlBox=$false
  $receipt=Install-LamynusUpdateBundle $bundle $Update $Cache $HostExecutable
  Start-LamynusUpdatedHost $Cache $HostExecutable
  return [pscustomobject]@{status='installed';version=$Update.version;revision=$Update.revision;backup=$receipt.backup}
 }finally{$form.Dispose()}
}
function Invoke-LamynusUpdateCheck([string]$Cache,[string]$CurrentVersion,[int]$CurrentRevision,[bool]$Silent,[string]$HostExecutable='') {
 $hash=Get-LamynusHash (Join-Path $Cache 'Start-Lamynus.ps1')
 $mutex=New-Object Threading.Mutex($false,('Local\LAMYNUS-Update-'+$hash));$locked=$false
 try {
  $locked=$mutex.WaitOne(0);if(-not $locked){return [pscustomobject]@{status='busy'}}
  $path=Join-Path $Cache 'update-check.json'
  $result=[ordered]@{checked_at=[DateTime]::UtcNow.ToString('o');current_version=$CurrentVersion;current_revision=$CurrentRevision;status='current';update=$null}
  try {
   $update=Find-LamynusUpdate (Get-LamynusReleaseFeed) $CurrentVersion $CurrentRevision
   if($update){
    $result.status='available';$result.update=$update
    if(-not $Silent -and (Show-LamynusUpdate $update) -eq 'Update'){$result.install=Invoke-LamynusUpdate $update $Cache $HostExecutable;$result.status='installed'}
   }
  } catch {
   $result.status=if($result.update){'update-failed'}else{'unavailable'};$result.error=$_.Exception.Message
   if(-not $Silent -and $result.update){Add-Type -AssemblyName System.Windows.Forms;[Windows.Forms.MessageBox]::Show($result.error,'Lamynus update',[Windows.Forms.MessageBoxButtons]::OK,[Windows.Forms.MessageBoxIcon]::Warning)|Out-Null}
  }
  [IO.File]::WriteAllText($path,($result|ConvertTo-Json -Depth 5))
  return [pscustomobject]$result
 } finally{if($locked){$mutex.ReleaseMutex()};$mutex.Dispose()}
}
function Start-Lamynus {
 $customHome=[bool]$UserHome
 $lamynusUserRoot=if($customHome){[IO.Path]::GetFullPath($UserHome)}else{Join-Path ([Environment]::GetFolderPath('ApplicationData')) 'FreeCAD'}
 [IO.Directory]::CreateDirectory($lamynusUserRoot)|Out-Null
 $cache=Join-Path $lamynusUserRoot 'v1-1/Lamynus-launcher';Assert-LamynusPlainPath $cache;[IO.Directory]::CreateDirectory($cache)|Out-Null
 $script:LamynusLog=Join-Path $cache 'launcher.log'
 if($CheckUpdatesOnly){
  $manifest=Read-LamynusManifest (Join-Path $cache 'launcher-manifest.json')
  $revision=if($manifest.launcher_revision){[int]$manifest.launcher_revision}else{1}
  Invoke-LamynusUpdateCheck $cache $manifest.version $revision ([bool]$NoDialogs) $FreeCADPath|Out-Null
  return
 }
 $lockHash=[BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($lamynusUserRoot.ToLowerInvariant()))).Replace('-','')
 $mutex=New-Object Threading.Mutex($false,('Local\LAMYNUS-Launcher-'+$lockHash));$locked=$false
 try {
  $locked=$mutex.WaitOne(0);if(-not $locked){throw 'Another Lamynus launcher is already running'}
  $hostExe=Get-LamynusHost $FreeCADPath $lamynusUserRoot
  $destination=Join-Path $lamynusUserRoot 'v1-1/Mod/Lamynus'
  if($Installed){
   $manifest=Read-LamynusManifest (Join-Path $cache 'launcher-manifest.json')
   foreach($row in $manifest.files){$file=Get-LamynusSafeFile $destination $row.path;if(-not [IO.File]::Exists($file) -or (Get-LamynusHash $file) -ne $row.sha256){throw 'Lamynus installation is incomplete. Run Start-Lamynus.cmd from the downloaded bundle again.'}}
   $status='already installed'
  } else {
   $install=Invoke-LamynusBundleInstall $BundleRoot $lamynusUserRoot $cache $hostExe
   $status=if($install.updated){'installed/updated'}else{'up to date'}
  }
  if(-not $NoShortcut -and -not $Installed){
   $shortcut=New-LamynusShortcut $cache $DesktopPath $hostExe $lamynusUserRoot $customHome
   $menuShortcut=New-LamynusStartMenuShortcut $cache $StartMenuPath $hostExe $lamynusUserRoot $customHome
   Write-Host "Desktop: $shortcut";Write-Host "Start Menu: $menuShortcut"
  }
  [IO.File]::AppendAllText($script:LamynusLog,([DateTime]::Now.ToString('s')+' Lamynus '+$status+'; '+$destination+[Environment]::NewLine))
  Write-Host "Lamynus $status."
  if($InstallOnly){return}
  foreach($key in @('PYTHONHOME','PYTHONPATH','QT_PLUGIN_PATH','QT_QPA_PLATFORM_PLUGIN_PATH')){[Environment]::SetEnvironmentVariable($key,$null,'Process')}
  $env:PATH=[IO.Path]::GetDirectoryName($hostExe)+';'+$env:SystemRoot+'\System32;'+$env:SystemRoot
  if($customHome){$env:FREECAD_USER_HOME=Join-Path $lamynusUserRoot 'v1-1'}else{[Environment]::SetEnvironmentVariable('FREECAD_USER_HOME',$null,'Process')}
  $env:LAMYNUS_LAUNCH_REPORT=Join-Path $cache ('start-'+[guid]::NewGuid().ToString('N')+'.json')
  $macro=Join-Path $cache 'Start-Lamynus.FCMacro'
  $style=if($env:LAMYNUS_LAUNCH_TEST_HIDDEN -eq '1'){'Hidden'}else{'Normal'}
  $process=Start-Process -FilePath $hostExe -ArgumentList ('"'+$macro+'"') -WorkingDirectory ([IO.Path]::GetDirectoryName($hostExe)) -WindowStyle $style -PassThru
  Write-Host "Opening Lamynus. PID=$($process.Id)"
  [IO.File]::AppendAllText($script:LamynusLog,('PID='+$process.Id+'; startup report='+$env:LAMYNUS_LAUNCH_REPORT+[Environment]::NewLine))
  if(-not $SkipUpdateCheck){
   try {
    $powershell=Join-Path $env:SystemRoot 'System32/WindowsPowerShell/v1.0/powershell.exe'
    $arguments='-NoLogo -NoProfile -ExecutionPolicy Bypass -File "'+(Join-Path $cache 'Start-Lamynus.ps1')+'" -CheckUpdatesOnly -FreeCADPath "'+$hostExe+'"'
    if($customHome){$arguments+=' -UserHome "'+$lamynusUserRoot+'"'}
    if($NoDialogs){$arguments+=' -NoDialogs'}
    Start-Process $powershell -ArgumentList $arguments -WindowStyle Hidden|Out-Null
   } catch {[IO.File]::AppendAllText($script:LamynusLog,('Update check could not start: '+$_.Exception.Message+[Environment]::NewLine))}
  }
 } finally{if($locked){$mutex.ReleaseMutex()};$mutex.Dispose()}
}
if($MyInvocation.InvocationName -ne '.'){
 try{Start-Lamynus}catch{
  $message=$_.Exception.Message
  if($script:LamynusLog){[IO.File]::AppendAllText($script:LamynusLog,([DateTime]::Now.ToString('s')+' ERROR '+$message+[Environment]::NewLine))}
  Write-Host ('Lamynus launcher: '+$message) -ForegroundColor Red
  if(-not $NoDialogs -and -not $CheckUpdatesOnly){Add-Type -AssemblyName System.Windows.Forms;[Windows.Forms.MessageBox]::Show($message,'Lamynus',[Windows.Forms.MessageBoxButtons]::OK,[Windows.Forms.MessageBoxIcon]::Warning)|Out-Null}
  exit 1
 }
}
