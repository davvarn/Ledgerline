@echo off
cd /d "%~dp0"
if exist "target\release\ledgerline.exe" (
    "target\release\ledgerline.exe"
) else (
    echo Building Ledgerline...
    cargo build --release
    if %errorlevel% equ 0 (
        "target\release\ledgerline.exe"
    ) else (
        pause
    )
)
