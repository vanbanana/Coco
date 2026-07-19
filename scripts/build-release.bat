@echo off
REM Coco release build script (Windows)
REM Usage: double-click or run scripts\build-release.bat from cmd
REM Output: target\release\bundle\nsis\Coco_1.0.0_x64-setup.exe

setlocal

REM Initialize MSVC env so cargo finds correct link.exe and Windows SDK
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 (
    echo [ERROR] vcvars64.bat init failed, check VS 2022 install
    exit /b 1
)

REM Put cargo (installed by rustup) on PATH
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

REM cd to the Tauri app folder (must contain tauri.conf.json)
cd /d "%~dp0\..\crates\app"
if errorlevel 1 (
    echo [ERROR] cannot cd to crates\app
    exit /b 1
)

echo [INFO] starting cargo tauri build ...
cargo tauri build
if errorlevel 1 (
    echo [ERROR] build failed
    exit /b 1
)

echo.
echo [OK] build done, installer at:
echo     %~dp0\..\target\release\bundle\nsis\Coco_1.0.0_x64-setup.exe
endlocal
