@echo off
setlocal enabledelayedexpansion
echo === Villain Wear Assets Downloader (Vodka / Windows) ===
echo Downloads and verifies villain-wear-meshpatch/, villain-wear-styles.tsv, and villain-wear-captures-cutout/ (6,805 SFW card captures)
echo Source: https://github.com/Villain-GH/villain-wear-assets
echo.

set "DEST="
set "HAIR_ONLY=0"
:parse_args
if "%~1"=="" goto :args_done
if /i "%~1"=="--hair-only" (
    set "HAIR_ONLY=1"
) else if /i "%~1"=="--all" (
    set "HAIR_ONLY=0"
    set "ASKED=1"
) else if "%DEST%"=="" (
    set "DEST=%~1"
)
shift
goto :parse_args
:args_done

if "%DEST%"=="" set "DEST=%~dp0"
if "%DEST:~-1%"=="\" set "DEST=%DEST:~0,-1%"

if not exist "%DEST%" (
    echo ERROR: Destination folder "%DEST%" does not exist.
    exit /b 1
)

if "%HAIR_ONLY%"=="0" if not defined ASKED (
    set "INC_FUR=Y"
    set /p "INC_FUR=Include Fur remeshes too? [Y/n] (N = hair remeshes + styles + card captures only): "
    if /i "!INC_FUR!"=="n" set "HAIR_ONLY=1"
    if /i "!INC_FUR!"=="no" set "HAIR_ONLY=1"
)

if "%HAIR_ONLY%"=="1" (
    set "PACK_LABEL=villain-wear-assets (hair remeshes + styles + 6,805 card captures)"
    set "URL=https://codeload.github.com/Villain-GH/villain-wear-assets/tar.gz/28d993c904c8234f6fde4f93315d665062313305"
    set "WANT_SHA=116f151fd58f83b77ed3c49946b516942a886e6abdd1a1814f1d54a8139bdccc"
) else (
    set "PACK_LABEL=villain-wear-assets (hair + fur remeshes + styles + 6,805 card captures)"
    set "URL=https://codeload.github.com/Villain-GH/villain-wear-assets/tar.gz/8ad7e20cc5cf0d09965f1f1988c7c24c4cad2e3b"
    set "WANT_SHA=fd418838fa4717dc93915175398b8d9e57e11d90f78507c7dec883e9cb8cd4d2"
)

where curl.exe >nul 2>&1 || (
    echo ERROR: curl.exe not found. Windows 10 1803+ or Windows 11 is required.
    exit /b 1
)
where tar.exe >nul 2>&1 || (
    echo ERROR: tar.exe not found. Windows 10 1803+ or Windows 11 is required.
    exit /b 1
)

set "STAGE=%DEST%\.vw-assets-staging"
if exist "%STAGE%" rmdir /s /q "%STAGE%"
mkdir "%STAGE%" || exit /b 1
set "ARCHIVE=%STAGE%\villain-wear-assets.tar.gz"
set "EXTRACTED=%STAGE%\extracted"
mkdir "%EXTRACTED%" || exit /b 1

echo Downloading %PACK_LABEL% (~130 MB)...
curl.exe -fsSL --proto =https --connect-timeout 15 --max-time 300 -o "%ARCHIVE%" "%URL%"
if errorlevel 1 (
    echo ERROR: Download failed. Check your internet connection and try again.
    rmdir /s /q "%STAGE%"
    exit /b 1
)

echo Verifying SHA-256...
set "GOT_SHA="
for /f "skip=1 tokens=1" %%H in ('certutil -hashfile "%ARCHIVE%" SHA256') do (
    if not defined GOT_SHA set "GOT_SHA=%%H"
)
set "GOT_SHA=%GOT_SHA: =%"
if /i not "%GOT_SHA%"=="%WANT_SHA%" (
    echo ERROR: SHA-256 mismatch!
    echo   Expected: %WANT_SHA%
    echo   Got:      %GOT_SHA%
    rmdir /s /q "%STAGE%"
    exit /b 1
)
echo SHA-256 OK.

echo Extracting assets...
tar.exe -xzf "%ARCHIVE%" --strip-components=1 -C "%EXTRACTED%"
if errorlevel 1 (
    echo ERROR: Extraction failed.
    rmdir /s /q "%STAGE%"
    exit /b 1
)

if not exist "%EXTRACTED%\villain-wear-meshpatch\index.tsv" (
    echo ERROR: Archive missing villain-wear-meshpatch\index.tsv
    rmdir /s /q "%STAGE%"
    exit /b 1
)
if not exist "%EXTRACTED%\villain-wear-styles.tsv" (
    echo ERROR: Archive missing villain-wear-styles.tsv
    rmdir /s /q "%STAGE%"
    exit /b 1
)
if not exist "%EXTRACTED%\villain-wear-captures-cutout\cards.pack" (
    echo ERROR: Archive missing villain-wear-captures-cutout\cards.pack
    rmdir /s /q "%STAGE%"
    exit /b 1
)

echo Installing into "%DEST%"...
if exist "%DEST%\villain-wear-meshpatch" rmdir /s /q "%DEST%\villain-wear-meshpatch"
move /y "%EXTRACTED%\villain-wear-meshpatch" "%DEST%\villain-wear-meshpatch" >nul || (
    echo ERROR: Could not move villain-wear-meshpatch into "%DEST%".
    rmdir /s /q "%STAGE%"
    exit /b 1
)
copy /y "%EXTRACTED%\villain-wear-styles.tsv" "%DEST%\villain-wear-styles.tsv" >nul || (
    echo ERROR: Could not copy villain-wear-styles.tsv into "%DEST%".
    rmdir /s /q "%STAGE%"
    exit /b 1
)
if exist "%DEST%\villain-wear-captures-cutout" rmdir /s /q "%DEST%\villain-wear-captures-cutout"
move /y "%EXTRACTED%\villain-wear-captures-cutout" "%DEST%\villain-wear-captures-cutout" >nul || (
    echo ERROR: Could not move villain-wear-captures-cutout into "%DEST%".
    rmdir /s /q "%STAGE%"
    exit /b 1
)

rmdir /s /q "%STAGE%"
echo.
echo Installed villain-wear-meshpatch\, villain-wear-styles.tsv, and villain-wear-captures-cutout\ into "%DEST%".
exit /b 0
