@echo off
setlocal enabledelayedexpansion
echo === Villain Wear Drop-In Installer (VODKA / Tequila / LARP / Jaxe) ===
echo Author: Villain (https://github.com/Villain-GH) - GPL-3.0-or-later
echo.

set "TARGET=%~1"
if "%TARGET%"=="" set /p "TARGET=Enter your launcher mods folder (or bin folder where vodka.exe / tequila.exe / larp.exe lives): "
set "TARGET=%TARGET:"=%"
if "%TARGET:~-1%"=="\" set "TARGET=%TARGET:~0,-1%"

if not exist "%TARGET%" (
    echo ERROR: Folder "%TARGET%" does not exist.
    pause
    exit /b 1
)

rem If the user pointed at the bin/launcher folder, install into its mods\ subfolder
set "BIN_DIR="
for %%E in (vodka.exe bin.vodka.exe tequila.exe larp.exe jaxe.exe) do (
    if exist "%TARGET%\%%E" (
        set "BIN_DIR=%TARGET%"
        set "TARGET=%TARGET%\mods"
    )
)
if not exist "%TARGET%" mkdir "%TARGET%" || (
    echo ERROR: Could not create "%TARGET%".
    pause
    exit /b 1
)

if defined BIN_DIR (
    if exist "%BIN_DIR%\winmm.dll" (
        echo.
        echo NOTE: Found an existing "%BIN_DIR%\winmm.dll".
        echo If that winmm.dll is from an older Villain Wear install, delete it so Villain Wear does not load twice.
        echo If it belongs to another modloader ^(ASI loader / Pandamart / etc.^), leave it alone!
        echo.
    )
)

echo Installing villain-wear.dll and docs to "%TARGET%"...
copy /y "%~dp0villain-wear.dll" "%TARGET%\villain-wear.dll" >nul || (
    echo ERROR: Failed to copy villain-wear.dll. Make sure the game is closed.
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
set /p "DL_ASSETS=Download Villain Wear optional assets pack (meshpatch + wear styles + card captures) now? [Y/n]: "
if /i not "%DL_ASSETS%"=="n" if /i not "%DL_ASSETS%"=="no" (
    call "%TARGET%\download-assets.bat" "%TARGET%"
) else (
    echo Skipped asset download. You can run download-assets.bat in "%TARGET%" later.
)

echo.
echo Done! Installed to "%TARGET%\villain-wear.dll".
echo Press F3 or hold RB + press D-pad Left in game to open Villain Wear.
pause
