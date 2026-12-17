@echo off
setlocal
cd /d "%~dp0"
cargo build --release --locked
if errorlevel 1 (
    echo Build failed.
    pause
    exit /b 1
)
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=target"
for %%F in ("%CARGO_TARGET_DIR%\release\world_hello.exe") do (
    if exist "%%~fF" echo %%~fF  [%%~zF bytes]
)
pause
