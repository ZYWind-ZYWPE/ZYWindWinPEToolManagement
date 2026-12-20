# ZYWToolBox (竹影清风PE工具合集)

**ZYW PE ToolBox v2.0.0** — a single-file Windows / WinPE tool launcher written in Rust + iced 0.13.
Drop the executable into any tool directory and double-click: it scans the folder, builds categories, picks each tool's main executable, extracts the original icons, and renders a borderless wallpaper-glass launcher UI.

竹影清风制作 · FirTeam出品 · Rust + iced 0.13 · Windows x64 / x86 · Apache-2.0

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%20%2F%20WinPE-2673E8)
![Rust](https://img.shields.io/badge/Rust-2021-orange)

> **English** is the default section of this README. A complete [中文说明](#中文说明) follows below.
> Detailed Chinese documentation lives in [`docs/`](docs/). Prebuilt x64 binaries are attached to [GitHub Releases](../../releases).

---

## Table of Contents

- [Overview](#overview)
- [Quick Start](#quick-start)
- [Interface](#interface)
- [How Scanning Works](#how-scanning-works)
- [Main Program Selection](#main-program-selection)
- [External INI (`zywtoolsbox.ini` / `zywtoolbox.ini`)](#external-ini-zywtoolsboxini--zywtoolboxini)
- [Launching Tools](#launching-tools)
- [Command Line: `run:`](#command-line-run)
- [Command Line: `export:`](#command-line-export)
- [Icons](#icons)
- [Wallpaper & Themes](#wallpaper--themes)
- [Window Behaviour & DPI](#window-behaviour--dpi)
- [WinPE Compatibility](#winpe-compatibility)
- [Environment Variables](#environment-variables)
- [Building](#building)
- [Project Structure](#project-structure)
- [License](#license)

---

## Overview

- **Zero-configuration scanning** — the tool root is discovered automatically; everything in it is classified on the fly. Any directory change is picked up by re-scanning (on focus, from the menu, or at startup).
- **Automatic categories** — top-level subdirectories become collapsible category cards.
- **Automatic main-program detection** — per tool folder, in strict priority order: `.lnk` shortcuts → `zywtoolsbox.ini` `main=` → weighted scoring.
- **`cat=` category override** — an ini can force a folder into any existing category or into a brand-new virtual category, bypassing `.lnk`, scoring and physical placement entirely.
- **True-alpha original icons** — extracted from each executable through `PrivateExtractIconsW` / `GetIconInfo` / `GetDIBits` (with `SHGetFileInfoW` and legacy 1-bit mask fallbacks). No placeholder icons.
- **Immersion UI** — borderless rounded window, custom title bar, Bing daily wallpaper with theme-tinted glass cards, or 10 built-in solid themes; collapsible categories; shortcut-style tiles; virtual scrolling.
- **Pure software rendering** — iced with `tiny-skia` only (no wgpu, no GPU driver required).
- **WinPE-first** — static CRT (`+crt-static`), `winhttp.dll` loaded dynamically at runtime, no COM dependency for `.lnk` parsing, pure-GDI window rounding.
- **External interfaces** — `run:"<tool>"` launches a tool silently; `export:"<json>"` exports the full app list, categories and icons as JSON + PNG.

Single-file implementation: [`src/main.rs`](src/main.rs) (~4,100 lines). Dependencies: `iced 0.13` (tiny-skia renderer), `windows-sys 0.61` (Win32 FFI), `image 0.24` (JPEG decode only).

---

## Quick Start

1. Copy `ZYWToolBox.exe` (or `竹影清风PE工具合集.exe`) into the directory you want to manage, e.g. `X:\Tools\`.
2. Run it. The first launch requests administrator rights once (manifest `requireAdministrator`), so privileged PE tools started from the toolbox do not trigger separate UAC prompts.
3. The toolbox scans its directory and shows every category and tool. Click a tile to launch it.

**Root directory resolution order**

1. `ZYWPECORE_TOOLS` environment variable, if it points to an existing directory.
2. `<exe dir>\Tools` if it exists (standard PE layout).
3. Up to 3 parent levels looking for a `Tools` folder (development layout: `<repo>\target\...\release\` → `<repo>\Tools`).
4. Otherwise the executable's own directory.

The window title adapts to the root: a root named `Tools` (or a build directory containing `release` / `debug`) shows **竹影清风PE工具合集**; any other root name shows **竹影清风<name>工具箱**.

---

## Interface

- **Borderless immersive window** — system title bar and frame are removed (`decorations: false`). The 38 px custom title bar is the only title bar:
  - The whole title bar is a drag region (`ReleaseCapture` + `WM_NCLBUTTONDOWN`/`HTCAPTION` on mouse press).
  - Right side: hamburger menu button, minimize `—`, close `×` (close turns red on hover).
  - Title / buttons automatically switch to white text when the wallpaper is dark at the top.
  - A Win32 subclass guard swallows `WM_NCACTIVATE` / `WM_NCPAINT` so the classic frame never flashes back over the custom UI after focus changes.
- **Hamburger menu** (top right, opaque panel over the content, click outside to close):
  - `纯色主题` — switch to the solid-colour theme
  - `切换颜色（<current colour>）` — cycle through the 10 solid themes
  - `bing主题` — switch back to the Bing daily wallpaper
  - `下一张` — load the next wallpaper from the current Bing batch (returns to Bing theme)
  - `导出列表` — export the app list to `<root>\工具箱应用列表.json` (runs in a background thread)
  - `打开目录` — open the scanned root (prefers 竹影清风文件资源管理器, see below)
  - `刷新` — rescan
  - `关于` — version, copyright, root, tool/category counts (shown as an in-window notice)
- **Category cards** — translucent theme-tinted glass panels without borders. Each card header is a full-width clickable row: `▼/▲` arrow (GB2312 glyphs so any Chinese font renders them), category name and `N 个` count. Click to collapse or expand. An empty category shows “该分类下没有可识别的程序”.
- **Tool tiles** — shortcut-style grid: 40 px icon above, 11 px label below; tile 84 px high, min width 84 px, 8 px gaps, up to 10 columns per row (a 1024 px-wide window fits 10 tiles). A tool whose target file is missing on disk is shown as **未找到**. Icons are extracted once at scan time and cached.
- **Notice popup** — non-modal panel at the bottom right (400 px wide, close button `关闭`) used for export results, “关于”, and “打开目录” feedback. Modal `MessageBoxW` is avoided in the UI thread so the window never freezes.
- **Auto refresh** — when the window regains focus (`Focused` event) and more than 1.5 s have passed since the last scan, the root is re-scanned automatically.
- **Font**: Microsoft YaHei UI. Rendering: `tiny-skia` software rasteriser with antialiasing disabled for scrolling performance.
- **Virtual scrolling** — only cards and tile rows intersecting the viewport (plus a small margin) are built; off-screen rows become equal-height spacers. The widget tree is cached with `iced::widget::lazy` keyed by content revision, window width, collapsed set, theme state bits, quantised scroll offset (0.5 px) and viewport height.
- **Window rounding** — `SetWindowRgn` + `CreateRoundRectRgn` (pure GDI, works without DWM); radius = 14 logical px × DPI scale, shared by window, cards, tiles and buttons. Re-applied on resize / focus / wallpaper ready and self-healed by a background worker that retries for up to 30 s while waiting for the window handle.

---

## How Scanning Works

Recognised executable extensions: `exe`, `bat`, `cmd`, `wcs`, `msc`, `cpl`. Shortcut files: `.lnk`.
Hidden entries (names starting with `.` or `$`) are ignored everywhere.

**Excluded from the root scan**

- Directory named `不参与竹影清风工具箱的软件` (case-insensitive).
- The toolbox executable itself, and any loose file whose normalised name starts with `zytoolbox` or `竹影清风pe工具合集`.

**Category directory vs. tool directory** — each top-level directory is a **category directory** if it contains at least one non-hidden subdirectory, or at least two distinct programs directly inside it. Distinct programs are counted after normalising file names and stripping architecture suffixes (`_amd64`, `_x64`, `_x86`, `_x32`, `x64`, `x86`, `x32`, `_64`, `_32`, `64`, `32`), so `foo_x86.exe` + `foo_x64.exe` count as one program. Other top-level directories are **tool directories**.

**Category names and ordering** — directories are sorted A→Z by their raw (lower-cased) folder name. A sorting prefix of 1–3 ASCII alphanumerics followed by `-` (e.g. `A-系统工具`, `01-网络`) is stripped for display, so `D-文件工具` is shown as **文件工具**.

**Two layouts**

- **Category layout** (at least one category directory exists):
  - Every category directory becomes a card. Its non-hidden subdirectories become tools (one entry per subdirectory; see [Main Program Selection](#main-program-selection)). Loose executable / `.lnk` files inside the category directory also become tools, with the file stem as display name.
  - Loose executable / `.lnk` files directly in the root go to a **未分类** category that is always appended last (unless a `cat=未分类` override already created it).
  - Top-level tool directories without a `cat=` override are not listed in this layout (existing behaviour). Use `cat=` in their ini to place them into a category.
- **Flat layout** (no category directories):
  - Each top-level tool directory and each loose root file becomes a tool.
  - Tools are assigned category index 0 (the aggregated **全部** category, `cats[0].count` = total tool count). In the UI, index-0 tools are rendered in a single fallback card titled **其他**.
  - If a folder uses a valid `cat=` override, its virtual category is created and displayed as its own card, and the folder appears only there.

Each category's tools are sorted by display name. Every tool stores: display `name`, `desc` (main executable file name with extension, or shortcut target file name), resolved `path`, category index, cached `exists` flag and icon handle. The `exists` check is performed once at scan time — never per frame.

---

## Main Program Selection

Selection happens per tool directory, in this exact priority order:

### 1. `.lnk` shortcut short-circuit

If the tool directory (or one level of non-hidden subdirectories) contains any `.lnk` files, **all** of them are inserted as individual tools (sorted by name) and scoring is skipped completely. Display name = shortcut file stem; target = parsed shortcut target.

Shortcuts are parsed by a hand-written Shell Link binary reader (no COM / `IShellLink`, works on stripped PE). Target fallback chain:

1. Unicode local path (`LinkInfo` `LocalBasePathOffsetUnicode`, present when `LinkInfo` header ≥ 0x24)
2. ANSI local path (`LocalBasePath`)
3. `WorkingDir` + `RelativePath`
4. `IconLocation` — for MSI advertised shortcuts that only carry this field: strip the trailing `,<index>`, expand `%ENV%` variables (`ExpandEnvironmentStringsW`) and use it only if the file exists
5. `RelativePath` alone

### 2. External ini `main=`

If the directory has `zywtoolsbox.ini` or `zywtoolbox.ini` with `main=<path>`, that path is used directly. See the [ini section](#external-ini-zywtoolsboxini--zywtoolboxini).

### 3. Weighted scoring

Only when neither of the above applies. Candidates are executable files in the directory and one nested subdirectory level (non-hidden). Scoring:

| Rule | Score |
|---|---|
| Stem equals directory name (after normalisation) | **+100** — and exempt from the blacklist |
| Stem starts with directory name, or directory name starts with stem | +60 |
| Stem contains a good keyword: `fm`, `gui`, `main`, `start`, `launch`, `manager`, `mgr`, `tool`, `box`, `管理器`, `主程序`, `工具`, `助手`, `一键` | +40 (once) |
| Extension `.exe` / other executable extension | +20 / +10 |
| Stem contains `x64` or `64` | +8 |
| File size | +1 per MiB, capped at +20 |

**Blacklist** (score −1000, excluded unless exact name match): `unins`, `uninst`, `uninstall`, `setup`, `install`, `update`, `upd`, `crash`, `report`, `feedback`, `helper`, `readme`, `help`, `remove`, `register`, `regsvr`, `卸载`, `更新`, `修复工具`, `说明`.

Candidates with score ≤ −500 are discarded. The highest score wins; ties go to the larger file.

Display name for a folder tool = directory name; `desc` = main executable file name.

---

## External INI (`zywtoolsbox.ini` / `zywtoolbox.ini`)

Place the file inside a tool folder (top-level or inside a category folder).

**File name** — `zywtoolsbox.ini` is checked first, then `zywtoolbox.ini`; the first readable file wins (if it exists but its content is invalid, the second name is not tried).

**Syntax**

```ini
; comments start with ; or #, [sections] are ignored
main=7zFM.exe
cat=Z-我的分类
```

- `key=value`; whitespace around `=` is trimmed; surrounding `"` or `'` are stripped from values.
- Keys are case-insensitive. `main` / `mian` (common typo) are both accepted; `cat` is the category key.
- Empty lines, `;` / `#` comment lines and `[section]` lines are skipped.
- Encoding must be UTF-8 (with or without BOM). An ANSI file containing Chinese paths fails to decode and the whole ini is treated as invalid.
- Paths: absolute, or relative to the ini's own directory (subdirectories allowed). The target must be an existing file (`is_file`), otherwise the ini is invalid.

### `main=<path>`

Pins the main program of this folder, short-circuiting weighted scoring. The first `main`/`mian` line decides; an empty value or a non-existent target invalidates the whole ini (no later `main` line is consulted).

### `cat=<category>`

Forces the folder into a category. Requirements and behaviour:

- **`cat` requires a valid `main` in the same ini** — `main` is a prerequisite of `cat`. If `cat` is present without a valid `main` (missing, empty, or target file does not exist), the whole `cat` is discarded and the folder falls back to the normal automatic flow.
- The folder is removed from automatic processing entirely: `.lnk` shortcuts, scoring and physical placement are all skipped, and the folder appears **exactly once**, in the specified category. This applies to top-level folders and subfolders inside category directories alike; it is also checked before `.lnk`.
- The value is a category display name. Existing categories are matched by display name **ignoring the sort prefix** (`A-` / `01-` etc.) and ASCII case: `cat=文件工具`, `cat=D-文件工具` and `cat=A-文件工具` all resolve to the existing `D-文件工具` category.
- If no existing category matches, a **virtual category** is created (no physical folder). The raw `cat` value is reused as its sort key, so the familiar prefix convention defines its position: `cat=Z-我的分类` sorts among physical category folder names by `z-我的分类`; display name is the prefix-stripped `我的分类`. Multiple folders with the same new category name merge into one category.
- Virtual categories and physical categories are sorted together A→Z by their raw sort key (lower-cased).
- The reserved aggregate category **全部** cannot be a target: `cat=全部` is ignored as a category (the ini still works as a plain `main=` ini).
- `cat=未分类` merges into the 未分类 category (which otherwise is appended last).
- The folder's tool entry keeps display name = folder name and main program = the ini's `main` value.

---

## Launching Tools

Tools are launched with `cmd /c "<path>"` through `CreateProcessW`, with `CREATE_NO_WINDOW` hiding the console window. `COMSPEC` is used if set, otherwise `C:\Windows\System32\cmd.exe`. The working directory is automatically set to the tool's own directory, so tools that rely on sibling DLLs or config files work. Launch failures show a message box with the Win32 error code.

The toolbox manifest requests `requireAdministrator`, so one elevation on startup covers all privileged PE tools.

**打开目录** action: scans all 26 drive letters for `<drive>:\windows\竹影清风文件资源管理器.exe`. If found, it is started with the target directory as its first argument (normal window). If not found, it falls back to the system shell in this order:

1. `ShellExecuteW("open", <dir>)`
2. `ShellExecuteW("open", "explorer.exe", "<dir>")`
3. `cmd /c start "" "<dir>"` (hidden console)

The outcome (or the error) is shown in the non-modal notice.

---

## Command Line: `run:`

Launches a tool silently without showing the toolbox window, then exits immediately. Intended for PE shortcuts, PECmd, batch scripts and other programs.

```bat
竹影清风PE工具合集.exe run:"EasyRCV3.exe"
竹影清风PE工具合集.exe run:EasyRCV
竹影清风PE工具合集.exe run:"硬件检测\AIDA64\AIDA64.EXE"
```

- Accepted prefixes (case-insensitive): `run:`, `/run:`, `-run:`, `--run=`. Surrounding paired quotes are stripped.
- If the argument contains `\` or `/`, it is treated as a path: absolute, or relative to the scanned root; if the file exists it is used directly.
- Otherwise the tool is searched in the scan results with normalised comparison (case-insensitive, alphanumeric characters only):
  - **100** — exact match with main file name (with extension), its stem, or the display name
  - **90** — exact match with the query's stem (when the query had an extension)
  - **60** — prefix match on main file name or display name
  - **40** — substring match on main file name or display name
- Exit codes: `0` launched (or UI closed normally), `2` tool not found (message box), `3` found but launch failed (message box with error code).
- No argument passing to the target tool: the `run:` value is the tool path only.

**Dry-run self-check** — set `ZYWTOOLBOX_DRYRUN=<file>` to write the match result without launching:

```
MATCH	EasyRCV3.exe	D:\...\EasyRCV3.exe
NOMATCH	不存在的东西.exe
```

---

## Command Line: `export:`

Exports the scanned app list, categories and icons, then exits without showing the UI.

```bat
竹影清风PE工具合集.exe export:"D:\apps.json"
```

- Accepted prefixes (case-insensitive): `export:`, `/export:`, `-export:`, `--export=`, and `list:`, `/list:`, `-list:`, `--list=`. Quotes are stripped.
- Output: `<out>.json` (UTF-8, no BOM) plus an `icons\` directory next to it containing one 48×48 RGBA PNG per app. Existing files with the same names are overwritten; unrelated files in `icons\` are not deleted.
- JSON `schema` is `zytoolbox.apps.v1`:

```json
{
  "schema": "zytoolbox.apps.v1",
  "title": "竹影清风PE工具合集",
  "root": "X:\\Tools",
  "version": "v2.0.0",
  "app_count": 44,
  "categories": [ { "index": 0, "name": "全部", "count": 44 } ],
  "apps": [
    {
      "name": "记事本",
      "path": "X:\\Tools\\系统工具\\记事本\\notepad.exe",
      "category": "系统工具",
      "category_index": 1,
      "desc": "notepad.exe",
      "icon": "icons/000_记事本.png",
      "icon_base64": "data:image/png;base64,..."
    }
  ]
}
```

  - `categories[0]` is always the aggregate **全部** with `count` = total apps; real categories start at index 1.
  - `icon` is the PNG path relative to the JSON directory, `null` if PNG writing is unavailable. `icon_base64` is a self-contained data URI, `null` only if icon extraction failed.
  - Icon file names use a three-digit app index prefix and sanitise `\ / : * ? " < > |` and control characters to `_`; names are capped at 48 characters, empty names become `icon`.
- The in-app menu item `导出列表` performs the same export to `<root>\工具箱应用列表.json` on a background thread; an `exporting` guard prevents concurrent exports.
- Exit codes: `0` success, `4` write failure (message box; error text also written to `ZYWTOOLBOX_EXPORT_ERROR` if set).
- Related environment variables:
  - `ZYWTOOLBOX_EXPORT_MARK=<file>` — on success writes `OK\t<app count>\t<output path>\n`.
  - `ZYWTOOLBOX_EXPORT_OPEN=1` — open the output directory after a CLI export.
  - `ZYWTOOLBOX_EXPORT_ERROR=<file>` — write the failure reason text on error.

The PNG encoder and base64 encoder are implemented in-tree with no extra dependencies (stored-deflate zlib stream + CRC32/Adler32).

---

## Icons

- Extraction: `PrivateExtractIconsW(path, 0, size, size, ...)` at 48 px; fallback `SHGetFileInfoW(SHGFI_ICON | SHGFI_LARGEICON)`.
- Decoding: `GetIconInfo` → `hbmColor` / `hbmMask` → `GetDIBits` into top-down 32 bpp BGRA. No GDI blending.
- **True alpha**: if the 32 bpp colour bitmap has any non-zero alpha, alpha is preserved as-is. For legacy icons without alpha, the 1-bit AND mask is used (mask height = 2× colour height; white pixel = transparent) to rebuild alpha. Colour-less monochrome icons get a white base.
- The same `extract_rgba` routine feeds both the UI (48 px `image::Handle`) and the exporter (48 px PNG).

---

## Wallpaper & Themes

- **Default theme: Bing daily wallpaper.** Background fetch: `https://cn.bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=zh-CN`. Up to 8 image URLs are cached in memory for the session; `下一张` advances within this batch.
- **WinHTTP is loaded dynamically** at runtime (`LoadLibraryW("winhttp.dll")` + `GetProcAddress` for 10 functions; cached in a `OnceLock`). If any export is missing, the wallpaper silently falls back. HTTPS certificate errors are ignored (`WINHTTP_OPTION_SECURITY_FLAGS`) because minimal PE certificate stores are often incomplete. Per-stage timeouts: resolve 2 s, connect 3 s, send 4 s, receive 5 s; user agent `ZYWToolBox/2.0`.
- **Fallback chain**: live Bing → local cache `<exe dir>\cache\wallpaper.jpg` → solid colour fallback. Every failure is silent and never blocks or breaks the toolbox.
- **Processing**: JPEG decode → cover crop + resize to the physical window size (triangle filter, pre-scaled 1:1 so software rendering never scales per frame) → theme colour extraction → darkness detection → 10 % lighten → display.
- **Theme colour extraction**: the wallpaper is quantised into a 4-bit-per-channel RGB histogram (4096 buckets, ~20,000 sampled pixels); the most populous bucket's average colour is taken and clamped in HSL to lightness 0.62–0.80 and saturation 0.10–0.40. This colour tints the translucent glass cards (alpha 0.62). On dark wallpapers cards are darkened (×0.25, alpha 0.88) so white text stays readable.
- **Automatic dark-wallpaper handling**: average relative luminance of the top 18 % and of the whole image is measured after the 10 % lighten. Below 0.50, title-bar text turns light (top dark) or body text turns light (whole image dark). Pending results only take effect once the wallpaper is actually shown.
- **Solid themes** — 10 palettes, same set as 竹影清风PE启动核心: 竹青, 蓝, 绿, 黄, 红, 紫, 橙, 青, 粉, 灰 (each has a light background and an accent colour). Solid cards are an opaque blend of background and accent; hover/pressed states derive from the same theme. Before the wallpaper is ready, the same solid-theme card colours are used instead of grey.
- The top-level view stack: background layer (wallpaper or solid colour) → title bar + scrollable content → optional menu overlay → optional notice overlay.

---

## Window Behaviour & DPI

- `SetProcessDPIAware()` at startup.
- Work area from `SystemParametersInfoW(SPI_GETWORKAREA)`, falling back to `GetSystemMetrics(SM_CXSCREEN/CYSCREEN)` with a minimum of 640×480. DPI scale from `GetDeviceCaps(LOGPIXELSX) / 96` (valid range 48–480 DPI).
- Logical window size = `min((screen work − 16) / scale, 1080) × min((screen work − 16) / scale, 720)`, clamped to at least 520×380. Minimum size = `min(width, 820) × min(height, 520)`.
- After the first resize event, if the physical size still exceeds the work area by 8 px, the window is resized once to fit (minimum 480×360 logical).
- The custom title bar is 38 px tall; window buttons are 46 px wide. The window radius is 14 logical px × DPI.

---

## WinPE Compatibility

- **Static CRT** via `.cargo/config.toml` (`-C target-feature=+crt-static` for `x86_64-pc-windows-msvc` and `i686-pc-windows-msvc`) — no `vcruntime` / `ucrtbase` needed.
- **Import table** contains only standard Windows/PE system DLLs (kernel32, user32, gdi32, shell32, advapi32, ole32, imm32, uxtheme, ntdll, dwmapi, bcryptprimitives, api-ms-win-core-synch …, all standard on typical Win10/11 PE). `dwmapi.dll` is a load-time import required by winit's window creation; it is normally present in PE. A `/DELAYLOAD:dwmapi.dll` + delay-import hook experiment was abandoned because writing `__pfnDliNotifyHook2` crashed with `0xC0000005`.
- **`winhttp.dll` is not in the import table** — loaded on demand; missing DLL/network degrades the wallpaper silently.
- **No COM** for shortcut parsing; **pure GDI** for rounded window regions; in-tree PNG / base64 / JSON string escaping.
- **`windows_subsystem = "windows"`** — GUI subsystem, no console output. All automation results are delivered via output files and exit codes.
- Window rounding and frame suppression handle late-created windows (SmartScreen, slow PE media): the worker retries for 30 s and the helpers self-heal on resize / focus / wallpaper ready.

---

## Environment Variables

| Variable | Purpose |
|---|---|
| `ZYWPECORE_TOOLS` | Override the scan root (must be an existing directory) |
| `ZYWTOOLBOX_DUMP=<file>` | Run one scan, write the report (`title`, root, elapsed, category/tool counts and every tool per category) as UTF-16LE with BOM, then exit |
| `ZYWTOOLBOX_SCREEN=1024x768` | Pretend the screen work area is this size (≥ 320×240), for reproducing PE layouts on a normal PC |
| `ZYWTOOLBOX_DRYRUN=<file>` | With `run:`: write `MATCH` / `NOMATCH` result instead of launching |
| `ZYWTOOLBOX_EXPORT_MARK=<file>` | With `export:`: write `OK\t<count>\t<path>` on success |
| `ZYWTOOLBOX_EXPORT_OPEN=1` | With `export:`: open the output directory when done |
| `ZYWTOOLBOX_EXPORT_ERROR=<file>` | With `export:`: write the error message on failure |

---

## Building

Requirements: Rust with the MSVC toolchain (<https://rustup.rs>) and optionally the Windows SDK `rc.exe` (if found, [`build.rs`](build.rs) compiles `res/app.rc` to embed the icon, manifest and version resource; if not found it is skipped with a warning).

```bat
build_toolbox.bat              :: x64 build + deploy
build_toolbox.bat x86          :: x86 (32-bit PE) build + deploy
build_toolbox.bat x64 1        :: serial build (-j 1), use when virtual memory is tight
build_toolbox.bat check        :: build + deploy + scan self-check (writes scan.txt)
build_toolbox.bat clean        :: cargo clean, then rebuild
```

- The script checks the target std with `rustup target list`, adds it if missing, runs `cargo build --release --target <triple>`, and copies the output to `dist\竹影清风PE工具合集.exe`. If a sibling `..\资源\Tools\` or `..\Tools\` directory exists, the exe is synced there too.
- If the build fails with `0xc0000409` / “页面文件太小” / `memory allocation ... failed`, reduce parallelism (`build_toolbox.bat x64 1`) or enlarge the page file.
- Release profile: `opt-level = 2`, `codegen-units = 1`, `strip = true`, no incremental compilation.
- Version resource: `2.0.0.0`, Company `FirTeam`, Product `ZYW PE ToolBox`, OriginalFilename `ZYWToolBox.exe`, Copyright `(C) 2026 FirTeam`.
- Unit tests: `cargo test` covers tile column layout, title derivation, solid palette, path normalisation, root resolution, file-manager candidates, virtual-scroll geometry, wallpaper darkness detection and solid-theme card colours.

---

## Project Structure

```
.
├── src/main.rs              All application source (single file, ~4,100 lines)
├── res/
│   ├── app.ico              Application icon
│   ├── app.manifest         requireAdministrator, Win7–Win11 compatibility
│   └── app.rc               Icon + manifest + VERSIONINFO resource script
├── docs/
│   ├── 竹影清风PE工具合集.md               Interface, features, selection rules (Chinese)
│   ├── 竹影清风PE工具合集-命令行调用.md    run: external call reference (Chinese)
│   └── 竹影清风PE工具合集-外置导出接口.md  export: JSON/PNG interface reference (Chinese)
├── .cargo/config.toml       Static CRT flags for x64 / x86 MSVC
├── Cargo.toml / Cargo.lock  Dependencies and exact version lock
├── build.rs                 Embeds icon / manifest / version through rc.exe
├── build_toolbox.bat        Build + deploy + self-check script (GBK encoded)
├── README.md                This file (English first, Chinese below)
├── 归档说明.md               Source archive notes (Chinese)
└── LICENSE                  Apache License 2.0
```

---

## License

[Apache License 2.0](LICENSE) — Copyright (C) 2026 FirTeam.

---
---

# 中文说明

**竹影清风PE工具合集 (ZYWToolBox) v2.0.0** —— 用 Rust + iced 0.13 编写的单文件 Windows / WinPE 工具启动器。
把它丢进任意工具目录，双击即用：自动按文件夹分类、自动识别每个工具的主程序、提取程序原始图标，并以无边框壁纸毛玻璃界面呈现。

竹影清风制作 · FirTeam出品 · Rust + iced 0.13 · Windows x64 / x86 · Apache-2.0

> 本 README 默认显示英文，完整中文说明见本节；更详细的专题文档见 [`docs/`](docs/)。预编译 x64 版本见 [GitHub Releases](../../releases)。

## 目录

- [概览](#概览)
- [快速开始](#快速开始)
- [界面](#界面)
- [扫描规则](#扫描规则)
- [主程序挑选规则](#主程序挑选规则)
- [外置 ini（zywtoolsbox.ini / zywtoolbox.ini）](#外置-ini-zywtoolsboxini--zywtoolboxini)
- [启动工具](#启动工具)
- [命令行 run:](#命令行-run)
- [命令行 export:](#命令行-export)
- [图标](#图标)
- [壁纸与主题](#壁纸与主题)
- [窗口行为与 DPI](#窗口行为与-dpi)
- [WinPE 兼容](#winpe-兼容)
- [环境变量](#环境变量)
- [编译](#编译)
- [项目结构](#项目结构)
- [许可证](#许可证)

## 概览

- **零配置扫描** —— 自动确定工具根目录，目录内容变化在重新扫描时即时反映（启动即扫、窗口重获焦点自动扫、菜单「刷新」手动扫）。
- **自动分类** —— 一级子目录即分类，以可折叠卡片展示。
- **自动识别主程序** —— 每个工具目录严格按优先级：`.lnk` 快捷方式 → `zywtoolsbox.ini` 的 `main=` → 加权评分。
- **`cat=` 强制归类** —— ini 可把文件夹强制挂到任意现有分类或新建虚拟分类，完全跳过 `.lnk`、评分与物理位置归类。
- **真 alpha 原始图标** —— 通过 `PrivateExtractIconsW` / `GetIconInfo` / `GetDIBits` 提取（带 `SHGetFileInfoW` 与旧式 1bpp 掩码回退），不画替代图标。
- **沉浸式界面** —— 无边框圆角窗口、自绘标题栏、Bing 每日壁纸毛玻璃卡片或 10 套纯色主题、可折叠分类、桌面快捷方式风格工具格子、虚拟滚动。
- **纯软件渲染** —— iced 仅启用 `tiny-skia`（不启用 wgpu），WinPE 无 GPU 驱动亦可运行。
- **WinPE 优先** —— 静态 CRT（`+crt-static`）、`winhttp.dll` 运行期动态加载、`.lnk` 解析不依赖 COM、窗口圆角用纯 GDI。
- **外置接口** —— `run:"<工具>"` 静默启动指定工具；`export:"<json>"` 导出应用列表 / 分类 / 图标（JSON + PNG）。

单文件源码：[`src/main.rs`](src/main.rs)（约 4100 行）。依赖：`iced 0.13`（tiny-skia 渲染器）、`windows-sys 0.61`（Win32 FFI）、`image 0.24`（仅 JPEG 解码）。

## 快速开始

1. 把 `ZYWToolBox.exe`（或 `竹影清风PE工具合集.exe`）放进要管理的目录，例如 `X:\Tools\`。
2. 双击运行。首次启动会请求一次管理员权限（清单 `requireAdministrator`），之后从这里启动需要提权的 PE 工具不会再逐个弹 UAC。
3. 工具箱自动扫描所在目录并展示全部分类与工具，点击格子即可启动。

**根目录解析顺序**

1. 环境变量 `ZYWPECORE_TOOLS`（若指向已存在目录）；
2. `<exe 所在目录>\Tools`（正式 PE 布局）；
3. 向上最多 3 层查找 `Tools`（开发布局：`<源码>\target\...\release\` → `<源码>\Tools`）；
4. 否则为 exe 所在目录本身。

窗口标题随根目录自适应：根目录名为 `Tools`（或构建目录名含 `release` / `debug`）时显示 **竹影清风PE工具合集**；其他目录名显示 **竹影清风<目录名>工具箱**。

## 界面

- **无边框沉浸式窗口** —— 去掉系统标题栏与边框（`decorations: false`），38 px 高的自绘标题栏是唯一标题栏：
  - 整条标题栏都是拖动区（鼠标按下即 `ReleaseCapture` + `WM_NCLBUTTONDOWN`/`HTCAPTION`）；
  - 右侧：「三」字菜单按钮、最小化 `—`、关闭 `×`（悬停变红）；
  - 壁纸顶部偏暗时标题与按钮文字自动转白；
  - 通过 `SetWindowLongPtrW` 子类化窗口过程：`WM_NCACTIVATE` 返回 1、`WM_NCPAINT` 返回 0，其余消息转回 winit 原过程，杜绝失焦 / 激活时经典 Win32 边框闪现。
- **右上角「三」字菜单**（不透明面板覆盖在内容上方，点击空白处收起）：
  - `纯色主题` —— 切换到纯色主题；
  - `切换颜色（当前颜色名）` —— 在 10 套纯色主题间轮换；
  - `bing主题` —— 切回 Bing 每日壁纸；
  - `下一张` —— 拉取本批 Bing 清单里的下一张壁纸（并切回 Bing 主题）；
  - `导出列表` —— 导出应用到 `<根目录>\工具箱应用列表.json`（后台线程执行）；
  - `打开目录` —— 打开扫描根目录（优先竹影清风文件资源管理器，见下）；
  - `刷新` —— 重新扫描；
  - `关于` —— 版本、版权、根目录、工具 / 分类数量（窗口内非模态提示）。
- **分类卡片** —— 主题色半透明毛玻璃卡片，无边框。卡片标题是一整行可点击横条：`▼/▲` 折叠箭头（GB2312 符号，任何中文字体都有）、分类名、`N 个` 数量；点击折叠 / 展开。空分类显示「该分类下没有可识别的程序」。
- **工具格子** —— 桌面快捷方式风格：上方 40 px 图标、下方 11 px 名称；格子高 84 px、最小宽 84 px、间距 8 px、每行最多 10 列（1024 px 宽窗口可排 10 个）。目标文件不存在的条目显示为 **未找到**。图标在扫描时一次性提取并缓存。
- **非模态提示** —— 右下角 400 px 宽的提示面板（带 `关闭` 按钮），用于导出结果、关于、打开目录反馈。UI 线程不使用模态 `MessageBoxW`，避免界面假死。
- **自动刷新** —— 窗口重获焦点且距上次扫描超过 1.5 s 时自动重扫。
- **字体**：Microsoft YaHei UI；渲染：tiny-skia 软件光栅化，关闭抗锯齿以保证滚动流畅。
- **虚拟滚动** —— 只构建与视口相交（含少量余量）的卡片与格子行，其余用等高空占位；控件树用 `iced::widget::lazy` 缓存，缓存键包含内容修订号、窗口宽度、折叠集合、主题状态位、0.5 px 量化滚动偏移与视口高度。
- **窗口圆角** —— `SetWindowRgn` + `CreateRoundRectRgn`（纯 GDI，不依赖 DWM）；半径 = 14 逻辑像素 × DPI 系数，窗口 / 卡片 / 格子 / 按钮统一。尺寸变化、重获焦点、壁纸就绪时重新套用；后台工作线程最多等待 30 s 寻找窗口句柄，并带自愈逻辑。

## 扫描规则

识别的可执行扩展名：`exe`、`bat`、`cmd`、`wcs`、`msc`、`cpl`；快捷方式：`.lnk`。
名称以 `.` 或 `$` 开头的隐藏项一律忽略。

**根目录扫描排除**

- 名为 `不参与竹影清风工具箱的软件` 的文件夹（不区分大小写）；
- 工具箱自身 exe，以及规范化名称以 `zytoolbox` 或 `竹影清风pe工具合集` 开头的散落文件。

**分类目录与工具目录** —— 一级目录满足以下任一条件即为**分类目录**：含至少一个非隐藏子目录，或直接内含至少 2 个不同软件。统计不同软件时会规范化文件名并剥离架构后缀（`_amd64`、`_x64`、`_x86`、`_x32`、`x64`、`x86`、`x32`、`_64`、`_32`、`64`、`32`），因此 `foo_x86.exe` 与 `foo_x64.exe` 视为同一个软件。其余一级目录为**工具目录**。

**分类名与排序** —— 目录按文件夹原名（转小写）A→Z 排序；文件夹名中 1~3 位 ASCII 字母数字 + `-` 的排序前缀（如 `A-系统工具`、`01-网络`）只参与排序，显示时剥掉，因此 `D-文件工具` 显示为 **文件工具**。

**两种布局**

- **分类布局**（存在至少一个分类目录）：
  - 每个分类目录成为一张卡片。其非隐藏子目录各成为一个工具条目（规则见[主程序挑选规则](#主程序挑选规则)）；分类目录里散落的可执行文件 / `.lnk` 直接成为工具条目，显示名取文件主名。
  - 根目录下散落的可执行文件 / `.lnk` 归入 **未分类** 分类，固定排在最后（若 `cat=未分类` 已创建则并入）。
  - 根目录下未被 `cat=` 指定的普通工具目录在此布局下不显示（既有行为）；需要显示时在其 ini 中写 `cat=`。
- **平铺布局**（没有任何分类目录）：
  - 根目录下每个工具目录、每个散落文件各成为一个工具，全部分类下标为 0（聚合分类 **全部**，`cats[0].count` = 工具总数）；界面上下标 0 的工具统一显示在一张名为 **其他** 的卡片里。
  - 若某目录写了有效的 `cat=`，则新建对应虚拟分类卡片，该目录只在其中出现。

每个分类内的工具按显示名排序。工具条目保存：显示名 `name`、`desc`（主程序文件名含扩展名，或快捷方式目标文件名）、解析后的 `path`、分类下标、扫描时缓存的 `exists`（不在渲染时反复 stat）与图标句柄。

## 主程序挑选规则

按工具目录为单位，严格按以下优先级：

### 1. `.lnk` 快捷方式短路

工具目录（及其下一层非隐藏子目录）中只要存在 `.lnk`，就把它们全部按名称排序后逐个作为工具条目插入，完全跳过评分。显示名取快捷方式文件名主名，目标取解析结果。

`.lnk` 由手写的 Shell Link 二进制解析器解析（不走 COM / `IShellLink`，精简 PE 可用）。目标回退链：

1. Unicode 本地路径（`LinkInfo` `LocalBasePathOffsetUnicode`，LinkInfo 头 ≥ 0x24 时）；
2. ANSI 本地路径（`LocalBasePath`）；
3. `WorkingDir` + `RelativePath`；
4. `IconLocation` —— 针对只有此字段的 MSI 宣传式快捷方式：去掉末尾 `,<序号>`，用 `ExpandEnvironmentStringsW` 展开 `%环境变量%`，文件存在才采用；
5. `RelativePath`。

### 2. 外置 ini `main=`

目录内有 `zywtoolsbox.ini` 或 `zywtoolbox.ini` 且写了 `main=<路径>` 时直接采用该路径（详见[外置 ini](#外置-ini-zywtoolsboxini--zywtoolboxini)）。

### 3. 加权评分

前两者都不适用时才评分。候选为目录自身及下一层子目录中的非隐藏可执行文件：

| 规则 | 分值 |
|---|---|
| 主名（规范化后）与目录名相同 | **+100**，且豁免黑名单 |
| 主名以目录名开头，或目录名以主名开头 | +60 |
| 主名含加分关键词：`fm`、`gui`、`main`、`start`、`launch`、`manager`、`mgr`、`tool`、`box`、`管理器`、`主程序`、`工具`、`助手`、`一键` | +40（只加一次） |
| 扩展名为 `.exe` / 其他可执行扩展名 | +20 / +10 |
| 主名含 `x64` 或 `64` | +8 |
| 体积 | 每 MiB +1，上限 +20 |

**黑名单**（直接 −1000 淘汰，同名匹配除外）：`unins`、`uninst`、`uninstall`、`setup`、`install`、`update`、`upd`、`crash`、`report`、`feedback`、`helper`、`readme`、`help`、`remove`、`register`、`regsvr`、`卸载`、`更新`、`修复工具`、`说明`。

评分 ≤ −500 的候选丢弃；最高分者胜出，同分取体积更大的。

目录类工具的显示名取目录名；`desc` 取主程序文件名。

## 外置 ini（zywtoolsbox.ini / zywtoolbox.ini）

把 ini 放进工具文件夹（根目录下或分类目录内均可）。

**文件名** —— 先找 `zywtoolsbox.ini`，再找 `zywtoolbox.ini`；取第一个能读到的文件（若它存在但内容无效，不会再尝试第二个文件名）。

**语法**

```ini
; 注释以 ; 或 # 开头，[节名] 行会被忽略
main=7zFM.exe
cat=Z-我的分类
```

- `键=值`；等号两边空白自动去除；值首尾成对的 `"` 或 `'` 自动去掉。
- 键名不区分大小写；`main` 与常见误拼 `mian` 都识别；分类键为 `cat`。
- 空行、`;` / `#` 注释行、`[节名]` 行跳过。
- 编码必须为 UTF-8（带 BOM 或不带均可）；ANSI 中文路径无法解码时整个 ini 视为无效。
- 路径可为绝对路径，或相对 ini 所在目录的路径（可含子目录）；目标必须是真实存在的文件（`is_file`），否则 ini 无效。

### `main=<路径>`

指定本目录的主程序，短路加权评分。以第一条 `main`/`mian` 为准；值为空或目标文件不存在时整个 ini 无效（不再看后面的 `main` 行）。

### `cat=<分类>`

强制归类。条件与行为：

- **`cat` 必须与同一 ini 里的有效 `main` 同时存在**（`main` 是 `cat` 的前提）。只写 `cat` 而没有有效 `main`（缺失、为空、或目标文件不存在）时，整条 `cat` 作废，退回正常自动流程。
- 该文件夹完全退出自动处理：`.lnk`、评分、物理位置归类全部跳过，只在指定分类里出现**一次**。根目录下的文件夹和分类目录内的子文件夹都适用；判断时机在 `.lnk` 之前。
- 值为分类显示名。匹配现有分类时忽略排序前缀（`A-` / `01-` 等）和 ASCII 大小写：`cat=文件工具`、`cat=D-文件工具`、`cat=A-文件工具` 都会命中现有的 `D-文件工具` 分类。
- 匹配不到现有分类时创建**虚拟分类**（没有物理文件夹）。`cat` 原始值直接作为排序键，沿用排序前缀约定：`cat=Z-我的分类` 按 `z-我的分类` 与物理分类文件夹名一起排序，显示名剥掉前缀为「我的分类」。多个文件夹写同一个新分类名时合并进同一个分类。
- 虚拟分类与物理分类统一按原始排序键（小写）A→Z 排列。
- 保留的聚合分类 **全部** 不能作为目标：`cat=全部` 会被当作未写 `cat`（ini 仍按普通 `main=` ini 生效）。
- `cat=未分类` 并入未分类分类（否则该分类固定排在最后）。
- 被指定文件夹的条目：显示名取目录名，主程序取 ini 的 `main`。

## 启动工具

通过 `CreateProcessW` 执行 `cmd /c "<路径>"`，并用 `CREATE_NO_WINDOW` 隐藏 cmd 黑窗；`COMSPEC` 存在时使用它，否则回退 `C:\Windows\System32\cmd.exe`。工作目录自动设为工具所在目录，依赖同目录 DLL / 配置文件的工具可正常运行。启动失败会弹窗显示 Win32 错误码。

工具箱清单声明 `requireAdministrator`，启动时提权一次即可覆盖后续需要管理员权限的 PE 工具。

**打开目录**：遍历 A–Z 全部 26 个盘符，查找 `<盘符>:\windows\竹影清风文件资源管理器.exe`；找到则以目标目录为第一个参数启动它（正常窗口）；找不到则依次回退系统方式：

1. `ShellExecuteW("open", <目录>)`；
2. `ShellExecuteW("open", "explorer.exe", "<目录>")`；
3. `cmd /c start "" "<目录>"`（隐藏控制台）。

结果（成功路径或错误）显示在非模态提示中。

## 命令行 run:

不显示工具箱界面，静默启动指定工具后立即退出，供 PE 快捷方式、PECmd、批处理或其他程序调用。

```bat
竹影清风PE工具合集.exe run:"EasyRCV3.exe"
竹影清风PE工具合集.exe run:EasyRCV
竹影清风PE工具合集.exe run:"硬件检测\AIDA64\AIDA64.EXE"
```

- 前缀（不区分大小写）：`run:`、`/run:`、`-run:`、`--run=`；自动去掉首尾成对引号。
- 参数含 `\` 或 `/` 时按路径处理：绝对路径或相对扫描根目录，文件存在即直接使用。
- 否则在扫描结果中按规范化名称（忽略大小写与非字母数字）匹配：
  - **100** —— 主程序文件名（含扩展名）、主程序去扩展名或显示名完全相等；
  - **90** —— 与查询去扩展名后完全相等；
  - **60** —— 主程序文件名或显示名前缀匹配；
  - **40** —— 主程序文件名或显示名包含匹配。
- 退出码：`0` 已启动（或界面正常关闭）；`2` 未找到工具（弹窗）；`3` 已找到但启动失败（弹窗含错误码）。
- 不支持向目标工具传参：`run:` 的值只作为工具路径。

**干跑自检** —— 设置 `ZYWTOOLBOX_DRYRUN=<文件>` 只写匹配结果、不启动：

```
MATCH	EasyRCV3.exe	D:\...\EasyRCV3.exe
NOMATCH	不存在的东西.exe
```

## 命令行 export:

导出扫描到的应用清单、分类与图标后退出，不显示界面。

```bat
竹影清风PE工具合集.exe export:"D:\apps.json"
```

- 前缀（不区分大小写）：`export:`、`/export:`、`-export:`、`--export=`，以及 `list:`、`/list:`、`-list:`、`--list=`；自动去引号。
- 输出：`<输出>.json`（UTF-8 无 BOM），以及同目录 `icons\` 下每个应用一张 48×48 RGBA PNG 图标。只覆盖同名文件，不删除 `icons\` 中其他文件。
- JSON `schema` 固定为 `zytoolbox.apps.v1`，字段见英文部分示例：
  - `categories[0]` 恒为聚合分类 **全部**，`count` 为应用总数；真实分类从下标 1 开始。
  - `icon` 为相对 JSON 所在目录的 PNG 路径，PNG 无法写入时为 `null`；`icon_base64` 为自包含 data URI，仅在图标提取失败时为 `null`。
  - 图标文件名带三位应用序号前缀，`\ / : * ? " < > |` 及控制字符替换为 `_`，名称截断到 48 个字符，空名称回退为 `icon`。
- 界面菜单「导出列表」在后台线程执行同样导出，输出到 `<根目录>\工具箱应用列表.json`；`exporting` 标志防止并发写同一 JSON / icons 目录。
- 退出码：`0` 成功；`4` 写入失败（弹窗；若设置 `ZYWTOOLBOX_EXPORT_ERROR` 同时写入错误文本）。
- 相关环境变量：
  - `ZYWTOOLBOX_EXPORT_MARK=<文件>` —— 成功后写 `OK\t<应用数>\t<输出路径>\n`；
  - `ZYWTOOLBOX_EXPORT_OPEN=1` —— 命令行导出成功后打开输出目录；
  - `ZYWTOOLBOX_EXPORT_ERROR=<文件>` —— 失败时写入原因文本。

PNG 编码器与 base64 编码器均为内置实现、零额外依赖（stored deflate zlib 流 + CRC32/Adler32）。

## 图标

- 提取：`PrivateExtractIconsW(path, 0, size, size, ...)`（48 px）；失败回退 `SHGetFileInfoW(SHGFI_ICON | SHGFI_LARGEICON)`。
- 解码：`GetIconInfo` → `hbmColor` / `hbmMask` → `GetDIBits` 读为顶向下 32bpp BGRA，不经 GDI 混合。
- **真 alpha**：32bpp 颜色位图存在非零 alpha 时原样保留（半透明边缘精确）；旧式无 alpha 图标用 1bpp AND 掩码重建（掩码高度 = 2× 颜色高；白色像素 = 透明）；无颜色位图的纯单色图标用白底。
- 界面（48 px `image::Handle`）与导出（48 px PNG）共用同一份 `extract_rgba`，所见即所得。

## 壁纸与主题

- **默认主题：Bing 每日壁纸**。后台请求 `https://cn.bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=zh-CN`，会话内缓存最多 8 张图片 URL；「下一张」在本批清单内轮换。
- **WinHTTP 运行期动态加载**：`LoadLibraryW("winhttp.dll")` + `GetProcAddress` 取 10 个函数（`OnceLock` 缓存）；任一导出缺失则整体放弃并静默降级。为兼容证书库不全的 PE，忽略 HTTPS 证书类错误（`WINHTTP_OPTION_SECURITY_FLAGS`）；分阶段超时：解析 2 s、连接 3 s、发送 4 s、接收 5 s；UA 为 `ZYWToolBox/2.0`。
- **兜底链**：Bing 实时 → 本地缓存 `<exe目录>\cache\wallpaper.jpg` → 纯色兜底。任何失败都静默处理，不影响工具箱运行。
- **处理流程**：JPEG 解码 → 按窗口物理尺寸居中裁切缩放（Triangle，预缩放 1:1，软件渲染不再逐帧缩放）→ 提取主题色 → 检测明暗 → 整体提亮 10% → 显示。
- **主题色提取**：对壁纸做 4bit/通道 RGB 量化直方图（4096 桶，约采样 2 万像素），取最大桶平均色，再在 HSL 空间钳制到亮度 0.62–0.80、饱和度 0.10–0.40；该颜色作为毛玻璃卡片底色（alpha 0.62）。深色壁纸时卡片压暗（×0.25，alpha 0.88），保证白字可读。
- **壁纸明暗自适应**：按提亮 10% 后的相对亮度计算顶部 18% 与整图平均亮度，低于 0.50 时标题栏文字转浅色（顶部偏暗）或正文文字转浅色（整体偏暗）；后台结果在壁纸真正显示后才提交生效。
- **纯色主题** —— 10 套配色，与「竹影清风PE启动核心」一致：竹青、蓝、绿、黄、红、紫、橙、青、粉、灰（各有浅色背景与强调色）。纯色模式下卡片是不透明的主题背景色 + 强调色混合；悬停 / 按下态同色系派生。壁纸未就绪时也使用同一套纯色主题卡片配色，不退回灰色。
- 界面图层顺序：背景层（壁纸或纯色）→ 标题栏 + 可滚动内容区 → 可选菜单浮层 → 可选提示浮层。

## 窗口行为与 DPI

- 启动调用 `SetProcessDPIAware()`。
- 工作区来自 `SystemParametersInfoW(SPI_GETWORKAREA)`，失败回退 `GetSystemMetrics(SM_CXSCREEN/CYSCREEN)`（最小 640×480）；DPI 系数 = `GetDeviceCaps(LOGPIXELSX) / 96`（有效范围 48–480 DPI）。
- 逻辑窗口尺寸 = `min((工作区 − 16) / 系数, 1080) × min((工作区 − 16) / 系数, 720)`，下限 520×380；最小尺寸 = `min(宽, 820) × min(高, 520)`。
- 首次尺寸事件后若物理尺寸仍超出工作区 8 px，主动缩回一次（逻辑下限 480×360）。
- 自绘标题栏高 38 px，窗口按钮宽 46 px；窗口圆角半径 14 逻辑像素 × DPI。

## WinPE 兼容

- **静态 CRT**：`.cargo/config.toml` 为 `x86_64-pc-windows-msvc` 与 `i686-pc-windows-msvc` 设置 `-C target-feature=+crt-static`，无 `vcruntime` / `ucrtbase` 依赖。
- **导入表**仅含标准 Windows / PE 系统 DLL（kernel32、user32、gdi32、shell32、advapi32、ole32、imm32、uxtheme、ntdll、dwmapi、bcryptprimitives、api-ms-win-core-synch 等，均为 Win10/11 PE 标配）。`dwmapi.dll` 是 winit 建窗所需的加载期导入，PE 通常自带；曾试 `/DELAYLOAD:dwmapi.dll` + delayimp 失败钩子，因写 `__pfnDliNotifyHook2` 触发 `0xC0000005` 已放弃。
- **`winhttp.dll` 不在导入表** —— 运行期按需加载，缺失时壁纸静默降级。
- 快捷方式解析不依赖 COM；窗口圆角纯 GDI；PNG / base64 / JSON 字符串转义均为内置实现。
- **`windows_subsystem = "windows"`** —— GUI 子系统程序，无控制台输出，自动化调用一律通过输出文件与退出码交付结果。
- 圆角与边框抑制逻辑能应对窗口晚创建（SmartScreen、慢速 PE 介质）：后台线程重试 30 s，并在尺寸变化 / 焦点 / 壁纸就绪时自愈。

## 环境变量

| 变量 | 作用 |
|---|---|
| `ZYWPECORE_TOOLS` | 指定扫描根目录（须为已存在目录） |
| `ZYWTOOLBOX_DUMP=<文件>` | 扫描一次后把报告（标题、根目录、耗时、分类 / 工具数及每个分类下的全部工具）以 UTF-16LE 带 BOM 写出并退出 |
| `ZYWTOOLBOX_SCREEN=1024x768` | 假定屏幕工作区为该尺寸（≥ 320×240），用于在普通电脑上复现 PE 布局 |
| `ZYWTOOLBOX_DRYRUN=<文件>` | 配合 `run:`：只写 `MATCH` / `NOMATCH` 结果，不启动 |
| `ZYWTOOLBOX_EXPORT_MARK=<文件>` | 配合 `export:`：成功后写 `OK\t<数量>\t<路径>` |
| `ZYWTOOLBOX_EXPORT_OPEN=1` | 配合 `export:`：导出完成后打开输出目录 |
| `ZYWTOOLBOX_EXPORT_ERROR=<文件>` | 配合 `export:`：失败时写入错误信息 |

## 编译

需要 Rust（MSVC toolchain，<https://rustup.rs>）；可选 Windows SDK `rc.exe`（[`build.rs`](build.rs) 找到它时把 `res/app.rc` 编译进 exe，嵌入图标、清单与版本信息；找不到会跳过并告警）。

```bat
build_toolbox.bat              :: x64 编译 + 部署
build_toolbox.bat x86          :: x86（32 位 PE）编译 + 部署
build_toolbox.bat x64 1        :: 串行编译（-j 1，虚拟内存紧张时用）
build_toolbox.bat check        :: 编译 + 部署 + 扫描自检（写 scan.txt）
build_toolbox.bat clean        :: cargo clean 后重新编译
```

- 脚本自动检查目标平台 std（缺失时 `rustup target add`），执行 `cargo build --release --target <triple>`，并把产物复制为 `dist\竹影清风PE工具合集.exe`；若上一级存在 `..\资源\Tools\` 或 `..\Tools\` 目录也同步过去。
- 若编译报 `0xc0000409` /「页面文件太小」/ `memory allocation ... failed`，降低并行度（`build_toolbox.bat x64 1`）或调大虚拟内存。
- Release 配置：`opt-level = 2`、`codegen-units = 1`、`strip = true`、关闭增量编译。
- 版本资源：`2.0.0.0`，Company `FirTeam`，Product `ZYW PE ToolBox`，OriginalFilename `ZYWToolBox.exe`，Copyright `(C) 2026 FirTeam`。
- 单元测试：`cargo test` 覆盖格子列数、标题生成、纯色色板、路径规范化、根目录解析、文件资源管理器候选路径、虚拟滚动几何、壁纸明暗检测、纯色主题卡片配色。

## 项目结构

```
.
├── src/main.rs              全部源码（单文件，约 4100 行）
├── res/
│   ├── app.ico              程序图标
│   ├── app.manifest         requireAdministrator、Win7–Win11 兼容声明
│   └── app.rc               图标 + 清单 + VERSIONINFO 资源脚本
├── docs/
│   ├── 竹影清风PE工具合集.md               界面、特性与挑选规则
│   ├── 竹影清风PE工具合集-命令行调用.md    run: 外置调用完整文档
│   └── 竹影清风PE工具合集-外置导出接口.md  export: JSON/PNG 接口文档
├── .cargo/config.toml       x64 / x86 MSVC 静态 CRT 配置
├── Cargo.toml / Cargo.lock  依赖与精确版本锁定
├── build.rs                 通过 rc.exe 嵌入图标 / 清单 / 版本信息
├── build_toolbox.bat        编译 + 部署 + 自检脚本（GBK 编码）
├── README.md                本文件（英文在前，中文在后）
├── 归档说明.md              源码归档说明
└── LICENSE                  Apache License 2.0
```

## 许可证

[Apache License 2.0](LICENSE) — Copyright (C) 2026 FirTeam.