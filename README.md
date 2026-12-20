# ZYWToolBox (竹影清风PE工具合集)

**ZYW PE ToolBox v2.0.0** — a single-file Windows / WinPE tool launcher written in Rust + iced 0.13.
Drop the executable into any tool directory and double-click: it scans the folder, builds categories, picks each tool's main executable, extracts the original icons, and renders a borderless wallpaper-glass launcher UI.

竹影清风制作 · FirTeam出品 · Rust + iced 0.13 · Windows x64 / x86 · Apache-2.0

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%20%2F%20WinPE-2673E8)
![Rust](https://img.shields.io/badge/Rust-2021-orange)

> A standalone Chinese edition of this README is maintained in the [GitCode mirror](https://gitcode.com/zywpe/ZYWindWinPEToolManagement/blob/main/README.md).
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
├── README.md                This file (English)
├── 归档说明.md               Source archive notes (Chinese)
└── LICENSE                  Apache License 2.0
```

---

## License

[Apache License 2.0](LICENSE) — Copyright (C) 2026 FirTeam.
