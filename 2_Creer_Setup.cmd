@echo off
chcp 65001 >nul
setlocal EnableExtensions
title VeilleCourrier - creation du setup
cd /d "%~dp0"

echo ============================================================
echo   VeilleCourrier - creation du programme d'installation
echo ============================================================
echo.

rem --- 1. L'exe doit exister (sinon on le compile) ---
if not exist "target\release\VeilleCourrier.exe" (
  echo L'exe n'existe pas encore : lancement de la compilation...
  call "%~dp01_Compiler_EXE.cmd" /nopause
  if errorlevel 1 goto :echec
)

rem --- 2. Documentation PDF ---
if not exist "docs\pdf\VeilleCourrier_Documentation_FR.pdf" (
  echo [ERREUR] docs\pdf\VeilleCourrier_Documentation_FR.pdf manquant.
  goto :echec
)
if not exist "docs\pdf\VeilleCourrier_Documentation_EN.pdf" (
  echo [ERREUR] docs\pdf\VeilleCourrier_Documentation_EN.pdf manquant.
  goto :echec
)

rem --- 3. Recherche du compilateur Inno Setup (ISCC.exe) ---
set "ISCC="
for %%P in (
  "%ProgramFiles(x86)%\Inno Setup 7\ISCC.exe"
  "%ProgramFiles%\Inno Setup 7\ISCC.exe"
  "%LOCALAPPDATA%\Programs\Inno Setup 7\ISCC.exe"
  "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
  "%ProgramFiles%\Inno Setup 6\ISCC.exe"
  "%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe"
) do if not defined ISCC if exist %%P set "ISCC=%%~P"
if not defined ISCC for /f "delims=" %%I in ('where ISCC.exe 2^>nul') do if not defined ISCC set "ISCC=%%I"
if not defined ISCC (
  echo [ERREUR] ISCC.exe ^(Inno Setup^) introuvable.
  echo          Installez Inno Setup ou ajoutez son dossier au PATH.
  goto :echec
)
echo Inno Setup : "%ISCC%"
echo.

rem --- 4. Compilation du setup ---
"%ISCC%" /Q "installateur\VeilleCourrier.iss"
if errorlevel 1 (
  echo.
  echo [ERREUR] Inno Setup a signale une erreur. Relancez sans /Q pour le detail :
  echo          "%ISCC%" "installateur\VeilleCourrier.iss"
  goto :echec
)

set "SETUP=installateur\sortie\VeilleCourrier-1.1.1-setup.exe"
if not exist "%SETUP%" (
  echo [ERREUR] %SETUP% introuvable.
  goto :echec
)
if not exist "dist" mkdir "dist"
copy /y "%SETUP%" "dist\" >nul

echo.
echo ============================================================
echo   OK : dist\VeilleCourrier-1.1.1-setup.exe
echo   Installation silencieuse possible :
echo   VeilleCourrier-1.1.1-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
echo ============================================================
start "" explorer.exe "%~dp0dist"
echo.
pause
exit /b 0

:echec
echo.
pause
exit /b 1
