@echo off
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
set "PATH=H:\FreeCAD-src\.pixi\envs\default\Library\bin;H:\FreeCAD-src\.pixi\envs\default;C:\Users\nguye\.cargo\bin;%PATH%"
cd /d H:\FreeCAD-src
cmake -S build/lamynus-dev -B build/lamynus-preservation -G Ninja -DCMAKE_C_COMPILER=cl -DCMAKE_CXX_COMPILER=cl -DCMAKE_BUILD_TYPE=RelWithDebInfo -DFREECAD_SOURCE_DIR=H:/FreeCAD-src -DFREECAD_SDK_BUILD=H:/FreeCAD-src/build/3dm-preservation-sdk -DLAMYNUS_RUNTIME_ROOT=H:/FreeCAD-src/build/lamynus-ui-3dm-gil-sdk -DFREECAD_DEPENDENCY_PREFIX=H:/FreeCAD-src/.pixi/envs/default/Library -DCMAKE_PREFIX_PATH=H:/FreeCAD-src/.pixi/envs/default/Library -DFETCHCONTENT_SOURCE_DIR_LAMYNUS_OPENNURBS=H:/FreeCAD-src/build/dependencies/opennurbs
if errorlevel 1 exit /b 1
cmake --build build/lamynus-preservation --target LamynusGui --parallel 20
exit /b %errorlevel%
