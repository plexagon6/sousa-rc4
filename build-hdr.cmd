@echo off
title Build larp (HDR output fix)
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0build-hdr.ps1"
echo.
pause
