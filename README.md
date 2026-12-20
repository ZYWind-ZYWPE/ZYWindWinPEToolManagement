# 竹影清风PE工具合集 (ZYWToolBox)

竹影清风制作 · FirTeam出品 · Rust + iced 0.13 · v2.0.0

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

## 中文

把它丢进任意工具目录，双击即用：**自动按文件夹分类、自动识别软件、自动提取原始图标**，目录一变界面就跟着变。纯软件渲染（tiny-skia），静态 CRT，不依赖 GPU 驱动与 VC 运行库，WinPE 下可裸跑。

### 特性

- **自动扫描**：启动即扫描；窗口重新获得焦点自动重扫；底栏「刷新」手动重扫
- **自动分类**：一级子目录即分类（含子目录，或含 ≥2 个不同软件）
- **主程序挑选**：
  1. 目录里有现成 `.lnk` → 直接解析插入（手工实现 Shell Link 解析，不依赖 COM）
  2. 目录里有 `zywtoolsbox.ini`（或 `zywtoolbox.ini`）且写了 `main=` → 按配置插入
  3. 否则加权评分（同名 exe、关键词、体积等）
- **外置 ini 强制归类**：同一 ini 里写 `cat=分类名` 且 `main=` 有效时，该文件夹不再自动分类（`.lnk` / 评分 / 物理位置全跳过），只在指定分类里出现一次；可指向任意现有分类（忽略 `A-` 等排序前缀）或新建虚拟分类（复用排序前缀约定，如 `cat=Z-我的分类`）
- **原始图标**：`PrivateExtractIconsW` → `SHGetFileInfoW` 回退，真 alpha 无白边
- **界面**：沉浸式无边框标题栏 + Bing 每日壁纸毛玻璃卡片 + 可折叠分类 + 桌面快捷方式风格工具格子
- **外置命令行**：`run:"<工具>"` 静默启动指定工具；`export:"<json>"` 一键导出应用列表 / 分类 / 图标
- **PE 兼容**：`dwmapi.dll` 加载期导入（PE 标配），`winhttp.dll` 运行期动态加载，缺失时壁纸静默降级

```ini
; 工具目录\zywtoolbox.ini
main=7zFM.exe
cat=Z-我的分类
```

### 编译

需要 Rust（MSVC toolchain）：<https://rustup.rs>

```bat
build_toolbox.bat              :: x64，编译 + 部署
build_toolbox.bat x86          :: x86（32 位 PE）
build_toolbox.bat x64 1        :: -j 1 串行编译（虚拟内存紧张时用）
build_toolbox.bat check        :: 编译 + 部署 + 扫描自检
build_toolbox.bat clean        :: 清空缓存后重新编译
```

### 使用

```bat
竹影清风PE工具合集.exe                          :: 正常启动界面
竹影清风PE工具合集.exe run:"EasyRCV3.exe"       :: 静默启动指定工具
竹影清风PE工具合集.exe export:"D:\apps.json"    :: 导出应用列表 JSON + PNG 图标
```

调试：`set ZYWTOOLBOX_DUMP=scan.txt` 后启动，写出扫描结果文本后退出。

### 文档

- [工具合集说明](docs/竹影清风PE工具合集.md)
- [命令行调用 run:](docs/竹影清风PE工具合集-命令行调用.md)
- [外置导出接口 export:](docs/竹影清风PE工具合集-外置导出接口.md)

---

## English

Drop it into any tool directory and double-click: **it classifies folders automatically, detects the main program, and extracts original icons**. Changes in the directory are reflected in the UI. Pure software rendering (tiny-skia) with static CRT — no GPU driver or VC runtime required, runs bare on WinPE.

### Features

- **Auto scan**: on startup, on window focus, or via the Refresh button
- **Auto categories**: top-level subdirectories become categories
- **Main program selection** (in priority order):
  1. Existing `.lnk` shortcuts — parsed directly (hand-written Shell Link parser, no COM)
  2. `zywtoolsbox.ini` / `zywtoolbox.ini` with `main=` — pin the main program
  3. Weighted scoring (same-name exe, keywords, size, ...)
- **External ini category override**: adding `cat=<category>` alongside a valid `main=` forces the folder into the named category (existing or a new virtual one with an `A-`/`Z-` sort prefix), skipping `.lnk`, scoring and physical placement entirely
- **Original icons**: `PrivateExtractIconsW` with `SHGetFileInfoW` fallback, true alpha
- **UI**: borderless immersive title bar, Bing daily wallpaper glass cards, collapsible categories, shortcut-style tiles
- **CLI**: `run:"<tool>"` launches a tool silently; `export:"<json>"` exports the app list / categories / icons
- **WinPE friendly**: `dwmapi.dll` imported at load time (standard in WinPE), `winhttp.dll` loaded dynamically at runtime with silent fallback

### Build

Requires Rust (MSVC toolchain): <https://rustup.rs>

```bat
build_toolbox.bat              :: x64 build + deploy
build_toolbox.bat x86          :: x86 (32-bit PE)
build_toolbox.bat x64 1        :: serial build with -j 1
build_toolbox.bat check        :: build + deploy + scan self-check
```

### Usage

```bat
竹影清风PE工具合集.exe                          :: launch UI
竹影清风PE工具合集.exe run:"EasyRCV3.exe"       :: launch a tool silently
竹影清风PE工具合集.exe export:"D:\apps.json"    :: export app list JSON + PNG icons
```

## License

[Apache-2.0](LICENSE)