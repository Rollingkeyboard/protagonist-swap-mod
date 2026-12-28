@echo off
setlocal
echo Protagonist Swap 3.1.1 - install for VODKA
echo.
set "D=%~1"
if "%D%"=="" set /p "D=Drag your VODKA folder here (or type its path) and press Enter: "
set "D=%D:"=%"
if not exist "%D%\vodka.exe" ( echo No vodka.exe in "%D%". Nothing changed. & pause & exit /b 1 )
tasklist /fi "imagename eq vodka.exe" | find /i "vodka.exe" >nul && ( echo Close the game first. Nothing changed. & pause & exit /b 1 )
if not exist "%D%\mods" mkdir "%D%\mods"
if exist "%D%\mods\protagonist-swap.dll" if not exist "%D%\mods\protagonist-swap.dll.before-3.1.1" ren "%D%\mods\protagonist-swap.dll" protagonist-swap.dll.before-3.1.1
for %%F in ("%D%\mods\protagonist*.dll" "%D%\mods\pswap*.dll") do if /i not "%%~nxF"=="protagonist-swap.dll" ( ren "%%F" "%%~nxF.old-copy" && echo Turned off an old copy: %%~nxF )
if defined LARP_MODS_DIR echo Note: LARP_MODS_DIR is set to "%LARP_MODS_DIR%". The runtime loads mods from there first: delete any old protagonist-swap*.dll in it.
set "S=%~dp0protagonist-swap.dll"
if not exist "%S%" ( echo protagonist-swap.dll not found next to this file. Download it from Releases. & pause & exit /b 1 )
copy /y "%S%" "%D%\mods\protagonist-swap.dll" >nul || ( echo Copy failed. & pause & exit /b 1 )
echo Done. Start VODKA; press Page Up for the menu, set Lucia = Vicki and Vicki voice = On.
echo Your old DLL is kept as mods\protagonist-swap.dll.before-3.1.1.
pause
