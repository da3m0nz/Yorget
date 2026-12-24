@echo off
rem Builds every copy Yorget embeds (x64, wow64, arm64) with MSVC.
rem Finds Visual Studio with vswhere, so a normal prompt is enough.
setlocal
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VS=%%i"
if not defined VS (echo Visual Studio C++ tools not found & exit /b 1)
set "VCVARS=%VS%\VC\Auxiliary\Build\vcvarsall.bat"
for %%a in ("x64 x64" "x64_x86 wow64" "x64_arm64 arm64") do (
    call :one %%~a || exit /b 1
)
exit /b 0

:one
setlocal
call "%VCVARS%" %1 >nul || exit /b 1
call "%~dp0build.cmd" %2 || exit /b 1
endlocal
exit /b 0
