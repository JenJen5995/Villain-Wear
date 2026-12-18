@echo off
setlocal enabledelayedexpansion
echo === Villain Wear Optional HD Card Thumbnails Downloader (Windows) ===
echo Downloads and verifies villain-wear-captures-cutout (cards.pack plus any cards.N.pack parts, SFW card thumbnails).
echo All catalogs, wear styles, and local mesh fitting are built into Villain Wear — this pack is 100%% optional.
echo Source: https://github.com/Villain-GH/villain-wear-assets
echo.

set "DEST=%~1"
if "%DEST%"=="" set "DEST=%~dp0"
set "DEST=%DEST:"=%"
if "%DEST:~-1%"=="\" set "DEST=%DEST:~0,-1%"

if not exist "%DEST%" (
    echo ERROR: Destination folder "%DEST%" does not exist.
    exit /b 1
)

set "PACK_LABEL=villain-wear-captures-cutout (14,436 HD card thumbnails)"
set "URL=https://codeload.github.com/Villain-GH/villain-wear-assets/tar.gz/ffc5928ed04be65e7d65bece7888a8e89fe95381"
set "WANT_SHA=c0e31cd3042edceeef1eedf9ba3b7fc09e973eeabcce9cb968463087ccfad2f1"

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

echo Downloading %PACK_LABEL%...
curl.exe -fsSL --proto =https --connect-timeout 15 --max-time 900 --max-filesize 536870912 -o "%ARCHIVE%" "%URL%"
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

echo Extracting HD card thumbnails (cards.pack)...
tar.exe -xzf "%ARCHIVE%" --strip-components=1 -C "%EXTRACTED%"
if errorlevel 1 (
    echo ERROR: Extraction failed.
    rmdir /s /q "%STAGE%"
    exit /b 1
)

if not exist "%EXTRACTED%\villain-wear-captures-cutout\cards.pack" (
    echo ERROR: Archive missing villain-wear-captures-cutout\cards.pack
    rmdir /s /q "%STAGE%"
    exit /b 1
)

echo Installing villain-wear-captures-cutout\ into "%DEST%"...
if exist "%DEST%\villain-wear-captures-cutout" rmdir /s /q "%DEST%\villain-wear-captures-cutout"
move /y "%EXTRACTED%\villain-wear-captures-cutout" "%DEST%\villain-wear-captures-cutout" >nul || (
    echo ERROR: Could not move villain-wear-captures-cutout into "%DEST%".
    rmdir /s /q "%STAGE%"
    exit /b 1
)

rmdir /s /q "%STAGE%"
echo.
echo Installed optional HD Card Thumbnails (villain-wear-captures-cutout\cards.pack) into "%DEST%".
exit /b 0
