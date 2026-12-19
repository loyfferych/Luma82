@echo off
setlocal
cd /d "%~dp0" || exit /b 1
if /I "%VSCMD_ARG_TGT_ARCH%"=="x64" goto build
set "FINDER=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%FINDER%" goto missing
for /f "tokens=*" %%I in ('"%FINDER%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath') do set "LUMA_VS=%%I"
if not defined LUMA_VS goto missing
call "%LUMA_VS%\VC\Auxiliary\Build\vcvars64.bat" || exit /b 1
:build
where cl.exe >nul || goto missing
where rc.exe >nul || goto missing
rustc -vV | findstr /C:"host: x86_64-pc-windows-msvc" >nul || goto rust
set "CARGO_TARGET_DIR=%CD%\target"
set "RUSTFLAGS=-C target-feature=+crt-static"
cargo test --locked --offline --release || exit /b 1
cargo build --locked --offline --release || exit /b 1
if not exist "target\release\Luma82.exe" exit /b 1
exit /b 0
:missing
echo Use the x64 Native Tools Command Prompt with MSVC and the Windows SDK installed.
exit /b 1
:rust
echo Install Rust for x86_64-pc-windows-msvc and make Cargo available on PATH.
exit /b 1
