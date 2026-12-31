@echo off
rem Run the built standalone Lamynus shell with its OCCT/TBB/jemalloc runtime on PATH.
rem
rem The executable links the OCCT DLLs dynamically, so Explorer/double-click has no way to find
rem TKernel.dll and the rest unless they sit beside lamynus.exe. This script is the source-tree way to
rem start it:  tools\run-lamynus.cmd            (new document)
rem            tools\run-lamynus.cmd --ui x.lamx (open a document)
rem
rem The runtime comes from the local OCCT SDK cache; nothing is downloaded.

setlocal
cd /d "%~dp0.."

set "SDK=%CD%\build\standalone-deps\occt-8.0.1-sdk"
set "TBB=%CD%\build\standalone-deps\occt-8.0.1-3rdparty\3rdparty-vc14-64\tbb-2021.13.0-x64"
set "JEMALLOC=%CD%\build\standalone-deps\occt-8.0.1-3rdparty\3rdparty-vc14-64\jemalloc-vc14-64"

if not exist "%SDK%\bin\TKernel.dll" (
    echo [Lamynus] OCCT runtime not found at %SDK%\bin
    exit /b 1
)

set "PATH=%SDK%\bin;%TBB%\bin;%JEMALLOC%\bin;%PATH%"
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%CD%\target"

if not exist "%CARGO_TARGET_DIR%\release\lamynus.exe" (
    echo [Lamynus] %CARGO_TARGET_DIR%\release\lamynus.exe not found.
    echo [Lamynus] build it first:  python tools\cargo_logged.py build --release -p lamynus-app --bin lamynus -j 2
    exit /b 1
)

"%CARGO_TARGET_DIR%\release\lamynus.exe" %*
exit /b %errorlevel%
