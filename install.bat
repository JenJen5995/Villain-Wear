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
    if not defined BIN_DIR if exist "%TARGET%\%%E" (
        set "BIN_DIR=%TARGET%"
        set "TARGET=%TARGET%\mods"
    )
)
rem If user pointed directly at bin\mods, still check parent bin\ for old winmm.dll
if not defined BIN_DIR (
    for %%P in ("%TARGET%\..") do (
        for %%E in (vodka.exe bin.vodka.exe tequila.exe larp.exe jaxe.exe) do (
            if not defined BIN_DIR if exist "%%~fP\%%E" set "BIN_DIR=%%~fP"
        )
    )
)
if not exist "%TARGET%" mkdir "%TARGET%" || (
    echo ERROR: Could not create "%TARGET%".
    pause
    exit /b 1
)

if defined BIN_DIR (
    if exist "%BIN_DIR%\winmm.dll" (
        set "IS_OLD_VW=0"
        set "WINMM_SHA="
        for /f "skip=1 tokens=1" %%H in ('certutil -hashfile "%BIN_DIR%\winmm.dll" SHA256 2^>nul') do (
            if not defined WINMM_SHA set "WINMM_SHA=%%H"
        )
        set "WINMM_SHA=!WINMM_SHA: =!"
        for %%K in (
            76cddf56b5a561e4670e0eff92897df53c8930d89753c15175eeed8ceb9f0a6d
            b991ad8a41a6c765d6c8ea5ef9104670d38686a50d92ae7f9a928bfb92068d98
            5f7bedad07aeea895a9630fc62aecae1b4417543802055e79d1697013a611d58
            df1ea7285a25c781e2e395328df637e72992458ee3dd9c1e2fc92e16c9db6ba7
            78bee0c5fbf34d12271c5cd1696c1353d006a3b951a6516e0a794dc9c975523b
        ) do (
            if /i "!WINMM_SHA!"=="%%K" set "IS_OLD_VW=1"
        )
        if "!IS_OLD_VW!"=="0" (
            findstr /m /c:"villain-wear-render.txt" "%BIN_DIR%\winmm.dll" >nul 2>&1 && set "IS_OLD_VW=1"
        )
        if "!IS_OLD_VW!"=="1" (
            echo.
            echo WARNING: Verified old Villain Wear winmm.dll in "%BIN_DIR%" ^(SHA-256: !WINMM_SHA!^).
            echo Keeping both winmm.dll and mods\villain-wear.dll will load Villain Wear twice!
            set /p "DEL_OLD=Delete old Villain Wear "%BIN_DIR%\winmm.dll" now? [Y/n]: "
            if /i not "!DEL_OLD!"=="n" if /i not "!DEL_OLD!"=="no" (
                del /f /q "%BIN_DIR%\winmm.dll" && (
                    echo Removed old "%BIN_DIR%\winmm.dll".
                ) || (
                    echo WARNING: Could not delete "%BIN_DIR%\winmm.dll". Close the game and delete it manually.
                )
            )
            echo.
        ) else (
            echo.
            echo NOTE: Found "%BIN_DIR%\winmm.dll" ^(not Villain Wear^). Leaving it untouched!
            echo.
        )
    )
)

echo Installing villain-wear.dll and docs to "%TARGET%"...
copy /y "%~dp0villain-wear.dll" "%TARGET%\villain-wear.dll" >nul || (
    echo ERROR: Failed to copy villain-wear.dll. Make sure the game is closed.
    pause
    exit /b 1
)
rem the release zip has the fur folders beside this file, a copy of the repository has them in mods\villain-wear
set "FURSRC=%~dp0"
if not exist "%FURSRC%villain-wear-meshpatch-fur\index.tsv" set "FURSRC=%~dp0mods\villain-wear\"
rem the fur remesh (HD fursuit fit on both bodies) is read from this folder beside the DLL
if exist "%FURSRC%villain-wear-meshpatch-fur\index.tsv" (
    xcopy /e /i /y /q "%FURSRC%villain-wear-meshpatch-fur" "%TARGET%\villain-wear-meshpatch-fur" >nul || (
        echo ERROR: Failed to copy the villain-wear-meshpatch-fur folder. Make sure the game is closed.
        pause
        exit /b 1
    )
)
rem the female fur copies (fursuits fitted to Lucia) are read from this folder beside the DLL
if exist "%FURSRC%villain-wear-furcopies\copies.tsv" (
    xcopy /e /i /y /q "%FURSRC%villain-wear-furcopies" "%TARGET%\villain-wear-furcopies" >nul || (
        echo ERROR: Failed to copy the villain-wear-furcopies folder. Make sure the game is closed.
        pause
        exit /b 1
    )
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
    findstr /i /r "^[ ]*face_sculpt[ ]*=[ ]*off" "%TARGET%\villain-wear-render.txt" >nul 2>&1 && (
        powershell -NoProfile -ExecutionPolicy Bypass -Command "$p = '%TARGET%\villain-wear-render.txt'; $t = Get-Content -Raw -LiteralPath $p; $u = $t -replace '(?mi)^(\s*face_sculpt\s*=\s*)off\b', '${1}on'; if ($u -ne $t) { Set-Content -NoNewline -LiteralPath $p -Value $u }" >nul 2>&1 && (
            echo Preserved existing villain-wear-render.txt ^(upgraded face_sculpt = on^).
        ) || (
            echo Preserved existing villain-wear-render.txt ^(note: set face_sculpt = on to enable Face editing^).
        )
    ) || (
        echo Preserved existing villain-wear-render.txt and user saved configs.
    )
)

echo.
set /p "DL_ASSETS=Download optional HD Card Thumbnails pack (cards.pack, 14,436 HD card thumbnails)? [Y/n]: "
if /i not "%DL_ASSETS%"=="n" if /i not "%DL_ASSETS%"=="no" (
    call "%TARGET%\download-assets.bat" "%TARGET%"
) else (
    echo Skipped optional HD Card Thumbnails. You can run download-assets.bat in "%TARGET%" later.
)

echo.
echo Done! Installed to "%TARGET%\villain-wear.dll".
echo Press F3 or hold RB + press D-pad Left in game to open Villain Wear.
pause
