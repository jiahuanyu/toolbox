@echo off
setlocal

set "ROOT=%~dp0.."
set "VSWHERE=C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe"

if not exist "%VSWHERE%" (
  echo Visual Studio Build Tools locator was not found.
  exit /b 1
)

for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALL=%%i"

if not defined VSINSTALL (
  echo Visual Studio C++ Build Tools were not found.
  exit /b 1
)

call "%VSINSTALL%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64
if errorlevel 1 exit /b %errorlevel%

set "CARGO_HOME=%ROOT%\.cargo-local"
set "RUSTUP_HOME=%ROOT%\.rustup-local"
set "RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc"
set "PATH=%CARGO_HOME%\bin;%PATH%"

if not defined TOOLBOX_CONVERTER (
  if exist "%ROOT%\converter\dist\toolbox-converter.exe" (
    set "TOOLBOX_CONVERTER=%ROOT%\converter\dist\toolbox-converter.exe"
  ) else if exist "%ROOT%\binaries\toolbox-converter-x86_64-pc-windows-msvc.exe" (
    set "TOOLBOX_CONVERTER=%ROOT%\binaries\toolbox-converter-x86_64-pc-windows-msvc.exe"
  )
)

cd /d "%ROOT%"
cargo run
