@echo off
setlocal
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install-mod.ps1" %*
exit /b %ERRORLEVEL%
