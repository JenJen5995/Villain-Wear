@echo off
setlocal enabledelayedexpansion
echo === Villain Wear Diagnostic Collector (Vodka / Windows) ===
echo.

set "TARGET=%~1"
if "%TARGET%"=="" (
    if exist "%~dp0villain-wear.dll" (
        set "TARGET=%~dp0"
    ) else if exist "%~dp0winmm.dll" (
        set "TARGET=%~dp0"
    ) else if exist "%~dp0mods\villain-wear.dll" (
        set "TARGET=%~dp0mods"
    ) else if exist "%~dp0vodka.exe" (
        set "TARGET=%~dp0"
    ) else if exist "%~dp0bin.vodka.exe" (
        set "TARGET=%~dp0"
    ) else if exist "%~dp0tequila.exe" (
        set "TARGET=%~dp0"
    ) else if exist "%~dp0larp.exe" (
        set "TARGET=%~dp0"
    ) else (
        set /p "TARGET=Enter your launcher mods folder (where villain-wear.dll lives): "
    )
)
set "TARGET=%TARGET:"=%"
if "%TARGET:~-1%"=="\" set "TARGET=%TARGET:~0,-1%"

if not exist "%TARGET%" (
    echo ERROR: Folder "%TARGET%" does not exist.
    pause
    exit /b 1
)

set "BIN_DIR=%TARGET%"
for %%P in ("%TARGET%\..") do (
    for %%E in (vodka.exe bin.vodka.exe tequila.exe larp.exe jaxe.exe) do (
        if exist "%%~fP\%%E" set "BIN_DIR=%%~fP"
    )
)

set "OUT=%TARGET%\villain-wear-diag.txt"
> "%OUT%" (
    echo === Villain Wear Vodka Diagnostic Report ===
    echo Date: %DATE% %TIME%
    ver
    echo Target: %TARGET%
    if /i not "%BIN_DIR%"=="%TARGET%" echo BinDir: %BIN_DIR%
    echo.
    echo --- Host Executables ^(checked in %BIN_DIR%^) ---
    for %%F in (vodka.exe bin.vodka.exe tequila.exe larp.exe jaxe.exe) do (
        if exist "%BIN_DIR%\%%F" (
            for %%A in ("%BIN_DIR%\%%F") do echo   [OK] %%F ^(%%~zA bytes, %%~tA^)
        ) else (
            echo   [--] %%F not found
        )
    )
    if /i not "%BIN_DIR%"=="%TARGET%" (
        if exist "%BIN_DIR%\winmm.dll" (
            for %%A in ("%BIN_DIR%\winmm.dll") do echo   [WARN] Parent bin\winmm.dll present ^(%%~zA bytes, %%~tA^) - delete if old Villain Wear!
        )
    )
    echo.
    echo --- Villain Wear Files ---
    for %%F in (villain-wear.dll winmm.dll nsfwear.dll villain-wear-render.txt villain-wear-styles.tsv villain-wear-meshpatch\index.tsv villain-wear.log protagonist-swap.log) do (
        if exist "%TARGET%\%%F" (
            for %%A in ("%TARGET%\%%F") do echo   [OK] %%F ^(%%~zA bytes, %%~tA^)
        ) else (
            echo   [MISSING] %%F
        )
    )
    echo.
    echo --- SHA-256 Hashes ---
    for %%F in (villain-wear.dll winmm.dll nsfwear.dll) do (
        if exist "%TARGET%\%%F" (
            set "H="
            for /f "skip=1 tokens=1" %%H in ('certutil -hashfile "%TARGET%\%%F" SHA256 2^>nul') do (
                if not defined H set "H=%%H"
            )
            echo   %%F: !H!
        )
    )
    echo.
    echo --- Alternate Data Streams ^(Zone.Identifier / Mark of the Web^) ---
    for %%F in (villain-wear.dll winmm.dll nsfwear.dll) do (
        if exist "%TARGET%\%%F" (
            dir /r "%TARGET%\%%F" 2>nul | findstr /i "Zone.Identifier" >nul && (
                echo   [BLOCKED] %%F has Zone.Identifier! Right-click -^> Properties -^> Unblock
            ) || (
                echo   [OK] %%F has no Zone.Identifier
            )
        )
    )
    echo.
    echo --- Co-installed Proxy / Mod DLLs ^(checked in %BIN_DIR%^) ---
    for %%F in (winmm.dll xinput1_4.dll vise_core.dll dxgi.dll dinput8.dll version.dll protagonist-swap.dll) do (
        if exist "%BIN_DIR%\%%F" (
            for %%A in ("%BIN_DIR%\%%F") do echo   [PRESENT] %%F ^(%%~zA bytes^)
        )
    )
    if exist "%BIN_DIR%\plugins" (
        echo   plugins\ contents:
        for %%P in ("%BIN_DIR%\plugins\*") do echo     %%~nxP ^(%%~zP bytes^)
    )
    if exist "%BIN_DIR%\mods" (
        echo   mods\ contents:
        for %%M in ("%BIN_DIR%\mods\*.dll") do echo     %%~nxM ^(%%~zM bytes^)
    )
    echo.
    echo --- villain-wear-render.txt ^(active lines^) ---
    if exist "%TARGET%\villain-wear-render.txt" (
        for /f "usebackq delims=" %%L in ("%TARGET%\villain-wear-render.txt") do (
            set "LINE=%%L"
            if not "!LINE:~0,1!"=="#" echo   !LINE!
        )
    ) else (
        echo   ^(not found^)
    )
    echo.
    echo --- villain-wear.log ^(tail^) ---
    if exist "%TARGET%\villain-wear.log" (
        powershell -NoProfile -Command "Get-Content -LiteralPath '%TARGET%\villain-wear.log' -Tail 120" 2>nul || type "%TARGET%\villain-wear.log"
    ) else if exist "%TEMP%\villain-wear.log" (
        echo   ^(Found fallback log in %%TEMP%%\villain-wear.log^)
        powershell -NoProfile -Command "Get-Content -LiteralPath '%TEMP%\villain-wear.log' -Tail 120" 2>nul || type "%TEMP%\villain-wear.log"
    ) else (
        echo   NO LOG FOUND. villain-wear.dll never loaded!
        echo   Check Windows Security / Defender Protection History, add "%TARGET%" to Exclusions,
        echo   and make sure villain-wear.dll is in your launcher's mods\ folder.
    )
)

echo.
echo Saved diagnostic report to:
echo   %OUT%
echo.
echo Upload villain-wear-diag.txt in Discord for support.
pause
exit /b 0
