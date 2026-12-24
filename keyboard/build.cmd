@echo off
rem Builds kbdfapl.dll with MSVC. Run from a Visual Studio developer prompt
rem for the matching target: build.cmd x64 | arm64 | x86 | wow64
rem (wow64 is the 32-bit copy for SysWOW64 on 64-bit Windows).
setlocal
set ARCH=%1
if "%ARCH%"=="" (echo usage: build.cmd x64^|arm64^|x86^|wow64 & exit /b 1)
set DEF=
if /i "%ARCH%"=="wow64" set DEF=/DBUILD_WOW6432
set OUT=%~dp0out\%ARCH%
if not exist "%OUT%" mkdir "%OUT%"
cd /d "%~dp0"

rc /nologo /fo "%OUT%\res.res" persian_layout.rc || exit /b 1
cl /nologo /c /O2 /GS- /Zl /W3 /utf-8 %DEF% /Fo"%OUT%\persian_layout.obj" persian_layout.c || exit /b 1
link /nologo /DLL /NOENTRY /NODEFAULTLIB /SUBSYSTEM:NATIVE /RELEASE /OPT:REF ^
  /MERGE:.rdata=.data /MERGE:.edata=.data /MERGE:.text=.data /MERGE:.bss=.data /SECTION:.data,RE ^
  /IGNORE:4078,4254 /OUT:"%OUT%\kbdfapl.dll" "%OUT%\persian_layout.obj" "%OUT%\res.res" || exit /b 1
echo built %OUT%\kbdfapl.dll
