@echo off
chcp 65001 >nul
setlocal EnableExtensions
title VeilleCourrier - compilation du .EXE
cd /d "%~dp0"

echo ============================================================
echo   VeilleCourrier - compilation de VeilleCourrier.exe
echo ============================================================
echo.

where cargo >nul 2>&1
if errorlevel 1 (
  echo [ERREUR] Rust ^(cargo^) est introuvable.
  echo          Installez Rust depuis https://rustup.rs puis rouvrez cette fenetre.
  goto :echec
)

rem --- Outils Visual Studio (rc.exe, link.exe) si absents du PATH ---
where rc.exe >nul 2>&1
if errorlevel 1 call :charger_vs

echo [1/3] Verification de Rust...
cargo --version
rustc --version
echo.

echo [2/3] Compilation en mode release (5 a 15 min la premiere fois)...
cargo build --release
if errorlevel 1 (
  echo.
  echo [ERREUR] La compilation a echoue. Voir les messages ci-dessus.
  echo          Si "rc.exe" est introuvable : Visual Studio Installer ^> composant "SDK Windows 10/11".
  goto :echec
)

if not exist "target\release\VeilleCourrier.exe" (
  echo [ERREUR] target\release\VeilleCourrier.exe absent apres compilation.
  goto :echec
)

echo.
echo [3/3] Tests automatiques...
cargo test --release
if errorlevel 1 (
  echo [ATTENTION] Des tests ont echoue : l'exe est produit mais verifiez les messages.
)

if not exist "dist" mkdir "dist"
copy /y "target\release\VeilleCourrier.exe" "dist\VeilleCourrier.exe" >nul

echo.
echo ============================================================
echo   OK : dist\VeilleCourrier.exe
echo   (copie de target\release\VeilleCourrier.exe)
echo ============================================================
for %%F in ("dist\VeilleCourrier.exe") do echo   Taille : %%~zF octets
echo.
if /i "%~1"=="/nopause" exit /b 0
pause
exit /b 0

:charger_vs
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" exit /b 0
for /f "usebackq delims=" %%I in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSDIR=%%I"
if defined VSDIR if exist "%VSDIR%\VC\Auxiliary\Build\vcvars64.bat" (
  echo Chargement de l'environnement Visual Studio x64...
  call "%VSDIR%\VC\Auxiliary\Build\vcvars64.bat" >nul
)
exit /b 0

:echec
echo.
if /i "%~1"=="/nopause" exit /b 1
pause
exit /b 1
