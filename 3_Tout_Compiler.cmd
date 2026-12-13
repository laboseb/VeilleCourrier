@echo off
chcp 65001 >nul
cd /d "%~dp0"
call "%~dp01_Compiler_EXE.cmd" /nopause
if errorlevel 1 (pause & exit /b 1)
call "%~dp02_Creer_Setup.cmd"
