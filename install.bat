@echo off
setlocal enabledelayedexpansion
echo === Villain Wear + NSFWear Drop-In Installer (Vodka) ===
echo Author: Villain (https://github.com/Villain-GH) - GPL-3.0-or-later
echo.

set "TARGET=%~1"
if "%TARGET%"=="" set /p "TARGET=Enter your Vodka bin folder (where vodka.exe / bin.vodka.exe lives): "
set "TARGET=%TARGET:"=%"
if "%TARGET:~-1%"=="\" set "TARGET=%TARGET:~0,-1%"

if not exist "%TARGET%" (
    echo ERROR: Folder "%TARGET%" does not exist.
    pause
    exit /b 1
)

echo Installing winmm.dll and docs to "%TARGET%"...
copy /y "%~dp0winmm.dll" "%TARGET%\winmm.dll" >nul || (
    echo ERROR: Failed to copy winmm.dll. Make sure the game is closed.
    pause
    exit /b 1
)
copy /y "%~dp0download-assets.bat" "%TARGET%\download-assets.bat" >nul
if exist "%~dp0diagnose.bat" copy /y "%~dp0diagnose.bat" "%TARGET%\diagnose.bat" >nul
for %%F in ("%~dp0VILLAIN-WEAR-README.md" "%~dp0NOTICE.md" "%~dp0NOTICE-Z-ROX.md" "%~dp0SOURCES.md") do (
    if exist "%%F" copy /y "%%F" "%TARGET%\" >nul
)

if exist "%~dp0nsfwear.dll" (
    set /p "INSTALL_NSFW=Install optional NSFWear add-on (nsfwear.dll)? [Y/n]: "
    if /i not "!INSTALL_NSFW!"=="n" if /i not "!INSTALL_NSFW!"=="no" (
        copy /y "%~dp0nsfwear.dll" "%TARGET%\nsfwear.dll" >nul || (
            echo ERROR: Failed to copy nsfwear.dll. Make sure the game is closed and antivirus did not block it.
            pause
            exit /b 1
        )
        echo Installed nsfwear.dll ^(delete it anytime to return to 100%% SFW^).
    ) else (
        echo Skipped nsfwear.dll ^(SFW mode^).
    )
) else (
    echo Note: nsfwear.dll not beside install.bat; installing in 100%% SFW mode.
)

if not exist "%TARGET%\villain-wear-render.txt" (
    copy /y "%~dp0villain-wear-render.txt" "%TARGET%\villain-wear-render.txt" >nul
    echo Created default villain-wear-render.txt.
) else (
    echo Preserved existing villain-wear-render.txt and user saved configs.
)

echo.
set /p "DL_ASSETS=Download Villain Wear optional assets pack (meshpatch + wear styles) now? [Y/n]: "
if /i not "%DL_ASSETS%"=="n" if /i not "%DL_ASSETS%"=="no" (
    call "%TARGET%\download-assets.bat" "%TARGET%"
) else (
    echo Skipped asset download. You can run download-assets.bat in "%TARGET%" later.
)

echo.
echo Done! Press F3 or hold RB + press D-pad Left in game to open Villain Wear.
pause
