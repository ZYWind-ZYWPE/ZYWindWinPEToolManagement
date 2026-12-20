@echo off
chcp 936 >nul 2>&1
setlocal enabledelayedexpansion
title 竹影清风PE工具合集 - 编译脚本（源码归档版）

rem ============================================================
rem  竹影清风PE工具合集 (ZYWToolBox) 编译脚本  —— 自包含版
rem  竹影清风制作  FirTeam出品
rem
rem  本脚本就放在源码根目录，直接双击或命令行运行即可。
rem
rem  用法：
rem    build_toolbox.bat              编译 x64
rem    build_toolbox.bat x86          编译 x86（32位 PE）
rem    build_toolbox.bat x64 1        用 -j 1 串行编译（内存紧张时用）
rem    build_toolbox.bat check        编译 + 部署 + 扫描自检
rem    build_toolbox.bat clean        清空缓存后重新编译
rem
rem  产物：target\<平台>\release\ZYWToolBox.exe
rem        并复制为 dist\竹影清风PE工具合集.exe
rem        若上一级存在 资源\Tools\ 或 Tools\ 目录，同时复制过去（方便直接进 PE 用）
rem ============================================================

set "ARCH=x64"
set "JOBS=2"
set "DO_CLEAN=0"
set "DO_CHECK=0"

:args
if "%~1"=="" goto begin
if /i "%~1"=="x64"   set "ARCH=x64"
if /i "%~1"=="x86"   set "ARCH=x86"
if /i "%~1"=="clean" set "DO_CLEAN=1"
if /i "%~1"=="check" set "DO_CHECK=1"
echo %~1|findstr /r /c:"^[0-9][0-9]*$" >nul
if not errorlevel 1 set "JOBS=%~1"
shift
goto args

:begin
set "ROOT=%~dp0"
set "SRC=%ROOT%."
set "CARGO=%USERPROFILE%\.cargo\bin\cargo.exe"
set "RUSTUP=%USERPROFILE%\.cargo\bin\rustup.exe"

echo.
echo ============================================================
echo   竹影清风PE工具合集  -  编译（源码归档版）
echo   竹影清风制作  FirTeam出品
echo ============================================================
echo.

if not exist "%CARGO%" (
  echo [!] 找不到 cargo: %CARGO%
  echo     请先安装 Rust: https://rustup.rs
  exit /b 1
)
if not exist "%ROOT%Cargo.toml" (
  echo [!] 当前目录不是工程根目录，找不到 Cargo.toml
  echo     请把本脚本放在源码根目录（与 Cargo.toml 同级）再运行。
  exit /b 1
)

set "TARGET=x86_64-pc-windows-msvc"
if /i "%ARCH%"=="x86" set "TARGET=i686-pc-windows-msvc"

echo [i] 平台     : %TARGET%
echo [i] 并行度   : -j %JOBS%
echo [i] 工程目录 : %SRC%
echo.

rem ---------- 目标平台 std ----------
"%RUSTUP%" target list --installed 2>nul | findstr /i /c:"%TARGET%" >nul
if errorlevel 1 (
  echo [*] 目标平台未安装，正在添加 %TARGET% ...
  "%RUSTUP%" target add %TARGET%
  if errorlevel 1 (
    echo [!] 添加目标平台失败，请检查网络后重试。
    exit /b 1
  )
  echo.
)

rem ---------- 清理 ----------
if "%DO_CLEAN%"=="1" (
  echo [*] 清理编译缓存 ...
  pushd "%SRC%"
  "%CARGO%" clean
  popd
  echo.
)

rem ---------- 编译 ----------
echo [*] 开始编译 ...
pushd "%SRC%"
"%CARGO%" build --release --target %TARGET% -j %JOBS%
set "RC=%ERRORLEVEL%"
popd

if not "%RC%"=="0" (
  echo.
  echo [!] 编译失败  退出码 %RC%
  echo.
  echo     若报 0xc0000409 / "页面文件太小" / "memory allocation ... failed"：
  echo       这是系统虚拟内存不足，降低并行度重试：
  echo           build_toolbox.bat %ARCH% 1
  echo       或调大「系统属性 - 高级 - 性能设置 - 高级 - 虚拟内存」
  echo.
  exit /b %RC%
)

set "OUT=%SRC%\target\%TARGET%\release\ZYWToolBox.exe"
if not exist "%OUT%" (
  echo [!] 未找到产物: %OUT%
  exit /b 1
)

rem ---------- 部署 ----------
set "DEST=%ROOT%dist\竹影清风PE工具合集.exe"
if not exist "%ROOT%dist" mkdir "%ROOT%dist" >nul 2>&1
copy /y "%OUT%" "%DEST%" >nul 2>&1
if errorlevel 1 (
  echo [!] 部署失败：目标文件可能正在运行，
  echo     请先关闭「竹影清风PE工具合集.exe」再重新运行本脚本。
  exit /b 1
)

rem 若上一级有 PE 定制目录，一并部署过去（优先 资源\Tools，回退 Tools）
set "PEDEST="
if exist "%ROOT%..\资源\Tools\" (
  set "PEDEST=%ROOT%..\资源\Tools\竹影清风PE工具合集.exe"
  copy /y "%OUT%" "!PEDEST!" >nul 2>&1
  if errorlevel 1 set "PEDEST="
) else if exist "%ROOT%..\Tools\" (
  set "PEDEST=%ROOT%..\Tools\竹影清风PE工具合集.exe"
  copy /y "%OUT%" "!PEDEST!" >nul 2>&1
  if errorlevel 1 set "PEDEST="
)

for %%A in ("%OUT%") do set "FSIZE=%%~zA"
set /a "SIZEK=!FSIZE!/1024"

echo.
echo [+] 编译成功
echo     产物   : %OUT%
echo     大小   : !SIZEK! KB
echo     已部署 : %DEST%
if not "!PEDEST!"=="" echo     已同步 : !PEDEST!
echo.

rem ---------- 扫描自检 ----------
if "%DO_CHECK%"=="1" (
  echo [*] 扫描自检（不显示界面，结果写入 scan.txt）...
  set "ZYWTOOLBOX_DUMP=%ROOT%scan.txt"
  pushd "%DEST%\.."
  "竹影清风PE工具合集.exe"
  popd
  echo.
  if exist "%ROOT%scan.txt" (
    type "%ROOT%scan.txt"
  ) else (
    echo [!] 未生成 scan.txt
  )
  echo.
)

echo ------------------------------------------------------------
echo  用法提示
echo ------------------------------------------------------------
echo   打开界面         : 双击 dist\竹影清风PE工具合集.exe
echo   启动指定工具     : 竹影清风PE工具合集.exe run:"EasyRCV3.exe"
echo   用相对路径启动   : 竹影清风PE工具合集.exe run:"硬件检测\AIDA64\AIDA64.EXE"
echo   查看扫描结果     : set ZYWTOOLBOX_DUMP=scan.txt ^&^& 竹影清风PE工具合集.exe
echo ------------------------------------------------------------
echo.
exit /b 0
