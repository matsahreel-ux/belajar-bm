@echo off
chcp 65001 >nul
title Belajar Bahasa Melayu
if not exist "%APPDATA%\BelajarBM" mkdir "%APPDATA%\BelajarBM"
cd /d "%APPDATA%\BelajarBM"
"%~dp0belajar_bm.exe"
