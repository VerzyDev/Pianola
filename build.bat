@echo off
setlocal
cd /d "%~dp0src-tauri"

:checkrunning
tasklist /fi "imagename eq Pianola.exe" | find /i "Pianola.exe" >nul
if not errorlevel 1 (
  echo O Pianola esta aberto. Feche ele e aperte qualquer tecla para continuar.
  pause >nul
  goto :checkrunning
)

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust nao encontrado. Instale em https://rustup.rs
  pause
  exit /b 1
)

cargo tauri --version >nul 2>nul
if errorlevel 1 (
  echo Instalando o tauri-cli, so precisa fazer isso uma vez...
  cargo install tauri-cli --version "^2" --locked
  if errorlevel 1 goto :fail
)

echo Compilando o Pianola e gerando o instalador, isso pode levar alguns minutos...
cargo tauri build
if errorlevel 1 goto :fail

set "DIST=%~dp0dist"
if not exist "%DIST%" mkdir "%DIST%"
copy /y "target\release\pianola.exe" "%DIST%\Pianola.exe" >nul || goto :fail
for %%F in ("target\release\bundle\nsis\*-setup.exe") do copy /y "%%F" "%DIST%\Pianola-Setup.exe" >nul || goto :fail

echo.
echo Pronto!
echo   Para voce usar:              %DIST%\Pianola.exe
echo   Para passar para os players: %DIST%\Pianola-Setup.exe
pause
exit /b 0

:fail
echo.
echo Falha na compilacao.
pause
exit /b 1
