@echo off
setlocal
set "SC_VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%SC_VSWHERE%" (
    echo Visual Studio Installer / MSVC Build Tools not found. 1>&2
    exit /b 1
)
for /f "usebackq tokens=*" %%i in (`"%SC_VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "SC_VS=%%i"
if not defined SC_VS (
    echo MSVC C++ tools not found. 1>&2
    exit /b 1
)
call "%SC_VS%\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
if not exist "%WindowsSdkDir%Lib\%WindowsSDKVersion%um\x64\kernel32.lib" (
    echo Windows SDK x64 libraries missing. Install Windows SDK through Visual Studio Installer. 1>&2
    exit /b 1
)
pushd "%~dp0.."
"%USERPROFILE%\.cargo\bin\cargo.exe" test --lib --locked
if errorlevel 1 goto failed
"%USERPROFILE%\.cargo\bin\cargo.exe" check --bins --locked
if errorlevel 1 goto failed
popd
exit /b 0
:failed
popd
exit /b 1
