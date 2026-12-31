$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'rhino5_probe_registry.ps1')
$probe='H:/FreeCAD-src/build/lamynus-layer-edits/tests/bin/Rhino5LayerCommandProbe.rhp'
$commands=@{}
foreach($name in @('LamynusLayerApiPrepareFixture','LamynusLayerApiApplyProbe','LamynusLayerApiFailLayerProbe','LamynusLayerApiFailGeometryProbe','LamynusLayerApiSample')){$commands[$name]='2;'+$name}
$facts=@{name='Lamynus Layer API Command Probe';dotnet=1;type=16;filename=$probe;subkeys=@('CommandList','PlugIn');commands=$commands}
if(-not(Test-LamynusProbeRegistryFacts $facts $probe)){throw 'Exact diagnostic registration rejected'}
$facts.filename='C:/user/other.rhp'
if(Test-LamynusProbeRegistryFacts $facts $probe){throw 'Foreign plugin path accepted'}
$facts.filename=$probe;$facts.name='Matrix'
if(Test-LamynusProbeRegistryFacts $facts $probe){throw 'Foreign plugin name accepted'}
$facts.name='Lamynus Layer API Command Probe';$facts.subkeys+=@('Unknown')
if(Test-LamynusProbeRegistryFacts $facts $probe){throw 'Augmented registry subtree accepted'}
$facts.subkeys=@('CommandList','PlugIn');$facts.commands.ForeignCommand='2;ForeignCommand'
if(Test-LamynusProbeRegistryFacts $facts $probe){throw 'Unexpected native command accepted'}
$facts.commands.Remove('ForeignCommand');$facts.commands.LamynusLayerApiSample='2;WrongCommand'
if(Test-LamynusProbeRegistryFacts $facts $probe){throw 'Wrong command registration accepted'}
Write-Output 'Registry ownership guard PASS6; no registry mutation or native runtime acceptance.'

$direct=[IO.Path]::GetFullPath('H:/FreeCAD-src/build/lamynus-layer-edits/tests/bin/current/Rhino5LayerCurrentProbe.rhp')
$directCommands=@{}
foreach($suffix in @('PrepareFixture','ApplyProbe','FailLayerProbe','FailGeometryProbe','Sample','Cleanup')){$name='LamynusLayerDirectApi'+$suffix;$directCommands[$name]='2;'+$name}
$directFacts=@{name='Lamynus Matrix Current Session Probe';dotnet=1;type=16;filename=$direct;subkeys=@('CommandList','PlugIn');commands=$directCommands}
if(-not(Test-LamynusProbeRegistryFacts $directFacts $direct 'Lamynus Matrix Current Session Probe' 'LamynusLayerDirectApi' -CleanupCommand)){throw 'Exact current diagnostic registration rejected'}
$directFacts.commands.Remove('LamynusLayerDirectApiCleanup')
if(Test-LamynusProbeRegistryFacts $directFacts $direct 'Lamynus Matrix Current Session Probe' 'LamynusLayerDirectApi' -CleanupCommand){throw 'Current diagnostic without cleanup accepted'}
$directFacts.commands.LamynusLayerDirectApiCleanup='2;LamynusLayerDirectApiCleanup';$directFacts.filename=$probe
if(Test-LamynusProbeRegistryFacts $directFacts $direct 'Lamynus Matrix Current Session Probe' 'LamynusLayerDirectApi' -CleanupCommand){throw 'Isolated binary accepted as current diagnostic'}
Write-Output 'Current-session registry ownership guard PASS3; no registry mutation or native runtime acceptance.'
