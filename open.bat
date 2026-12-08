@echo off
rem Starts Avalon from source (development mode, picks up every change).
rem The console runs minimized; closing it also closes Avalon.
cd /d "%~dp0"
if not exist node_modules call npm install
start "Avalon" /min cmd /c npm run dev
