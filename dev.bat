@echo off
rem One-step launcher for the Tauri dev build (Vite + Rust backend).
setlocal
cd /d "%~dp0"

rem Rust crates like `ring` need the MSVC compiler; load it if cl.exe isn't on PATH.
where cl >nul 2>nul || call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul

rem Use port 5173 if free; otherwise fall back to 5174 (another project's Vite often holds 5173).
netstat -ano | findstr /R /C:":5173 .*LISTENING" >nul
if errorlevel 1 (
  npm run tauri dev
) else (
  echo Port 5173 is busy - using 5174
  > "%TEMP%\tv-time-dev-port.json" echo {"build":{"devUrl":"http://localhost:5174","beforeDevCommand":"npm run dev -- --port 5174 --strictPort"}}
  npm run tauri dev -- --config "%TEMP%\tv-time-dev-port.json"
)
