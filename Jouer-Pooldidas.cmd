@echo off
rem Pooldidas : double-clic pour jouer, avec le menu F4 actif. La premiere fois, choisis le dossier de ton jeu.
rem Autre dossier du jeu : Jouer-Pooldidas.cmd -Changer
title Pooldidas
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\jouer-pooldidas.ps1" %*
pause
