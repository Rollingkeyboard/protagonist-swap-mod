@echo off
setlocal
echo Protagonist Swap 3.1.1 - install for Hustler
echo.
set "D=%~1"
if "%D%"=="" set /p "D=Drag your Hustler folder here (the one with START.cmd and bin) and press Enter: "
set "D=%D:"=%"
if not exist "%D%\bin\hustler.exe" ( echo No bin\hustler.exe in "%D%". Run Hustler's SETUP.cmd first. Nothing changed. & pause & exit /b 1 )
tasklist /fi "imagename eq hustler.exe" | find /i "hustler.exe" >nul && ( echo Close the game first. Nothing changed. & pause & exit /b 1 )
for %%F in ("%D%\bin\mods\protagonist*.dll" "%D%\bin\mods\pswap*.dll") do if /i not "%%~nxF"=="protagonist-swap.dll" ( ren "%%F" "%%~nxF.old-copy" && echo Turned off an old copy: %%~nxF )
if defined LARP_MODS_DIR echo Note: LARP_MODS_DIR is set to "%LARP_MODS_DIR%". The runtime loads mods from there first: delete any old protagonist-swap*.dll in it.
set "S=%~dp0protagonist-swap.dll"
if not exist "%S%" ( echo protagonist-swap.dll not found next to this file. Download it from Releases. & pause & exit /b 1 )
if not exist "%D%\bin\mods" mkdir "%D%\bin\mods"
if exist "%D%\bin\mods\protagonist-swap.dll" if not exist "%D%\bin\mods\protagonist-swap.dll.before-3.1.1" ren "%D%\bin\mods\protagonist-swap.dll" protagonist-swap.dll.before-3.1.1
copy /y "%S%" "%D%\bin\mods\protagonist-swap.dll" >nul || ( echo Copy failed. & pause & exit /b 1 )
rem Hustler's START.cmd turns mods off (LARP_NO_MODS=1). Take that line out, keep the original.
for %%F in (START.cmd COMPILE-ALL.cmd) do (
  if exist "%D%\%%F" (
    findstr /i /c:"LARP_NO_MODS=1" "%D%\%%F" >nul && (
      if not exist "%D%\%%F.before-protagonist-swap" copy /y "%D%\%%F" "%D%\%%F.before-protagonist-swap" >nul
      findstr /v /i /c:"LARP_NO_MODS=1" "%D%\%%F.before-protagonist-swap" > "%D%\%%F"
      echo Mods turned on in %%F ^(original kept as %%F.before-protagonist-swap^).
    )
  )
)
echo Done. Start Hustler with START.cmd; press Page Up in the game for the menu.
pause
