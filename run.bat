@echo off
cd /d "%~dp0"
echo Running RemindRest...
echo.
cargo run --locked
pause
