/******************************************************************************
 *  竹影清风PE工具合集  (ZYWToolBox)  v2.0.0
 *  竹影清风制作   FirTeam出品
 *
 *  框架：iced 0.13（tiny-skia 软件渲染，WinPE 无 GPU 驱动亦可运行）
 *  风格：纯白简约
 *
 *  · 动态更新：启动即扫描，窗口重获焦点或点「刷新」时重扫
 *  · 自动分类：一级子目录即分类（含子目录，或含 >=2 个不同软件）
 *  · 自动识别：分类内每个子目录 / 每个可执行文件 = 一个工具，自动挑主程序
 *  · 原始图标：从各程序 exe 直接提取，不画替代图标
 *  · 排除：同目录下名为「不参与竹影清风工具箱的软件」的文件夹不参与
 ******************************************************************************/
#![windows_subsystem = "windows"]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use iced::widget::{
    button, column, container, image, lazy, mouse_area, row, scrollable, stack, text, Space,
};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Font, Length, Padding, Task, Theme,
};

use windows_sys::Win32::Foundation as F;
use windows_sys::Win32::Graphics::Gdi as G;
use windows_sys::Win32::System::Environment as ENV;
use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading as T;
use windows_sys::Win32::UI::Input::KeyboardAndMouse as K;
use windows_sys::Win32::UI::Shell as S;
use windows_sys::Win32::UI::WindowsAndMessaging as W;

/* ============================ 产品信息 ============================ */
const APP_TITLE: &str = "竹影清风PE工具合集";
const APP_VER: &str = "v2.0.0";
const APP_COPY: &str = "竹影清风制作  FirTeam出品";
const EXCLUDE_DIR: &str = "不参与竹影清风工具箱的软件";

/* ==================== 配色（毛玻璃壁纸 · 浅绿卡片） ==================== */
const C_TEXT: Color = Color::from_rgb(0.114, 0.118, 0.133); // 主文字 #1D1E22
const C_SUB: Color = Color::from_rgb(0.396, 0.404, 0.427); // 次要文字
const C_FAINT: Color = Color::from_rgb(0.635, 0.647, 0.667); // 弱化文字
const C_LINE: Color = Color::from_rgb(0.906, 0.910, 0.918); // 分隔线
const C_HOVER_BG: Color = Color::from_rgb(0.945, 0.949, 0.957); // 悬停
const C_SEL_BG: Color = Color::from_rgb(0.906, 0.937, 0.988); // 选中浅蓝 #E7EFFC
const C_ACCENT: Color = Color::from_rgb(0.149, 0.451, 0.910); // 主题蓝 #2673E8
const C_WIN_HOVER: Color = Color::from_rgb(0.898, 0.906, 0.918); // 窗口按钮悬停
const C_CLOSE_HOVER: Color = Color::from_rgb(0.769, 0.169, 0.110); // 关闭键悬停
const C_WHITE: Color = Color::WHITE;
/// 下拉菜单专用不透明底色；菜单按钮的普通态也用它覆盖旧悬停像素，避免拖尾。
const C_MENU_BG: Color = Color::from_rgb(0.985, 0.985, 0.990);

/* ---- 毛玻璃壁纸风格配色 ---- */
/// 分类卡片（纯色模式 / 无壁纸主题色时）：半透明浅灰，与乳白底有轻微区分
const C_GLASS: Color = Color::from_rgba(0.890, 0.890, 0.900, 0.62);
/// 纯色主题色板，与“竹影清风PE启动核心”的 ACCENTS 保持一致。
/// bg 使用同套设计稿中的浅色背景，accent 保留原始强调色。
struct SolidColor {
    name: &'static str,
    bg: Color,
    accent: Color,
}

const SOLID_COLORS: &[SolidColor] = &[
    SolidColor { name: "竹青", bg: Color::from_rgb(0.878, 0.949, 0.910), accent: Color::from_rgb(0.180, 0.620, 0.420) },
    SolidColor { name: "蓝",   bg: Color::from_rgb(0.878, 0.933, 0.984), accent: Color::from_rgb(0.000, 0.471, 0.831) },
    SolidColor { name: "绿",   bg: Color::from_rgb(0.878, 0.976, 0.945), accent: Color::from_rgb(0.063, 0.725, 0.506) },
    SolidColor { name: "黄",   bg: Color::from_rgb(0.996, 0.965, 0.855), accent: Color::from_rgb(0.918, 0.702, 0.031) },
    SolidColor { name: "红",   bg: Color::from_rgb(0.992, 0.902, 0.902), accent: Color::from_rgb(0.937, 0.267, 0.267) },
    SolidColor { name: "紫",   bg: Color::from_rgb(0.937, 0.918, 0.996), accent: Color::from_rgb(0.545, 0.361, 0.965) },
    SolidColor { name: "橙",   bg: Color::from_rgb(0.996, 0.925, 0.867), accent: Color::from_rgb(0.976, 0.451, 0.086) },
    SolidColor { name: "青",   bg: Color::from_rgb(0.867, 0.973, 0.984), accent: Color::from_rgb(0.024, 0.714, 0.831) },
    SolidColor { name: "粉",   bg: Color::from_rgb(0.992, 0.898, 0.945), accent: Color::from_rgb(0.925, 0.282, 0.600) },
    SolidColor { name: "灰",   bg: Color::from_rgb(0.925, 0.929, 0.937), accent: Color::from_rgb(0.420, 0.447, 0.502) },
];

fn solid_color(index: usize) -> &'static SolidColor {
    &SOLID_COLORS[index % SOLID_COLORS.len()]
}

/// “切换颜色”菜单项：标题固定为“切换颜色”，括号内显示当前颜色名，
/// 颜色名用该主题的原始强调色绘制（不使用方块字形，避免再次出现蓝色小方块）。
fn solid_color_item(index: usize) -> Element<'static, Msg> {
    let current = solid_color(index);
    let name = format!("（{}）", current.name);
    button(
        row![
            text("切换颜色").size(12).color(C_TEXT),
            text(name).size(11).color(current.accent),
        ]
        .align_y(Alignment::Center),
    )
    .on_press(Msg::CycleSolidColor)
    .style(menu_item_style)
    .padding([0, 10])
    .width(Length::Fill)
    .height(Length::Fixed(34.0))
    .into()
}

const FONT_NAME: &str = "Microsoft YaHei UI";

/// 全局统一圆角半径：窗口（SetWindowRgn）/ 卡片 / 格子 / 按钮 全部用它，
/// 保证视觉圆度一致（窗口实际半径 = RADIUS × DPI 系数，物理像素）。
/// 用户指定 14px。
const RADIUS: f32 = 14.0;

/* ==================== 尺寸 ==================== */
const TB_H: f32 = 38.0; // 沉浸式标题栏高度
const WIN_BTN_W: f32 = 46.0; // 标题栏窗口按钮宽度
/// 内容区总横向占用：滚动区左右各 12、卡片左右各 10，再预留 12 给滚动条。
/// 调紧这一圈留白后，1024px 宽的窗口也能稳定排下 10 个应用。
const CONTENT_PAD: f32 = 56.0;

/* ---- 桌面快捷方式风格工具格子：首页统一，一屏平铺不出滚动条 ---- */
const TILE_ICON: f32 = 40.0; // 图标尺寸（在上）
const TILE_H: f32 = 84.0; // 格子高度
const TILE_GAP: f32 = 8.0; // 格子间距
const TILE_MAX_COLS: usize = 10; // 一行最多 10 个格子
const TILE_MIN_W: f32 = 84.0; // 格子最小宽度

/// 按当前窗口宽度算每行能放几个桌面格子（1..=TILE_MAX_COLS）
fn tile_cols(win_w: f32) -> usize {
    let avail = win_w - CONTENT_PAD;
    let c = ((avail + TILE_GAP) / (TILE_MIN_W + TILE_GAP)).floor();
    if c.is_finite() && c >= 1.0 {
        (c as usize).min(TILE_MAX_COLS)
    } else {
        1
    }
}

#[cfg(test)]
mod tile_layout_tests {
    use super::*;

    #[test]
    fn common_pe_widths_fit_ten_apps_in_one_row() {
        // 1024 屏幕实际窗口宽约 1008（扣除边框），两种宽度都应排成 10 列。
        assert_eq!(tile_cols(1024.0), 10);
        assert_eq!(tile_cols(1008.0), 10);
        assert!(tile_cols(800.0) < 10);
    }

    #[test]
    fn product_title_never_contains_release() {
        assert_eq!(product_title("release"), APP_TITLE);
        assert_eq!(product_title("ReLeAsE"), APP_TITLE);
        assert_eq!(product_title("my-release-tools"), APP_TITLE);
        assert_eq!(product_title("debug"), APP_TITLE);
    }

    #[test]
    fn solid_color_palette_has_ten_colors_and_wraps_around() {
        assert_eq!(SOLID_COLORS.len(), 10);
        // 与启动核心一致：竹青、蓝、绿、黄、红、紫、橙、青、粉、灰
        let names: Vec<&str> = SOLID_COLORS.iter().map(|c| c.name).collect();
        assert_eq!(
            names,
            vec!["竹青", "蓝", "绿", "黄", "红", "紫", "橙", "青", "粉", "灰"]
        );
        // 最后一个之后回到第一个
        assert_eq!(solid_color(SOLID_COLORS.len() - 1).name, "灰");
        assert_eq!(solid_color(SOLID_COLORS.len()).name, "竹青");
    }

    #[test]
    fn normalize_path_collapses_parent_dirs() {
        assert_eq!(
            normalize_path(Path::new(r"D:\a\b\..\..\Tools")),
            PathBuf::from(r"D:\Tools")
        );
        assert_eq!(
            normalize_path(Path::new(r"D:\a\.\Tools")),
            PathBuf::from(r"D:\a\Tools")
        );
    }

    #[test]
    fn resolve_root_finds_tools_folder_above_build_output() {
        // 模拟开发布局：<根>\Tools + <根>\target\release\
        let base = std::env::temp_dir().join(format!("zyw_root_test_{}", std::process::id()));
        let tools = base.join("Tools");
        let release = base.join("target").join("release");
        std::fs::create_dir_all(&tools).unwrap();
        std::fs::create_dir_all(&release).unwrap();

        let got = resolve_root(&release);
        let expected = normalize_path(&tools);
        assert_eq!(got, expected, "应向上找到 Tools 目录，而不是把 release 当根目录");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn open_directory_reports_missing_path_instead_of_silently_doing_nothing() {
        let missing = std::env::temp_dir().join("zyw_no_such_dir_zzz");
        let err = open_directory(&missing).unwrap_err();
        assert!(err.contains("目录不存在"), "实际错误：{}", err);
    }

    #[test]
    fn file_manager_candidates_cover_all_drive_letters() {
        let c = file_manager_candidates();
        assert_eq!(c.len(), 26);
        assert_eq!(c[0], PathBuf::from(r"A:\windows\竹影清风文件资源管理器.exe"));
        assert_eq!(c[25], PathBuf::from(r"Z:\windows\竹影清风文件资源管理器.exe"));
        assert!(c.iter().all(|p| p.to_string_lossy().contains("windows\\")));
    }

    #[test]
    fn virtual_scroll_layout_keeps_original_heights() {
        // 行数换算
        assert_eq!(card_rows(0, 10), 0);
        assert_eq!(card_rows(1, 10), 1);
        assert_eq!(card_rows(10, 10), 1);
        assert_eq!(card_rows(11, 10), 2);

        // 卡片高度：6+26+(8+行区+8)+6
        assert_eq!(card_height(true, 3), 38.0);
        let rows_h = 3.0 * TILE_H + 2.0 * TILE_GAP;
        assert_eq!(card_height(false, 3), 12.0 + 26.0 + 16.0 + rows_h);

        // 可见行范围：行首 y = 0 / 92 / 184 / 276 ...
        assert_eq!(visible_row_range(0.0, 0.0, 200.0, 5), Some((0, 2)));
        assert_eq!(visible_row_range(0.0, 100.0, 300.0, 5), Some((1, 3)));
        assert_eq!(visible_row_range(0.0, 0.0, 10.0, 5), Some((0, 0)));
        // 视口在网格上方 / 下方时没有可见行
        assert_eq!(visible_row_range(0.0, -100.0, -10.0, 5), None);
        assert_eq!(visible_row_range(0.0, 500.0, 600.0, 5), None);
        // 超出末行时钳制到最后一行
        assert_eq!(visible_row_range(0.0, 0.0, 9999.0, 5), Some((0, 4)));
    }

    #[test]
    fn dark_wallpaper_is_detected_and_bright_one_is_not() {
        let mut black = ::image::RgbaImage::new(32, 32);
        for p in black.pixels_mut() {
            *p = ::image::Rgba([0, 0, 0, 255]);
        }
        assert_eq!(detect_wallpaper_darkness(&black), (true, true));

        let mut white = ::image::RgbaImage::new(32, 32);
        for p in white.pixels_mut() {
            *p = ::image::Rgba([255, 255, 255, 255]);
        }
        assert_eq!(detect_wallpaper_darkness(&white), (false, false));

        // 上暗下亮：只有顶部判定为深色
        let mut mixed = ::image::RgbaImage::new(32, 32);
        for (_x, y, p) in mixed.enumerate_pixels_mut() {
            *p = if y < 6 {
                ::image::Rgba([0, 0, 0, 255])
            } else {
                ::image::Rgba([255, 255, 255, 255])
            };
        }
        let (top_dark, all_dark) = detect_wallpaper_darkness(&mixed);
        assert!(top_dark, "顶部应为深色");
        assert!(!all_dark, "整体仍偏亮，不应判定为深色");
    }

    #[test]
    fn pure_theme_and_startup_fallback_use_theme_color_not_gray() {
        let prev_bing = bg_is_bing();
        BG_BING.store(false, std::sync::atomic::Ordering::Relaxed);
        set_solid_color_index(0); // 竹青
        let card = glass_color();
        let c = solid_color(0);
        // 卡片应是主题浅色与强调色的混合，而不是中性灰
        let spread = card.r.max(card.g).max(card.b) - card.r.min(card.g).min(card.b);
        assert!(spread > 0.05, "纯色板块应带主题色，实际 rgb=({},{},{})", card.r, card.g, card.b);
        // 卡片应比窗口底色略深，突出板块层次
        assert!(card.g < c.bg.g);

        // ★ 启动等待壁纸：Bing 模式但壁纸尚未就绪，板块必须和纯色主题一致（不能是灰色）
        BG_BING.store(true, std::sync::atomic::Ordering::Relaxed);
        WALLPAPER_READY.store(false, std::sync::atomic::Ordering::Relaxed);
        let startup_card = glass_color();
        assert!(
            (startup_card.r - card.r).abs() < 0.001
                && (startup_card.g - card.g).abs() < 0.001
                && (startup_card.b - card.b).abs() < 0.001,
            "启动等待壁纸时的板块应与纯色主题一致，实际 rgb=({},{},{})",
            startup_card.r,
            startup_card.g,
            startup_card.b
        );

        WALLPAPER_READY.store(true, std::sync::atomic::Ordering::Relaxed);
        BG_BING.store(prev_bing, std::sync::atomic::Ordering::Relaxed);
    }
}

/* ============================ 数据 ============================ */
#[derive(Clone)]
struct ToolItem {
    name: String,
    desc: String,
    path: String,
    cat: usize,
    icon: Option<image::Handle>,
    /// 目标文件是否存在（**扫描时算一次并缓存**）。
    /// 绝不能在 view 里 is_file()：滚动时每帧重建 view，几十个工具就是
    /// 每帧几十次文件系统 stat，USB/慢介质的 PE 上单帧几百 ms，
    /// 滚轮事件堆积后一帧内全部应用 → 滚动直接跳到底（严重掉帧根因）。
    exists: bool,
}

#[derive(Clone)]
struct Cat {
    name: String,
    count: usize,
}

/// 供惰性视图缓存使用的内容快照。Arc 让每帧 view() 只复制一个指针，
/// 避免滚动重绘时反复复制全部工具数据。
#[derive(Clone)]
struct ContentSnapshot {
    cats: Vec<Cat>,
    /// 按分类下标预先分组，惰性视图重建时无需反复遍历全部工具。
    by_cat: Vec<Vec<(usize, ToolItem)>>,
    /// 没有有效分类下标的工具（正常扫描时为空）。
    orphan: Vec<(usize, ToolItem)>,
}

/// 惰性视图的依赖键：只有内容、窗口宽度或折叠状态变化时才重建控件树。
#[derive(Hash)]
struct ContentKey {
    revision: u64,
    win_w_bits: u32,
    collapsed: Vec<usize>,
    /// 主题状态位：壁纸明暗标志 + 纯色主题下标 + 是否 Bing。
    /// 壁纸加载完成或切换主题后，惰性缓存必须重建，否则文字颜色仍是旧的。
    theme_bits: u64,
    /// 虚拟滚动的视口偏移（量化到 0.5px）：偏移变化时要重算「哪些行可见」
    scroll_q: i64,
    /// 视口高度（逻辑像素），窗口高度变化时需要重算可见行
    view_h_bits: u32,
}

#[derive(Clone)]
struct Toolbox {
    title: String,
    root: String,
    cats: Vec<Cat>,
    tools: Vec<ToolItem>,
    /// 惰性视图使用的只读快照（扫描后更新）
    snapshot: Arc<ContentSnapshot>,
    /// 内容修订号；每次重扫描递增，用于让惰性视图失效并重建
    content_revision: u64,
    /// 被折叠起来的分类下标（cats[0] 是虚拟「全部」，真实分类从 1 开始）
    collapsed: Vec<usize>,
    /// Bing 每日壁纸（已做轻度模糊），None = 用缓存 / 乳白色兜底
    wallpaper: Option<image::Handle>,
    scan_ms: u128,
    note: String,
    last_scan: Instant,
    /// 当前窗口逻辑宽度（随窗口缩放更新）——用于算每行能放几张卡片
    win_w: f32,
    /// 当前窗口逻辑高度（随窗口缩放更新）——用于「换一张」时按窗口尺寸预缩放壁纸
    win_h: f32,
    /// 内容区当前滚动偏移（逻辑像素）——虚拟滚动据此决定构建哪些行
    scroll_y: f32,
    /// 是否已经做过「窗口超出屏幕就缩回来」的一次性纠正
    fitted: bool,
    /// 背景主题：false = 纯色浅绿（默认），true = Bing 壁纸（右上角菜单可切换）
    bg_bing: bool,
    /// 右上角“三”字菜单是否展开
    menu_open: bool,
    /// 导出任务是否正在后台运行（防止重复导出、并发写同一文件）
    exporting: bool,
    /// 当前纯色主题在 SOLID_COLORS 中的下标
    solid_color_index: usize,
    /// 非模态提示（导出完成/失败等），显示在窗口右下角，可手动关闭
    notice: Option<String>,
}

#[derive(Debug, Clone)]
enum Msg {
    /// 点击分类分割线：折叠 / 展开该分类下的工具
    ToggleCat(usize),
    /// Bing 壁纸加载完成（None = 网络与缓存都失败，走乳白色兜底）
    WallpaperReady(Option<image::Handle>),
    Launch(usize),
    Rescan,
    /// 右上角“三”字菜单：展开 / 收起
    ToggleMenu,
    /// 点击菜单外部或执行菜单项后关闭菜单
    CloseMenu,
    /// 切换到纯色主题
    SetSolidTheme,
    /// 纯色主题下切换到下一个颜色
    CycleSolidColor,
    /// 切换到 Bing 壁纸主题
    SetBingTheme,
    /// 「下一张」：拉 Bing 清单里的下一张壁纸
    NextWallpaper,
    OpenRoot,
    Activated,
    /// 窗口尺寸变化（含首帧）：逻辑宽、逻辑高
    Resized(f32, f32),
    /// 内容区滚动偏移变化（虚拟滚动用）
    Scrolled(f32),
    /* 沉浸式标题栏：拖动与窗口按钮 */
    DragWindow,
    MinimizeWindow,
    CloseWindow,
    /// 「导出列表」：一键导出应用清单 + 图标到工具目录
    ExportList,
    /// 后台导出完成：(应用数量, JSON 路径) 或错误信息
    ExportReady(Result<(usize, PathBuf), String>),
    /// 「关于」：显示版本与版权信息
    About,
    /// 关闭非模态提示
    DismissNotice,
}

/* ============================ 小工具 ============================ */
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
#[allow(dead_code)]
fn wide_os(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}
fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}
fn is_exec(p: &Path) -> bool {
    match p.extension().and_then(|e| e.to_str()) {
        Some(e) => matches!(
            e.to_ascii_lowercase().as_str(),
            "exe" | "bat" | "cmd" | "wcs" | "msc" | "cpl"
        ),
        None => false,
    }
}
fn is_hidden(name: &str) -> bool {
    name.starts_with('.') || name.starts_with('$')
}
fn strip_arch(s: &str) -> String {
    let mut t = s.to_string();
    for suf in [
        "_amd64", "_x64", "_x86", "_x32", "x64", "x86", "x32", "_64", "_32", "64", "32",
    ] {
        if t.len() > suf.len() && t.ends_with(suf) {
            t.truncate(t.len() - suf.len());
            return t;
        }
    }
    t
}
fn exe_path() -> PathBuf {
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(std::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32) };
    PathBuf::from(String::from_utf16_lossy(&buf[..n as usize]))
}

/* ============================ 主程序挑选 ============================ */
fn score_candidate(file: &Path, dir_name: &str, size: u64) -> i32 {
    let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let n = norm(stem);
    let d = norm(dir_name);
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut sc: i32 = 0;

    let exact = !d.is_empty() && n == d;
    const BAD: &[&str] = &[
        "unins", "uninst", "uninstall", "setup", "install", "update", "upd", "crash",
        "report", "feedback", "helper", "readme", "help", "remove", "register", "regsvr",
        "卸载", "更新", "修复工具", "说明",
    ];
    if !exact {
        for b in BAD {
            if n.contains(b) {
                return -1000;
            }
        }
    }

    if exact {
        sc += 100;
    } else if !d.is_empty() && !n.is_empty() && (n.starts_with(&d) || d.starts_with(&n)) {
        sc += 60;
    }

    const GOOD: &[&str] = &[
        "fm", "gui", "main", "start", "launch", "manager", "mgr", "tool", "box", "管理器",
        "主程序", "工具", "助手", "一键",
    ];
    for g in GOOD {
        if n.contains(g) {
            sc += 40;
            break;
        }
    }

    if ext == "exe" {
        sc += 20;
    } else {
        sc += 10;
    }
    if n.contains("x64") || n.contains("64") {
        sc += 8;
    }
    sc += (size / (1024 * 1024)).min(20) as i32;
    sc
}

fn collect_cands(base: &Path, depth: usize, dir_name: &str, cands: &mut Vec<(i32, u64, PathBuf)>) {
    let rd = match std::fs::read_dir(base) {
        Ok(v) => v,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        let ft = match e.file_type() {
            Ok(v) => v,
            Err(_) => continue,
        };
        if ft.is_dir() {
            if depth > 0 {
                collect_cands(&p, depth - 1, dir_name, cands);
            }
            continue;
        }
        if !is_exec(&p) {
            continue;
        }
        let nm = e.file_name().to_string_lossy().to_string();
        if is_hidden(&nm) {
            continue;
        }
        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
        let sc = score_candidate(&p, dir_name, size);
        if sc > -500 {
            cands.push((sc, size, p));
        }
    }
}

fn pick_main(dir: &Path, dir_name: &str) -> Option<PathBuf> {
    let mut cands: Vec<(i32, u64, PathBuf)> = Vec::new();
    collect_cands(dir, 1, dir_name, &mut cands);
    cands.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    cands.into_iter().next().map(|(_, _, p)| p)
}

fn count_bases(dir: &Path) -> usize {
    let mut set = std::collections::HashSet::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let p = e.path();
            if !is_exec(&p) {
                continue;
            }
            let nm = e.file_name().to_string_lossy().to_string();
            if is_hidden(&nm) {
                continue;
            }
            let stem = p
                .file_stem()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default();
            set.insert(strip_arch(&norm(&stem)));
        }
    }
    set.len()
}

/* ==================== 快捷方式(.lnk)短路复用 ==================== */
// 需求：扫描时一旦发现现成 .lnk，直接解析插入，短路掉后面的加权评分分析
//（快捷方式就是用户/软件自己定的入口，比启发式评分可信得多）。
// ★ 手写解析 Shell Link 二进制格式，不走 COM/IShellLink —— 精简 PE 上
//   shell 组件不全也能用（纯文件读取 + 手工按格式取字段）。

fn is_lnk(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("lnk"))
        .unwrap_or(false)
}

fn rd_u16(b: &[u8], off: usize) -> Option<u16> {
    if b.len() >= off + 2 {
        Some(u16::from_le_bytes([b[off], b[off + 1]]))
    } else {
        None
    }
}
fn rd_u32(b: &[u8], off: usize) -> Option<u32> {
    if b.len() >= off + 4 {
        Some(u32::from_le_bytes([
            b[off],
            b[off + 1],
            b[off + 2],
            b[off + 3],
        ]))
    } else {
        None
    }
}
/// ANSI 以 0 结尾的字符串
fn rd_cstr(b: &[u8], off: usize) -> String {
    if off >= b.len() {
        return String::new();
    }
    let end = b[off..]
        .iter()
        .position(|&c| c == 0)
        .map(|i| off + i)
        .unwrap_or(b.len());
    String::from_utf8_lossy(&b[off..end]).into_owned()
}
/// UTF-16LE 以 0 结尾的字符串
fn rd_cwstr(b: &[u8], off: usize) -> String {
    let mut s = String::new();
    let mut i = off;
    while i + 2 <= b.len() {
        let c = u16::from_le_bytes([b[i], b[i + 1]]);
        if c == 0 {
            break;
        }
        s.push(char::from_u32(c as u32).unwrap_or('\u{FFFD}'));
        i += 2;
    }
    s
}
/// .lnk 的字符串字段：前置 u16 数量（Unicode 模式是字符数、ANSI 模式是字节数，都含结尾 0）。
/// 返回 (字符串, 字段结束偏移)。失败返回 None —— 布局被破坏就整个放弃解析。
fn rd_lnk_str(b: &[u8], off: usize, unicode: bool) -> Option<(String, usize)> {
    let cnt = rd_u16(b, off)? as usize;
    let mut cur = off + 2;
    if unicode {
        let blen = cnt * 2;
        if cnt == 0 || b.len() < cur + blen {
            return None;
        }
        let mut units = Vec::with_capacity(cnt);
        for k in 0..cnt {
            units.push(u16::from_le_bytes([b[cur + k * 2], b[cur + k * 2 + 1]]));
        }
        cur += blen;
        Some((String::from_utf16_lossy(&units), cur))
    } else {
        if cnt == 0 || b.len() < cur + cnt {
            return None;
        }
        let s = String::from_utf8_lossy(&b[cur..cur + cnt - 1]).into_owned();
        cur += cnt;
        Some((s, cur))
    }
}

/// 解析 .lnk。返回 (Unicode 扩展本地路径, ANSI 本地路径, RelativePath, WorkingDir, IconLocation)
fn parse_lnk(b: &[u8]) -> Option<(String, String, String, String, String)> {
    // HeaderSize 必须是 0x4C（Shell Link Header 固定值）
    if b.len() < 0x4C || rd_u32(b, 0)? != 0x0000_004C {
        return None;
    }
    let flags = rd_u32(b, 20)?;
    let unicode = flags & 0x80 != 0; // ★ IsUnicode 是 bit7 (0x80)，不是 bit31
    let mut off = 76usize; // Header 固定 76 字节

    // HasLinkTargetIDList：整块跳过（u16 大小 + 数据）
    if flags & 0x1 != 0 {
        let sz = rd_u16(b, off)? as usize;
        off += 2 + sz;
    }

    let mut local_u = String::new();
    let mut local_a = String::new();
    let mut icon_loc = String::new();
    // HasLinkInfo：本地目标路径。优先 HeaderSize>=0x24 时的 Unicode 扩展字段
    if flags & 0x2 != 0 {
        let li = off;
        let li_size = rd_u32(b, li)? as usize;
        let hdr = rd_u32(b, li + 4)? as usize;
        if li_size >= 0x1C && li + li_size <= b.len() {
            if hdr >= 0x24 {
                if let Some(uoff) = rd_u32(b, li + 28) {
                    if uoff != 0 && (li + uoff as usize) < b.len() {
                        local_u = rd_cwstr(b, li + uoff as usize);
                    }
                }
            }
            if let Some(boff) = rd_u32(b, li + 16) {
                if boff != 0 && (li + boff as usize) < b.len() {
                    local_a = rd_cstr(b, li + boff as usize);
                }
            }
        }
        if li_size == 0 {
            return Some((local_u, local_a, String::new(), String::new(), icon_loc));
        }
        off += li_size;
    }

    // 字符串字段固定顺序：Name / RelativePath / WorkingDir / Arguments / IconLocation
    let mut rel = String::new();
    let mut workdir = String::new();
    if flags & 0x4 != 0 {
        let (_, o) = rd_lnk_str(b, off, unicode)?; // NameString，不用
        off = o;
    }
    if flags & 0x8 != 0 {
        let (s, o) = rd_lnk_str(b, off, unicode)?;
        rel = s;
        off = o;
    }
    if flags & 0x10 != 0 {
        let (s, o) = rd_lnk_str(b, off, unicode)?;
        workdir = s;
        off = o;
    }
    if flags & 0x20 != 0 {
        let (_, o) = rd_lnk_str(b, off, unicode)?; // Arguments，不用
        off = o;
    }
    if flags & 0x40 != 0 {
        // IconLocation：最后一个字段，不再推进 off
        let (s, _) = rd_lnk_str(b, off, unicode)?;
        icon_loc = s;
    }
    Some((local_u, local_a, rel, workdir, icon_loc))
}

/// 展开 %环境变量%（kernel32 老 API，PE 精简环境可用）
unsafe fn expand_env(s: &str) -> String {
    let src = wide(s);
    let mut buf = [0u16; 1024];
    let n = ENV::ExpandEnvironmentStringsW(src.as_ptr(), buf.as_mut_ptr(), buf.len() as u32);
    if n == 0 || n as usize > buf.len() {
        return s.to_string();
    }
    String::from_utf16_lossy(&buf[..n as usize - 1])
}

/// 解析 .lnk 的启动目标。回退链：Unicode 本地路径 > ANSI 本地路径 > WorkingDir+RelativePath
/// > IconLocation（MSI 宣传式快捷方式只有这个字段，展开 %env% 并校验文件存在）> RelativePath。
fn lnk_target(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    let (local_u, local_a, rel, workdir, icon_loc) = parse_lnk(&b)?;

    if !local_u.trim().is_empty() {
        return Some(local_u);
    }
    if unicode_ok(&local_a) {
        return Some(local_a);
    }
    if !rel.is_empty() && !workdir.is_empty() {
        return Some(
            std::path::Path::new(&workdir)
                .join(&rel)
                .to_string_lossy()
                .into_owned(),
        );
    }
    // MSI 宣传式快捷方式（无 LinkInfo/IDList）：目标藏在 IconLocation 里，
    // 形如 "%windir%\system32\charmap.exe,-15" —— 去掉 ",序号" 再展开环境变量。
    if !icon_loc.trim().is_empty() {
        let mut cand = icon_loc.clone();
        if let Some(i) = cand.rfind(',') {
            cand.truncate(i);
        }
        let expanded = unsafe { expand_env(cand.trim()) };
        if Path::new(&expanded).is_file() {
            return Some(expanded);
        }
    }
    // 只剩 RelativePath 也不至于空手：至少给个可显示的目标
    if !rel.trim().is_empty() {
        return Some(rel);
    }
    None
}
fn unicode_ok(s: &str) -> bool {
    !s.trim().is_empty() && !s.contains('\u{FFFD}')
}

/// 收集目录（含一层子目录）里的全部 .lnk。调用方只要非空就整组插入、跳过评分（短路）。
fn collect_lnks(dir: &Path, depth: usize, out: &mut Vec<(String, PathBuf)>) {
    let rd = match std::fs::read_dir(dir) {
        Ok(v) => v,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        let nm = file_name_of(&p);
        if is_hidden(&nm) {
            continue;
        }
        if p.is_dir() {
            if depth > 0 {
                collect_lnks(&p, depth - 1, out);
            }
        } else if is_lnk(&p) {
            out.push((display_name(&p), p));
        }
    }
}

/// 把一个文件路径变成工具条目（.lnk 解析目标，其余直接用路径本身）
fn tool_entry(p: &Path, name: String, cat: usize) -> ToolItem {
    if is_lnk(p) {
        let target = lnk_target(p).unwrap_or_else(|| p.to_string_lossy().to_string());
        let desc = Path::new(&target)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        ToolItem {
            name,
            desc,
            exists: Path::new(&target).is_file(), // 存在性只在扫描期判定
            path: target,
            cat,
            icon: None,
        }
    } else {
        ToolItem {
            name,
            desc: file_name_of(p),
            exists: p.is_file(),
            path: p.to_string_lossy().to_string(),
            cat,
            icon: None,
        }
    }
}

/* ==================== 外置 ini：主程序 / 强制归类 ==================== */
// 工具目录里放 zywtoolsbox.ini（或 zywtoolbox.ini）：
//   main=主程序路径     指定主程序，短路加权评分；兼容误拼键名 mian
//   cat=分类名          强制归类：本文件夹不再自动分类，只在指定分类里出现一次
// 格式（等号两边可有空格、值可带引号；建议 UTF-8，无 BOM 或带 BOM 均可；
// ANSI 中文路径解不出来则整个 ini 无效，回退自动流程）：
//   - main：绝对 / 相对路径（相对 ini 所在目录，可含子目录），目标文件必须真实存在；
//   - cat ：分类显示名，忽略 A- / 01- 这类排序前缀后匹配任意现有分类；匹配不到就新建
//           虚拟分类（无物理文件夹），新分类直接复用排序前缀约定（如 cat=Z-我的分类），
//           与物理分类文件夹名一起按 A→Z 排；保留的聚合分类「全部」不可作为 cat 目标；
//   - cat 必须与有效 main 同时存在（main 是 cat 的前提），否则整条 cat 作废、退回自动流程；
//   - cat 生效后 .lnk / 评分 / 物理位置归类全部跳过，文件夹只在 cat 指定分类里出现一次。

struct IniCfg {
    main: PathBuf,
    /// cat= 原始值（已去引号去首尾空白，保留排序前缀）；None = 未写 cat
    cat: Option<String>,
}

fn ini_cfg(dir: &Path) -> Option<IniCfg> {
    // 两种拼写都认：zywtoolsbox.ini（原始约定）/ zywtoolbox.ini（用户实际用法）
    let mut bytes = None;
    for name in ["zywtoolsbox.ini", "zywtoolbox.ini"] {
        if let Ok(b) = std::fs::read(dir.join(name)) {
            bytes = Some(b);
            break;
        }
    }
    let bytes = bytes?;
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(&bytes);
    let text = std::str::from_utf8(bytes).ok()?;
    let mut main: Option<PathBuf> = None;
    let mut cat: Option<String> = None;
    for line in text.lines() {
        let t = line.trim();
        // 跳过注释 / 节名
        if t.is_empty() || t.starts_with(';') || t.starts_with('#') || t.starts_with('[') {
            continue;
        }
        let Some(eq) = t.find('=') else { continue };
        let key = t[..eq].trim().to_ascii_lowercase();
        let raw = t[eq + 1..].trim().trim_matches('"').trim_matches('\'').trim();
        if key == "main" || key == "mian" {
            if main.is_none() {
                if raw.is_empty() {
                    return None;
                }
                let p = Path::new(raw);
                let full = if p.is_absolute() {
                    p.to_path_buf()
                } else {
                    dir.join(raw)
                };
                if !full.is_file() {
                    return None;
                }
                main = Some(full);
            }
        } else if key == "cat" && cat.is_none() && !raw.is_empty() {
            cat = Some(raw.to_string());
        }
    }
    main.map(|m| IniCfg { main: m, cat })
}

/// 只要主程序（cat 不影响主程序的获取）
fn ini_main(dir: &Path) -> Option<PathBuf> {
    ini_cfg(dir).map(|c| c.main)
}

/// cat 生效判定：同时具备有效 main 与非空 cat，且不是保留的聚合分类「全部」。
/// 返回 (主程序, cat 原始值)。
fn ini_force_cat(dir: &Path) -> Option<(PathBuf, String)> {
    let cfg = ini_cfg(dir)?;
    let raw = cfg.cat?;
    let raw = raw.trim();
    if raw.is_empty() || cat_display_name(raw) == "全部" {
        return None;
    }
    Some((cfg.main, raw.to_string()))
}

/* ============================ 目录扫描 ============================ */
fn display_name(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| p.to_string_lossy().to_string())
}
fn file_name_of(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// 分类显示名：文件夹名里用于排序的前缀（1~3 位 ASCII 字母/数字 + '-'，
/// 如 "A-系统工具"、"01-网络"）只参与排序，显示时剥掉。
fn cat_display_name(raw: &str) -> String {
    if let Some(pos) = raw.find('-') {
        let head = &raw[..pos];
        if !head.is_empty()
            && head.len() <= 3
            && head.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            let rest = &raw[pos + 1..];
            if !rest.is_empty() {
                return rest.to_string();
            }
        }
    }
    raw.to_string()
}

fn scan(root: &Path, self_path: &Path) -> (Vec<Cat>, Vec<ToolItem>) {
    let mut cats: Vec<Cat> = vec![Cat {
        name: "全部".into(),
        count: 0,
    }];
    let mut tools: Vec<ToolItem> = Vec::new();

    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.eq_ignore_ascii_case(EXCLUDE_DIR) || is_hidden(&name) {
                continue;
            }
            let p = e.path();
            let ft = match e.file_type() {
                Ok(v) => v,
                Err(_) => continue,
            };
            if ft.is_dir() {
                dirs.push(p);
            } else if is_exec(&p) || is_lnk(&p) {
                if p == self_path {
                    continue;
                }
                let n = norm(&display_name(&p));
                if n.starts_with("zytoolbox") || n.starts_with("竹影清风pe工具合集") {
                    continue;
                }
                files.push(p);
            }
        }
    }
    dirs.sort_by(|a, b| {
        let an = a.file_name().map(|s| s.to_string_lossy().to_lowercase());
        let bn = b.file_name().map(|s| s.to_string_lossy().to_lowercase());
        an.cmp(&bn)
    });
    files.sort();

    // ---------- 外置 ini cat= 强制归类：根下目录先过一遍 ----------
    // 命中 cat=+main= 的文件夹直接收走，既不参与「分类目录 / 工具目录」判定，也不走自动分类。
    struct Forced {
        dir_name: String,
        main: PathBuf,
        cat_raw: String,
    }
    let mut forced: Vec<Forced> = Vec::new();
    let mut plain_dirs: Vec<PathBuf> = Vec::new();
    for d in &dirs {
        if let Some((main, cat_raw)) = ini_force_cat(d) {
            forced.push(Forced {
                dir_name: file_name_of(d),
                main,
                cat_raw,
            });
        } else {
            plain_dirs.push(d.clone());
        }
    }

    let mut cat_dirs: Vec<PathBuf> = Vec::new();
    let mut tool_dirs: Vec<PathBuf> = Vec::new();
    for d in &plain_dirs {
        let mut subs = 0usize;
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let nm = e.file_name().to_string_lossy().to_string();
                if is_hidden(&nm) {
                    continue;
                }
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    subs += 1;
                }
            }
        }
        if subs > 0 || count_bases(d) >= 2 {
            cat_dirs.push(d.clone());
        } else {
            tool_dirs.push(d.clone());
        }
    }

    let mk = |name: String, desc: String, path: String, cat: usize| ToolItem {
        exists: Path::new(&path).is_file(), // 存在性只在扫描期判定
        name,
        desc,
        path,
        cat,
        icon: None,
    };

    // 分类槽：sort_key 决定排序（物理分类 = 文件夹原名小写；虚拟分类 = cat 原始值小写），
    // name = 显示名（剥掉排序前缀），items = 已建好但 cat 下标待定的工具条目。
    type Slot = (String, String, Vec<ToolItem>);
    fn slot_of(slots: &mut Vec<Slot>, cat_raw: &str) -> usize {
        let disp = cat_display_name(cat_raw);
        if let Some(i) = slots
            .iter()
            .position(|(_, d, _)| *d == disp || d.eq_ignore_ascii_case(&disp))
        {
            return i;
        }
        slots.push((cat_raw.to_lowercase(), disp, Vec::new()));
        slots.len() - 1
    }
    let mut slots: Vec<Slot> = Vec::new();
    // 槽按最终分类顺序落成 cats / tools（工具条目的 cat 下标在此统一回填）
    let commit = |slots: Vec<Slot>, cats: &mut Vec<Cat>, tools: &mut Vec<ToolItem>| {
        for (_, disp, mut items) in slots {
            items.sort_by(|a, b| a.name.cmp(&b.name));
            let idx = cats.len();
            let n = items.len();
            for mut t in items {
                t.cat = idx;
                tools.push(t);
            }
            cats.push(Cat { name: disp, count: n });
        }
    };

    if !cat_dirs.is_empty() {
        for cd in &cat_dirs {
            // 文件夹原名（含排序前缀）已按 A→Z 排好；显示名剥掉前缀
            let raw = file_name_of(cd);
            slots.push((raw.to_lowercase(), cat_display_name(&raw), Vec::new()));
        }
        for (ci, cd) in cat_dirs.iter().enumerate() {
            let mut items: Vec<ToolItem> = Vec::new();
            if let Ok(rd) = std::fs::read_dir(cd) {
                let mut ents: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
                ents.sort();
                for p in ents {
                    let nm = file_name_of(&p);
                    if is_hidden(&nm) {
                        continue;
                    }
                    if p.is_dir() {
                        // ★ cat= 强制归类：被指定文件夹不自动读取，原分类里不再出现
                        if let Some((main, cat_raw)) = ini_force_cat(&p) {
                            forced.push(Forced {
                                dir_name: nm.clone(),
                                main,
                                cat_raw,
                            });
                            continue;
                        }
                        // ★ 短路 1：目录里有现成 .lnk 就整组直接插入（每个 lnk 一个条目），
                        //   完全跳过 pick_main 的加权评分分析 —— 快捷方式优先级最高。
                        let mut lnks: Vec<(String, PathBuf)> = Vec::new();
                        collect_lnks(&p, 1, &mut lnks);
                        lnks.sort_by(|a, b| a.0.cmp(&b.0));
                        if !lnks.is_empty() {
                            for (n2, lp) in lnks {
                                items.push(tool_entry(&lp, n2, 0));
                            }
                        }
                        // ★ 短路 2：目录里有 zywtoolsbox.ini 且写了 main=，按配置直接插入
                        else if let Some(main) = ini_main(&p) {
                            let d = file_name_of(&main);
                            let s = main.to_string_lossy().to_string();
                            items.push(mk(nm.clone(), d, s, 0));
                        }
                        // 没有任何短路条件才做加权评分
                        else if let Some(main) = pick_main(&p, &nm) {
                            let d = file_name_of(&main);
                            let s = main.to_string_lossy().to_string();
                            items.push(mk(nm.clone(), d, s, 0));
                        }
                    } else if is_lnk(&p) || is_exec(&p) {
                        // 分类目录里散着的文件：.lnk 解析目标后直接插入（同样短路评分）
                        items.push(tool_entry(&p, display_name(&p), 0));
                    }
                }
            }
            slots[ci].2 = items;
        }

        // 强制归类的条目落入各自指定分类（并入现有分类；不存在的分类新建虚拟分类）
        for f in &forced {
            let si = slot_of(&mut slots, &f.cat_raw);
            let d = file_name_of(&f.main);
            let s = f.main.to_string_lossy().to_string();
            slots[si].2.push(mk(f.dir_name.clone(), d, s, 0));
        }
        // 物理分类与虚拟分类统一按原始排序键 A→Z（前缀不剥，与既有行为一致）
        slots.sort_by(|a, b| a.0.cmp(&b.0));

        if !files.is_empty() {
            // 根下散落文件 → 未分类（固定排最后；cat= 已建同名分类则并入）
            let idx = match slots.iter().position(|(_, d, _)| d == "未分类") {
                Some(i) => i,
                None => {
                    slots.push(("未分类".into(), "未分类".into(), Vec::new()));
                    slots.len() - 1
                }
            };
            for p in files {
                let nm = display_name(&p);
                slots[idx].2.push(tool_entry(&p, nm, 0));
            }
        }
        commit(slots, &mut cats, &mut tools);
    } else {
        // 无物理分类目录：根下每个目录 = 一个工具（归到「全部」= cat 0），
        // 仅 cat= 强制归类的文件夹例外 —— 只在指定（虚拟）分类里出现一次。
        for d in tool_dirs.iter() {
            let nm = file_name_of(d);
            // ★ 短路：有现成 .lnk 直接插入，跳过加权评分
            let mut lnks: Vec<(String, PathBuf)> = Vec::new();
            collect_lnks(d, 1, &mut lnks);
            lnks.sort_by(|a, b| a.0.cmp(&b.0));
            if !lnks.is_empty() {
                for (n2, lp) in lnks {
                    tools.push(tool_entry(&lp, n2, 0));
                }
            } else if let Some(main) = ini_main(d) {
                let dn = file_name_of(&main);
                let s = main.to_string_lossy().to_string();
                tools.push(mk(nm.clone(), dn, s, 0));
            } else if let Some(main) = pick_main(d, &nm) {
                let dn = file_name_of(&main);
                let s = main.to_string_lossy().to_string();
                tools.push(mk(nm.clone(), dn, s, 0));
            }
        }
        for p in &files {
            tools.push(tool_entry(p, display_name(p), 0));
        }
        for f in &forced {
            let si = slot_of(&mut slots, &f.cat_raw);
            let d = file_name_of(&f.main);
            let s = f.main.to_string_lossy().to_string();
            slots[si].2.push(mk(f.dir_name.clone(), d, s, 0));
        }
        slots.sort_by(|a, b| a.0.cmp(&b.0));
        commit(slots, &mut cats, &mut tools);
        tools.sort_by(|a, b| a.name.cmp(&b.name));
    }

    if !cats.is_empty() {
        cats[0].count = tools.len();
    }
    (cats, tools)
}

/* ============================ 原始图标 -> RGBA ============================ */
#[link(name = "user32")]
extern "system" {
    fn PrivateExtractIconsW(
        szfilename: *const u16,
        niconindex: i32,
        cxicon: i32,
        cyicon: i32,
        phicon: *mut W::HICON,
        piconid: *mut u32,
        nicons: u32,
        flags: u32,
    ) -> u32;
}

unsafe fn extract_hicon(path: &str, size: i32) -> W::HICON {
    let wp = wide(path);
    let mut hi: W::HICON = std::ptr::null_mut();
    let n = PrivateExtractIconsW(wp.as_ptr(), 0, size, size, &mut hi, std::ptr::null_mut(), 1, 0);
    if n > 0 && !hi.is_null() {
        return hi;
    }
    let mut shfi: S::SHFILEINFOW = std::mem::zeroed();
    let ok = S::SHGetFileInfoW(
        wp.as_ptr(),
        0,
        &mut shfi,
        std::mem::size_of::<S::SHFILEINFOW>() as u32,
        S::SHGFI_ICON | S::SHGFI_LARGEICON,
    );
    if ok != 0 && !shfi.hIcon.is_null() {
        return shfi.hIcon;
    }
    std::ptr::null_mut()
}

/// 取程序原始图标并合成到白底，返回原始 RGBA 像素。
/// 界面渲染与「外置导出接口」共用这一份提取逻辑，保证导出的图标和界面里看到的一致。
/// GetDIBits 把位图读成顶向下 32bpp（BGRA 内存序）。1bpp 掩码位图也能转（黑/白两色）。
unsafe fn read_32bpp(hbmp: G::HBITMAP, w: usize, h: usize) -> Option<Vec<u8>> {
    if hbmp.is_null() || w == 0 || h == 0 {
        return None;
    }
    let dc = G::GetDC(std::ptr::null_mut());
    let mut bi: G::BITMAPINFO = std::mem::zeroed();
    bi.bmiHeader.biSize = std::mem::size_of::<G::BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = w as i32;
    bi.bmiHeader.biHeight = -(h as i32); // 顶向下
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = G::BI_RGB;
    let mut data = vec![0u8; w * h * 4];
    let ok = G::GetDIBits(
        dc,
        hbmp,
        0,
        h as u32,
        data.as_mut_ptr() as *mut core::ffi::c_void,
        &mut bi,
        G::DIB_RGB_COLORS,
    );
    G::ReleaseDC(std::ptr::null_mut(), dc);
    if ok != 0 {
        Some(data)
    } else {
        None
    }
}

/// 提取图标原始 RGBA（真 alpha 通道）。返回 (宽, 高, RGBA)。
/// 用 GetIconInfo 拿到图标自己的 hbmColor/hbmMask 位图再 GetDIBits 直读像素，
/// **不经任何 GDI 混合**：现代 32bpp 图标 alpha 原样保留（边缘半透明也精确），
/// 旧式无 alpha 图标用 1bpp AND 掩码重建（位=1 → 透明）。
/// 之前是「白底合成 + alpha 恒 255」（旧纯白界面时代的做法），图标的透明区域
/// 被渲染成白底，毛玻璃壁纸上就是一圈白边 —— 已废弃该方案。
unsafe fn extract_rgba(path: &str, size: i32) -> Option<(u32, u32, Vec<u8>)> {
    let hicon = extract_hicon(path, size);
    if hicon.is_null() {
        return None;
    }

    let mut ii: W::ICONINFO = std::mem::zeroed();
    let ok = W::GetIconInfo(hicon, &mut ii);
    W::DestroyIcon(hicon);
    if ok == 0 {
        return None;
    }

    // 颜色位图实际尺寸（PrivateExtractIconsW 按请求尺寸缩放，一般 == size，但不假设）
    let mut bmp: G::BITMAP = std::mem::zeroed();
    let have_color = !ii.hbmColor.is_null()
        && G::GetObjectW(
            ii.hbmColor as *mut core::ffi::c_void,
            std::mem::size_of::<G::BITMAP>() as i32,
            &mut bmp as *mut G::BITMAP as *mut core::ffi::c_void,
        ) != 0
        && bmp.bmWidth > 0
        && bmp.bmHeight > 0;
    let w = if have_color {
        bmp.bmWidth as usize
    } else {
        size as usize
    };
    let h = if have_color {
        bmp.bmHeight as usize
    } else {
        size as usize
    };
    let n = w * h;

    let color = if ii.hbmColor.is_null() {
        None
    } else {
        read_32bpp(ii.hbmColor, w, h)
    };

    let mut rgba = vec![0u8; n * 4];
    if let Some(c) = &color {
        for i in 0..n {
            rgba[i * 4] = c[i * 4 + 2]; // R
            rgba[i * 4 + 1] = c[i * 4 + 1]; // G
            rgba[i * 4 + 2] = c[i * 4]; // B
            // A 在下面统一处理
        }
    } else {
        // 纯单色图标（无颜色位图）：白底 + 掩码，保持可读
        for v in rgba.chunks_exact_mut(4) {
            v[0] = 255;
            v[1] = 255;
            v[2] = 255;
        }
    }

    let has_alpha = color
        .as_ref()
        .map(|c| c.chunks_exact(4).any(|p| p[3] != 0))
        .unwrap_or(false);
    if has_alpha {
        let c = color.unwrap();
        for i in 0..n {
            rgba[i * 4 + 3] = c[i * 4 + 3];
        }
    } else if !ii.hbmMask.is_null() {
        // 旧式图标：掩码位图高度 = 2×颜色高（前半 AND 后半 XOR）；AND 位=1 → 透明。
        // 读成 32bpp 后白色像素 == 透明。
        if let Some(m) = read_32bpp(ii.hbmMask, w, h * 2) {
            for y in 0..h {
                for x in 0..w {
                    let t = m[(y * w + x) * 4] != 0; // 白 → 透明
                    rgba[(y * w + x) * 4 + 3] = if t { 0 } else { 255 };
                }
            }
        }
    }

    G::DeleteObject(ii.hbmMask);
    if !ii.hbmColor.is_null() {
        G::DeleteObject(ii.hbmColor);
    }
    Some((w as u32, h as u32, rgba))
}

/// 界面用的 iced 图片句柄
unsafe fn icon_handle(path: &str, size: i32) -> Option<image::Handle> {
    extract_rgba(path, size).map(|(w, h, rgba)| image::Handle::from_rgba(w, h, rgba))
}

/* ============================ 扫描 / 启动 ============================ */
unsafe fn do_rescan(app: &mut Toolbox) {
    let t0 = Instant::now();
    let root = PathBuf::from(&app.root);
    let (cats, mut tools) = scan(&root, &exe_path());
    for t in tools.iter_mut() {
        t.icon = icon_handle(&t.path, 48);
    }
    app.cats = cats;
    app.tools = tools;
    // 同步更新惰性视图快照并按分类预先分组；扫描不频繁，复制一次成本可忽略。
    let mut by_cat: Vec<Vec<(usize, ToolItem)>> = vec![Vec::new(); app.cats.len()];
    let mut orphan = Vec::new();
    for (idx, tool) in app.tools.iter().enumerate() {
        if tool.cat > 0 && tool.cat < app.cats.len() {
            by_cat[tool.cat].push((idx, tool.clone()));
        } else {
            orphan.push((idx, tool.clone()));
        }
    }
    app.snapshot = Arc::new(ContentSnapshot {
        cats: app.cats.clone(),
        by_cat,
        orphan,
    });
    app.content_revision = app.content_revision.wrapping_add(1);
    app.scan_ms = t0.elapsed().as_millis();
    app.last_scan = Instant::now();
    app.note = format!(
        "{}   ·   共 {} 个分类   ·   耗时 {} ms",
        app.root,
        app.cats.len().saturating_sub(1),
        app.scan_ms
    );
    // 重扫描后分类数量可能变化，丢掉越界的折叠记录
    app.collapsed.retain(|&i| i < app.cats.len());
}

/* ==================== PE 兼容说明（dwmapi.dll） ====================
   winit 建窗时会无条件调 DwmSetWindowAttribute（系统背景材质相关），
   因此 dwmapi.dll 是加载期导入。实测 Win10/11 PE（含竹影清风PE）普遍
   自带 dwmapi.dll，不构成风险。曾尝试 /DELAYLOAD + delayimp 失败钩子
   做兜底，实测写 __pfnDliNotifyHook2 会引发 0xC0000005，已放弃。
   真正缺失的 winhttp.dll 则改为运行期动态加载（见下方 winhttp_api），
   缺失时壁纸静默走「缓存 → 乳白纯色」兜底，不影响启动。 */

/* ============================ Bing 壁纸（毛玻璃背景） ============================ */
/* 兜底链：Bing 实时壁纸 → 本地缓存(cache\wallpaper.jpg) → 乳白色纯色。
   全程静默降级：精简 PE 缺 WinHTTP / 证书库 / 网络时都自动走兜底，绝不影响工具箱本身。 */

/// exe 目录下 cache\wallpaper.jpg
fn wallpaper_cache_path() -> Option<PathBuf> {
    let exe = exe_path();
    let dir = exe.parent()?.join("cache");
    Some(dir.join("wallpaper.jpg"))
}

/* ---- PE 兜底：WinHTTP 不做加载期硬导入 ----
   精简 PE 可能没有 winhttp.dll：加载期硬导入会让 exe 弹「缺 DLL」直接起不来。
   改为运行期 LoadLibraryW + GetProcAddress；取不到就 Err，
   壁纸静默走「缓存 → 乳白纯色」兜底，工具箱本身完全不受影响。 */

/// WinHTTP API 函数指针集（签名与 winhttp.dll 实际导出一致）
#[allow(non_snake_case)]
struct WinHttpApi {
    open: unsafe extern "system" fn(*const u16, u32, *const u16, *const u16, u32) -> *mut core::ffi::c_void,
    set_option: unsafe extern "system" fn(*mut core::ffi::c_void, u32, *const core::ffi::c_void, u32) -> i32,
    connect: unsafe extern "system" fn(*mut core::ffi::c_void, *const u16, u16, u32) -> *mut core::ffi::c_void,
    open_request: unsafe extern "system" fn(*mut core::ffi::c_void, *const u16, *const u16, *const u16, *const u16, *const *const u16, u32) -> *mut core::ffi::c_void,
    send_request: unsafe extern "system" fn(*mut core::ffi::c_void, *const u16, u32, *const core::ffi::c_void, u32, u32, usize) -> i32,
    receive_response: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32,
    query_headers: unsafe extern "system" fn(*mut core::ffi::c_void, u32, *const u16, *mut core::ffi::c_void, *mut u32, *mut u32) -> i32,
    query_data_available: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> i32,
    read_data: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32, *mut u32) -> i32,
    close: unsafe extern "system" fn(*mut core::ffi::c_void) -> i32,
}

/// 首次调用时加载 winhttp.dll；加载失败 / 任一导出缺失 → None（全应用只试一次）
unsafe fn winhttp_api() -> Option<&'static WinHttpApi> {
    static CELL: std::sync::OnceLock<Option<WinHttpApi>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| unsafe {
        let dll = wide("winhttp.dll");
        let lib = LoadLibraryW(dll.as_ptr());
        if lib.is_null() {
            return None; // PE 没有 winhttp.dll
        }
        let get = |n: &[u8]| -> Option<usize> {
            // GetProcAddress 按名字取导出：名字是 ANSI（*const u8），返回 Option<函数指针>
            GetProcAddress(lib, n.as_ptr()).map(|f| f as usize)
        };
        macro_rules! need {
            ($name:literal as $ty:ty) => {
                match get($name) {
                    None => return None, // 组件不全，整体放弃
                    Some(p) => std::mem::transmute::<usize, $ty>(p),
                }
            };
        }
        Some(WinHttpApi {
            open: need!(b"WinHttpOpen\0" as _),
            set_option: need!(b"WinHttpSetOption\0" as _),
            connect: need!(b"WinHttpConnect\0" as _),
            open_request: need!(b"WinHttpOpenRequest\0" as _),
            send_request: need!(b"WinHttpSendRequest\0" as _),
            receive_response: need!(b"WinHttpReceiveResponse\0" as _),
            query_headers: need!(b"WinHttpQueryHeaders\0" as _),
            query_data_available: need!(b"WinHttpQueryDataAvailable\0" as _),
            read_data: need!(b"WinHttpReadData\0" as _),
            close: need!(b"WinHttpCloseHandle\0" as _),
        })
    })
    .as_ref()
}

/// WinHTTP 同步 GET（https）。系统缺组件 / 无网络时 Err。
unsafe fn http_get(host: &str, path: &str) -> Result<Vec<u8>, ()> {
    use std::ptr::{null, null_mut};
    let Some(api) = winhttp_api() else {
        return Err(());
    };
    let host_w = wide(host);
    let path_w = wide(path);
    let ua_w = wide("ZYWToolBox/2.0");

    let session = (api.open)(ua_w.as_ptr(), 1 /* WINHTTP_ACCESS_TYPE_NO_PROXY */, null(), null(), 0);
    if session.is_null() {
        return Err(());
    }
    // 各阶段 4s 超时：RESOLVE/CONNECT/SEND/RECEIVE_TIMEOUT = 2/3/4/5
    let t: u32 = 4_000;
    for opt in [2u32, 3, 4, 5] {
        (api.set_option)(session, opt, &t as *const u32 as *const core::ffi::c_void, 4);
    }
    let conn = (api.connect)(session, host_w.as_ptr(), 443, 0);
    if conn.is_null() {
        (api.close)(session);
        return Err(());
    }
    let verb = wide("GET");
    let req = (api.open_request)(
        conn,
        verb.as_ptr(),
        path_w.as_ptr(),
        null(),
        null(),
        null(),
        0x0080_0000, // WINHTTP_FLAG_SECURE
    );
    if req.is_null() {
        (api.close)(conn);
        (api.close)(session);
        return Err(());
    }
    // PE 证书库常不全：忽略 CA / 用途 / 域名 / 日期类证书错误（WINHTTP_OPTION_SECURITY_FLAGS=31）
    let ignore: u32 = 0x100 | 0x200 | 0x1000 | 0x2000;
    (api.set_option)(req, 31, &ignore as *const u32 as *const core::ffi::c_void, 4);

    let sent = (api.send_request)(req, null(), 0, null_mut(), 0, 0, 0) != 0
        && (api.receive_response)(req, null_mut()) != 0;
    if !sent {
        (api.close)(req);
        (api.close)(conn);
        (api.close)(session);
        return Err(());
    }
    // 状态码必须 200（WINHTTP_QUERY_STATUS_CODE=19 | WINHTTP_QUERY_FLAG_NUMBER=0x2000_0000）
    let mut status: u32 = 0;
    let mut sz: u32 = 4;
    (api.query_headers)(
        req,
        19 | 0x2000_0000,
        null(),
        &mut status as *mut u32 as *mut core::ffi::c_void,
        &mut sz,
        null_mut(),
    );

    let mut body: Vec<u8> = Vec::new();
    loop {
        let mut avail: u32 = 0;
        if (api.query_data_available)(req, &mut avail) == 0 || avail == 0 {
            break;
        }
        let start = body.len();
        body.resize(start + avail as usize, 0);
        let mut read: u32 = 0;
        if (api.read_data)(
            req,
            body[start..].as_mut_ptr() as *mut core::ffi::c_void,
            avail,
            &mut read,
        ) == 0
        {
            body.truncate(start);
            break;
        }
        body.truncate(start + read as usize);
        if body.len() > 32 * 1024 * 1024 {
            break; // 防御：壁纸不可能这么大
        }
    }

    (api.close)(req);
    (api.close)(conn);
    (api.close)(session);
    if status == 200 && !body.is_empty() {
        Ok(body)
    } else {
        Err(())
    }
}

/* ---- Bing 壁纸清单：一次拉近 8 天的图 URL，「换一张」在清单内轮换 ----
   进程内状态（Vec<String> + 当前下标）；会话内轮换，重启回到当天。 */
static BING_URLS: std::sync::Mutex<Option<(Vec<String>, usize)>> = std::sync::Mutex::new(None);

/// 提取 JSON 里全部 "url":"..."（HPImageArchive n=8 时是近 8 天的图）
fn extract_bing_urls(json: &[u8]) -> Vec<String> {
    let s = String::from_utf8_lossy(json);
    let key = "\"url\":\"";
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(i) = s[pos..].find(key) {
        let start = pos + i + key.len();
        if let Some(e) = s[start..].find('"') {
            let u = s[start..start + e].replace("\\/", "/");
            if !u.is_empty() {
                out.push(u);
            }
            pos = start + e;
        } else {
            break;
        }
    }
    out
}

/// 确保 URL 清单存在（空则拉一次 Bing 归档）。网络不可用返回 false。
unsafe fn ensure_bing_urls() -> bool {
    let mut g = match BING_URLS.lock() {
        Ok(g) => g,
        Err(_) => return false,
    };
    if g.as_ref().is_some_and(|(v, _)| !v.is_empty()) {
        return true;
    }
    let path = "/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=zh-CN";
    if let Ok(json) = http_get("cn.bing.com", path) {
        let urls = extract_bing_urls(&json);
        if !urls.is_empty() {
            *g = Some((urls, 0));
            return true;
        }
    }
    false
}

/// 取「当前 / 下一张」Bing 壁纸 jpg。initial=false 时指针先前进（换一张）；
/// 下载失败自动顺延到清单里的下一张，绕一圈为止，全失败返回 None。
unsafe fn fetch_bing_jpg(initial: bool) -> Option<Vec<u8>> {
    if !ensure_bing_urls() {
        return None;
    }
    let mut g = BING_URLS.lock().ok()?;
    let (urls, idx) = g.as_mut()?;
    if urls.is_empty() {
        return None;
    }
    if !initial {
        *idx = (*idx + 1) % urls.len();
    }
    for _ in 0..urls.len() {
        let path = format!("/{}", urls[*idx]);
        if let Ok(jpg) = http_get("cn.bing.com", &path) {
            if jpg.len() > 20_000 {
                return Some(jpg);
            }
        }
        *idx = (*idx + 1) % urls.len();
    }
    None
}

/// jpg → 预缩放到窗口物理尺寸（1:1）→ 提取主题色（驱动毛玻璃卡片）→ 轻微提亮 → iced Handle
/// （原「轻度模糊」已按用户要求去掉：壁纸保持清晰原图观感）
fn prepare_wallpaper(jpg: &[u8], tw: u32, th: u32) -> Option<image::Handle> {
    // ::image = jpeg 解码 crate（被 use iced::widget::image 遮蔽，需用 crate 全路径）
    let img = ::image::load_from_memory(jpg).ok()?;
    // Cover 行为等价：按目标宽高比居中裁切再缩放，正好铺满窗口
    let img = img.resize_to_fill(tw.max(1), th.max(1), ::image::imageops::FilterType::Triangle);
    let img = img.to_rgba8();
    let (w, h) = (img.width(), img.height());
    // 先在原图上提取主题色（不经过提亮，保持照片原色），再提亮像素做背景
    let (tr, tg, tb) = extract_theme_color(img.as_raw(), w, h);
    set_glass_color(tr, tg, tb);
    // ★ 自动识别壁纸明暗：顶部深 → 标题栏文字改白；整图深 → 正文文字改白
    let (top_dark, all_dark) = detect_wallpaper_darkness(&img);
    set_wallpaper_darkness(top_dark, all_dark);
    let mut rgba = img.into_raw();
    lighten(&mut rgba, 0.10);
    Some(image::Handle::from_rgba(w, h, rgba))
}

/// 采样区域平均相对亮度（0=纯黑，1=纯白）。
/// 只取最多 64×64 个采样点，速度快，足够判断明暗。
fn region_luminance(img: &::image::RgbaImage, y0: u32, y1: u32) -> f32 {
    let w = img.width();
    let h = img.height();
    let y0 = y0.min(h);
    let y1 = y1.min(h).max(y0);
    if w == 0 || h == 0 || y1 <= y0 {
        return 1.0;
    }
    let rows = (y1 - y0).min(64).max(1);
    let cols = w.min(64).max(1);
    let mut sum = 0.0f64;
    let mut n = 0.0f64;
    for ry in 0..rows {
        let y = y0 + ry * (y1 - y0) / rows;
        for rx in 0..cols {
            let x = rx * w / cols;
            let p = img.get_pixel(x, y).0;
            let lum = 0.2126 * p[0] as f32 / 255.0
                + 0.7152 * p[1] as f32 / 255.0
                + 0.0722 * p[2] as f32 / 255.0;
            sum += lum as f64;
            n += 1.0;
        }
    }
    if n <= 0.0 {
        1.0
    } else {
        (sum / n) as f32
    }
}

/// 判断壁纸顶部 / 整体是否偏暗。
/// 注意：显示前还会 lighten(0.10)，即亮度会变成 0.9*L + 0.1，这里一并折算。
fn detect_wallpaper_darkness(img: &::image::RgbaImage) -> (bool, bool) {
    const THRESHOLD: f32 = 0.50; // 低于该亮度 → 用白色文字
    let h = img.height();
    let top_l = region_luminance(img, 0, (h as f32 * 0.18) as u32);
    let all_l = region_luminance(img, 0, h);
    // 折算提亮后的实际亮度
    let top_disp = 0.9 * top_l + 0.1;
    let all_disp = 0.9 * all_l + 0.1;
    (top_disp < THRESHOLD, all_disp < THRESHOLD)
}

/* ---- 背景主题模式：true = Bing 壁纸（默认），false = 纯色乳白 ----
   存全局原子供样式函数读取（iced 的 style 闭包拿不到 App 状态）。
   默认 Bing：壁纸在启动时后台拉取并缓存，切换/兜底均静默。 */
static BG_BING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

fn bg_is_bing() -> bool {
    BG_BING.load(std::sync::atomic::Ordering::Relaxed)
}

/* ---- 壁纸主题色（毛玻璃卡片颜色来源） ----
   后台线程在 prepare_wallpaper 里提取，打包 RGB 存进原子变量；
   view 每帧经 glass_color() 读取，壁纸就绪的下一次重绘即自动换色。
   纯色模式 / 尚未提取（0）→ 用默认浅灰。 */
static GLASS_RGB: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/* ---- 壁纸明暗自动识别 ----
   顶部偏暗 → 标题栏（标题 / 三线图标 / 窗口按钮）文字改白色；
   整体偏暗 → 内容区（分类标题、工具名）文字改白色。
   PENDING = 后台刚解算出来的（还没显示），ACTIVE = 当前正在显示的壁纸。 */
static WALLPAPER_TOP_DARK: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static WALLPAPER_ALL_DARK: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static WALLPAPER_TOP_DARK_PENDING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static WALLPAPER_ALL_DARK_PENDING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Bing 壁纸是否已经加载成功并在窗口中显示。
/// 启动时壁纸还在下载/解码，这一小段时间里窗口用纯色兜底背景，
/// 板块也必须用同一套纯色主题配色，不能退回灰色板块。
static WALLPAPER_READY: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn wallpaper_ready() -> bool {
    WALLPAPER_READY.load(std::sync::atomic::Ordering::Relaxed)
}

/// 后台解算壁纸明暗（存 PENDING，等壁纸真正显示后才生效，避免文字提前变色）
fn set_wallpaper_darkness(top_dark: bool, all_dark: bool) {
    WALLPAPER_TOP_DARK_PENDING.store(top_dark, std::sync::atomic::Ordering::Relaxed);
    WALLPAPER_ALL_DARK_PENDING.store(all_dark, std::sync::atomic::Ordering::Relaxed);
}

/// 壁纸句柄送达 UI、真正显示时，再把 PENDING 的明暗结果提交为生效值
fn commit_wallpaper_darkness() {
    WALLPAPER_TOP_DARK.store(
        WALLPAPER_TOP_DARK_PENDING.load(std::sync::atomic::Ordering::Relaxed),
        std::sync::atomic::Ordering::Relaxed,
    );
    WALLPAPER_ALL_DARK.store(
        WALLPAPER_ALL_DARK_PENDING.load(std::sync::atomic::Ordering::Relaxed),
        std::sync::atomic::Ordering::Relaxed,
    );
    WALLPAPER_READY.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn wallpaper_top_dark() -> bool {
    bg_is_bing() && WALLPAPER_TOP_DARK.load(std::sync::atomic::Ordering::Relaxed)
}

fn wallpaper_all_dark() -> bool {
    bg_is_bing() && WALLPAPER_ALL_DARK.load(std::sync::atomic::Ordering::Relaxed)
}

/// 标题栏文字颜色：壁纸顶部深色时自动转白。
fn title_text_color() -> Color {
    if wallpaper_top_dark() {
        Color::from_rgb(0.972, 0.972, 0.980)
    } else {
        C_TEXT
    }
}

/// 内容区文字颜色：壁纸整体深色时自动转白。
fn body_text_color() -> Color {
    if wallpaper_all_dark() {
        Color::from_rgb(0.945, 0.945, 0.955)
    } else {
        C_TEXT
    }
}

/// 内容区次要文字颜色。
fn body_faint_color() -> Color {
    if wallpaper_all_dark() {
        Color::from_rgb(0.760, 0.765, 0.790)
    } else {
        C_FAINT
    }
}

/// 是否使用「纯色主题板块」配色：
/// 纯色主题，或启动时 Bing 壁纸还没加载出来的那一小段时间。
fn use_theme_card() -> bool {
    !bg_is_bing() || !wallpaper_ready()
}

/// 悬停底色：
/// - 纯色主题 / 壁纸未就绪：用当前主题色混合出的同色系高亮
/// - 深色壁纸：深色高亮（否则白字会被浅色底吃掉）
/// - 浅色壁纸：原来的浅灰
fn hover_bg() -> Color {
    if use_theme_card() {
        let c = solid_color(solid_color_index());
        return mix_color(c.bg, c.accent, 0.22);
    }
    if wallpaper_all_dark() {
        Color::from_rgb(0.176, 0.184, 0.212)
    } else {
        C_HOVER_BG
    }
}

/// 按下底色
fn sel_bg() -> Color {
    if use_theme_card() {
        let c = solid_color(solid_color_index());
        return mix_color(c.bg, c.accent, 0.34);
    }
    if wallpaper_all_dark() {
        Color::from_rgb(0.235, 0.247, 0.282)
    } else {
        C_SEL_BG
    }
}

/// 当前纯色主题下标（样式函数拿不到 App 状态，用全局原子同步）
static SOLID_COLOR_INDEX: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

fn solid_color_index() -> usize {
    SOLID_COLOR_INDEX.load(std::sync::atomic::Ordering::Relaxed)
}

fn set_solid_color_index(i: usize) {
    SOLID_COLOR_INDEX.store(i % SOLID_COLORS.len(), std::sync::atomic::Ordering::Relaxed);
}

/// 颜色线性混合（t=0 取 a，t=1 取 b）
fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::from_rgb(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
    )
}

fn set_glass_color(r: u8, g: u8, b: u8) {
    let v = ((r as u32) << 16) | ((g as u32) << 8) | b as u32;
    GLASS_RGB.store(v, std::sync::atomic::Ordering::Relaxed);
}

fn glass_color() -> Color {
    // ★ 纯色主题 / 壁纸尚未加载完成：
    //   板块背景跟随当前主题色（不再是灰色），
    //   用主题浅色与强调色混合出同色系、加深的板块底色（完全不透明）。
    if use_theme_card() {
        let c = solid_color(solid_color_index());
        return mix_color(c.bg, c.accent, 0.16);
    }
    let v = GLASS_RGB.load(std::sync::atomic::Ordering::Relaxed);
    let base = if v == 0 {
        C_GLASS
    } else {
        Color::from_rgba(
            ((v >> 16) & 0xFF) as f32 / 255.0,
            ((v >> 8) & 0xFF) as f32 / 255.0,
            (v & 0xFF) as f32 / 255.0,
            0.62,
        )
    };
    if wallpaper_all_dark() {
        // 深色壁纸：板块压暗，正文用白色，保证可读
        Color::from_rgba(base.r * 0.25, base.g * 0.25, base.b * 0.25, 0.88)
    } else {
        base
    }
}

/// 主题色提取：4bit/通道量化统计 → 取最大桶平均色 → HSL 修正可读区间。
/// 亮色壁纸/暗色壁纸都输出一张「亮度适中、饱和度收敛」的卡片色，
/// 深色文字（#1D1E22）压在上面始终可读。
fn extract_theme_color(rgba: &[u8], w: u32, h: u32) -> (u8, u8, u8) {
    let total = (w as usize).saturating_mul(h as usize).max(1);
    // 采样约 2 万像素：步长按总像素摊开（字节步长，4 的倍数）
    let step_px = (total / 20_000).max(1);
    let stride = step_px * 4;
    const BUCKETS: usize = 4096; // 4bit × RGB 三通道
    let mut counts = [0u32; BUCKETS];
    let mut sums = [0u64; BUCKETS * 3];
    let mut i = 0usize;
    while i + 3 < rgba.len() {
        let (r, g, b) = (rgba[i] as usize, rgba[i + 1] as usize, rgba[i + 2] as usize);
        let k = ((r >> 4) << 8) | ((g >> 4) << 4) | (b >> 4);
        counts[k] += 1;
        sums[k * 3] += r as u64;
        sums[k * 3 + 1] += g as u64;
        sums[k * 3 + 2] += b as u64;
        i += stride;
    }
    // 最大桶 = 主导色块（纯平均色会把照片 muddy 成灰，量化桶保饱和度）
    let (mut best, mut best_n) = (0usize, 0u32);
    for (k, &n) in counts.iter().enumerate() {
        if n > best_n {
            best = k;
            best_n = n;
        }
    }
    let n = best_n.max(1) as f32;
    let r = sums[best * 3] as f32 / n / 255.0;
    let g = sums[best * 3 + 1] as f32 / n / 255.0;
    let b = sums[best * 3 + 2] as f32 / n / 255.0;

    // HSL 修正：亮度 0.62~0.80（卡片不刺眼、深字可读），饱和度 0.10~0.40
    let (hue, sat, li) = rgb_to_hsl(r, g, b);
    let (r, g, b) = hsl_to_rgb(hue, sat.clamp(0.10, 0.40), li.clamp(0.62, 0.80));
    ((r * 255.0).round() as u8, (g * 255.0).round() as u8, (b * 255.0).round() as u8)
}

fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let hue = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (hue / 6.0, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s <= f32::EPSILON {
        return (l, l, l);
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

fn lighten(rgba: &mut [u8], k: f32) {
    for v in rgba.iter_mut() {
        *v = (*v as f32 * (1.0 - k) + 255.0 * k) as u8;
    }
}

/// 壁纸加载：Bing 实时 → 缓存 → None（view 用乳白色兜底）。任何失败都静默。
/// tw/th 是窗口物理像素尺寸（逻辑尺寸 × DPI 系数），用于把壁纸预缩放到 1:1。
/// next=false 拉当前（清单第 0 张 / 当天），next=true 拉下一张（「换一张」）。
unsafe fn load_wallpaper(tw: u32, th: u32, next: bool) -> Option<image::Handle> {
    // 1) Bing 实时
    if let Some(jpg) = fetch_bing_jpg(!next) {
        if let Some(handle) = prepare_wallpaper(&jpg, tw, th) {
            if let Some(p) = wallpaper_cache_path() {
                if let Some(dir) = p.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let _ = std::fs::write(&p, &jpg);
            }
            return Some(handle);
        }
    }
    // 2) 本地缓存（离线 / PE 无网络兜底）
    if let Some(p) = wallpaper_cache_path() {
        if let Ok(jpg) = std::fs::read(&p) {
            if let Some(handle) = prepare_wallpaper(&jpg, tw, th) {
                return Some(handle);
            }
        }
    }
    // 3) None → 乳白色纯色兜底
    None
}

/* ==================== 窗口圆角（SetWindowRgn，纯 GDI，PE 可用） ==================== */
// ★ 不用 DWM（Win11 圆角 API）—— 精简 PE 没有 DWM；SetWindowRgn 是 GDI 老 API，
//   WinXP 起就支持，软件渲染下也完全生效。区域所有权交给系统，不用 DeleteObject。
static APP_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// 枚举回调：找到本进程第一个可见的顶层窗口（就是我们的主窗口）
unsafe extern "system" fn enum_hwnd_proc(hwnd: F::HWND, lparam: isize) -> i32 {
    let mut pid: u32 = 0;
    W::GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == std::process::id() && W::IsWindowVisible(hwnd) != 0 {
        unsafe { *(lparam as *mut isize) = hwnd as isize; }
        return 0; // 找到即停
    }
    1
}

unsafe fn find_app_hwnd() -> F::HWND {
    let mut found: isize = 0;
    W::EnumWindows(Some(enum_hwnd_proc), &mut found as *mut isize as isize);
    found as F::HWND
}

/// 给窗口套一个圆角矩形区域（半径 RADIUS×DPI）。窗口尺寸变化后需重新套。
/// ★ 自愈：APP_HWND 还没被后台线程填上时，就在这里自己找一次 ——
///   双击启动 / SmartScreen / PE 慢盘都可能让窗口出现得比后台线程的
///   重试窗口晚，之前那种「只在启动时找一次句柄」的写法会让圆角永远丢失。
fn apply_round_rgn() {
    unsafe {
        let mut hwnd = APP_HWND.load(std::sync::atomic::Ordering::Relaxed) as F::HWND;
        if hwnd.is_null() {
            let hw = find_app_hwnd();
            if hw.is_null() {
                return; // 窗口还没出来，等下一次触发
            }
            APP_HWND.store(hw as isize, std::sync::atomic::Ordering::Relaxed);
            hwnd = hw;
        }
        let mut rc = F::RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if W::GetWindowRect(hwnd, &mut rc) == 0 {
            return;
        }
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);
        // SetWindowRgn 在 windows-sys 里归在 Graphics::Gdi（user32 导出）
        // 窗口圆角与卡片/格子同一圆度：逻辑 RADIUS × DPI 系数 = 物理半径
        let rr = (RADIUS * dpi_scale()).round().max(2.0) as i32;
        let rgn = G::CreateRoundRectRgn(0, 0, w + 1, h + 1, rr, rr);
        if !rgn.is_null() {
            G::SetWindowRgn(hwnd, rgn, 1); // 区域所有权移交系统，不 DeleteObject
        }
    }
}

/// 后台线程：等窗口创建出来（winit 异步建窗），找到 HWND 后套圆角并记住句柄。
/// 重试窗口 30s（60 次 × 500ms）—— 双击启动带 SmartScreen 检查 / PE 慢盘时
/// 窗口可能出现得很晚；就算这里超时，apply_round_rgn 的自愈逻辑也能兜住。
fn spawn_round_rgn_worker() {
    std::thread::Builder::new()
        .name("round-rgn".into())
        .spawn(|| {
            for _ in 0..60 {
                std::thread::sleep(std::time::Duration::from_millis(500));
                unsafe {
                    let hw = find_app_hwnd();
                    if !hw.is_null() {
                        APP_HWND.store(hw as isize, std::sync::atomic::Ordering::Relaxed);
                        apply_round_rgn();
                        // 注意：这里不装 nc_guard —— 跨线程换窗口过程不安全，
                        // 子类化由主线程的 update 触发点（Resized/WallpaperReady 等）完成
                        return;
                    }
                }
            }
        })
        .ok();
}

/* ==================== Win32 经典边框抑制（子类化） ====================
   iced/winit 的无边框窗口内部仍保留 WS_CAPTION 样式（靠 WM_NCCALCSIZE
   把非客户区藏掉）。但 winit 处理 WM_NCACTIVATE 时最后调了 DefWindowProc ——
   窗口失活（点别处 / 点启动工具后）或激活时系统就会把经典 Win32 标题栏
   + 彩色边框整个画出来，覆盖我们的沉浸式 UI（用户截图实锤）。
   处理：SetWindowLongPtrW 子类化窗口过程 —— WM_NCACTIVATE 返回 TRUE
   （激活状态照常切换，但不让系统重画非客户区）、WM_NCPAINT 吞掉，
   其余消息全部 CallWindowProcW 转回 winit 原过程（焦点/输入不受影响，
   winit 的 WM_SETFOCUS/WM_KILLFOCUS 焦点事件路径仍在）。 */
static ORIG_WNDPROC: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

unsafe extern "system" fn nc_guard_proc(
    hwnd: F::HWND,
    msg: u32,
    wparam: F::WPARAM,
    lparam: F::LPARAM,
) -> isize {
    match msg {
        // 失活/激活时不让系统重画经典标题栏+边框；激活状态本身照常切换
        W::WM_NCACTIVATE => 1,
        // 非客户区绘制请求：直接吞掉（我们的 UI 全是客户区自绘）
        W::WM_NCPAINT => 0,
        _ => {
            let prev = ORIG_WNDPROC.load(std::sync::atomic::Ordering::Relaxed);
            if prev != 0 {
                let f: W::WNDPROC = std::mem::transmute(prev);
                W::CallWindowProcW(f, hwnd, msg, wparam, lparam)
            } else {
                W::DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
    }
}

/// 子类化主窗口（只做一次，必须在拥有窗口的主线程/事件循环线程上调用）。
/// 没找到窗口就静默返回 —— 反正后面还有多个触发时机。
unsafe fn install_nc_guard() {
    if ORIG_WNDPROC.load(std::sync::atomic::Ordering::Relaxed) != 0 {
        return; // 已装过
    }
    let hwnd = APP_HWND.load(std::sync::atomic::Ordering::Relaxed) as F::HWND;
    if hwnd.is_null() {
        return;
    }
    let prev = W::SetWindowLongPtrW(hwnd, W::GWLP_WNDPROC, nc_guard_proc as *const () as isize);
    if prev != 0 {
        ORIG_WNDPROC.store(prev, std::sync::atomic::Ordering::Relaxed);
    }
}

/* ============================ 启动工具 ============================ */

/// 弹一个错误提示框
unsafe fn error_box(msg: &str) {
    let m = wide(msg);
    let c = wide(APP_TITLE);
    W::MessageBoxW(
        std::ptr::null_mut(),
        m.as_ptr(),
        c.as_ptr(),
        W::MB_OK | W::MB_ICONERROR,
    );
}

/// 「关于」内容改为窗口内非模态提示，参见 Msg::About。

/// 启动一个工具：用 `cmd /c "路径"` —— 与手动在命令行里运行完全一致，
/// 并加 CREATE_NO_WINDOW 隐藏 cmd 黑窗（目标程序自己的窗口照常显示）。
unsafe fn launch(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    if !p.is_file() {
        return Err(format!("文件不存在：\n{}", path));
    }
    let work = p
        .parent()
        .map(|d| d.to_string_lossy().to_string())
        .unwrap_or_default();

    let comspec =
        std::env::var("COMSPEC").unwrap_or_else(|_| "C:\\Windows\\System32\\cmd.exe".into());
    let app = wide(&comspec);
    let mut cmd = wide(&format!("/c \"{}\"", path));
    let dir = wide(&work);

    let mut si: T::STARTUPINFOW = std::mem::zeroed();
    si.cb = std::mem::size_of::<T::STARTUPINFOW>() as u32;
    let mut pi: T::PROCESS_INFORMATION = std::mem::zeroed();

    let ok = T::CreateProcessW(
        app.as_ptr(),
        cmd.as_mut_ptr(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        T::CREATE_NO_WINDOW, // ★ 隐藏 cmd 窗口
        std::ptr::null_mut(),
        if work.is_empty() {
            std::ptr::null()
        } else {
            dir.as_ptr()
        },
        &mut si,
        &mut pi,
    );

    if ok != 0 {
        let _ = F::CloseHandle(pi.hProcess);
        let _ = F::CloseHandle(pi.hThread);
        Ok(())
    } else {
        Err(format!(
            "启动失败（错误码 {}）。\n\n{}",
            F::GetLastError(),
            path
        ))
    }
}

/* ==================== 外置参数：run:"<工具>" ==================== */

/// 去掉首尾成对引号
fn unquote(s: &str) -> String {
    let t = s.trim();
    let b = t.as_bytes();
    if b.len() >= 2 {
        let f = b[0];
        let l = b[b.len() - 1];
        if (f == b'"' && l == b'"') || (f == b'\'' && l == b'\'') {
            return t[1..t.len() - 1].to_string();
        }
    }
    t.to_string()
}

/// 解析 `run:<目标>`，兼容 /run: 、-run: 、--run= 写法
fn parse_run_arg() -> Option<String> {
    for a in std::env::args().skip(1) {
        let t = a.trim();
        let low = t.to_lowercase();
        let body = if low.starts_with("run:") {
            t.get(4..)
        } else if low.starts_with("/run:") || low.starts_with("-run:") {
            t.get(5..)
        } else if low.starts_with("--run=") {
            t.get(6..)
        } else {
            None
        };
        if let Some(b) = body {
            let q = unquote(b);
            if !q.is_empty() {
                return Some(q);
            }
        }
    }
    None
}

/// 在扫描结果里找最匹配的工具，返回 tools 下标
/// 依次尝试：主程序文件名 / 去扩展名 / 工具名 —— 完全相等 > 去扩展名相等 > 前缀 > 包含
fn find_tool(app: &Toolbox, query: &str) -> Option<usize> {
    let q = norm(query);
    let qstem = norm(
        Path::new(query)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(query),
    );
    if q.is_empty() {
        return None;
    }
    let mut best: Option<(i32, usize)> = None;
    for (i, t) in app.tools.iter().enumerate() {
        let f = norm(&t.desc); // 主程序文件名（含扩展名）
        let fs = norm(
            Path::new(&t.desc)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(""),
        );
        let n = norm(&t.name); // 工具显示名
        let sc = if f == q || fs == q || n == q {
            100
        } else if !qstem.is_empty() && (f == qstem || fs == qstem || n == qstem) {
            90
        } else if f.starts_with(&q) || n.starts_with(&q) {
            60
        } else if f.contains(&q) || n.contains(&q) {
            40
        } else {
            0
        };
        if sc > 0 && best.map(|(bs, _)| sc > bs).unwrap_or(true) {
            best = Some((sc, i));
        }
    }
    best.map(|(_, i)| i)
}

/// 规范化路径：把 "a\b\..\c" 折叠成 "a\c"。
/// 不用 canonicalize（会带上 \\?\ 前缀，资源管理器打不开）。
fn normalize_path(p: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c.as_os_str()),
        }
    }
    out
}

fn resolve_root(exe_dir: &Path) -> PathBuf {
    if let Ok(v) = std::env::var("ZYWPECORE_TOOLS") {
        let p = PathBuf::from(v);
        if p.is_dir() {
            return normalize_path(&p);
        }
    }
    // 1) exe 同级的 Tools（正式 PE 布局）
    let sub = exe_dir.join("Tools");
    if sub.is_dir() {
        return normalize_path(&sub);
    }
    // 2) 向上最多找 3 层 Tools：
    //    开发时 exe 在 <源码>\target\release\，工具目录在 <源码>\Tools\。
    //    之前这里只找 1 层，会把 target\release 当成工具根目录，
    //    导致「打开目录」打开到编译目录、列表里也没有应用。
    let mut cur = exe_dir.to_path_buf();
    for _ in 0..3 {
        let up = cur.join("..").join("Tools");
        if up.is_dir() {
            return normalize_path(&up);
        }
        cur = cur.join("..");
    }
    // 3) exe 同级有多个子目录 → 自身就是工具根目录
    let mut subdirs = 0;
    if let Ok(rd) = std::fs::read_dir(exe_dir) {
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                subdirs += 1;
            }
        }
    }
    if subdirs >= 2 {
        return normalize_path(exe_dir);
    }
    normalize_path(exe_dir)
}

/// 打开一个目录（资源管理器）。
/// 依次尝试：
///   1) ShellExecuteW("open", 目录)      —— 正常系统
///   2) ShellExecuteW("open", explorer.exe, "目录") —— 部分 PE 的关联注册不同
///   3) cmd /c start "" "目录"           —— 最后的兜底
fn open_directory(path: &Path) -> Result<(), String> {
    if !path.is_dir() {
        return Err(format!("目录不存在：{}", path.display()));
    }
    let p = wide(&path.to_string_lossy());
    let op = wide("open");

    // 1) 直接用目录调用 ShellExecuteW
    let ret = unsafe {
        S::ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            p.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            W::SW_SHOWNORMAL,
        )
    };
    if (ret as isize) > 32 {
        return Ok(());
    }

    // 2) 用 explorer.exe 打开
    let explorer = wide("explorer.exe");
    let arg = wide(&format!("\"{}\"", path.to_string_lossy()));
    let ret2 = unsafe {
        S::ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            explorer.as_ptr(),
            arg.as_ptr(),
            std::ptr::null_mut(),
            W::SW_SHOWNORMAL,
        )
    };
    if (ret2 as isize) > 32 {
        return Ok(());
    }

    // 3) 兜底：cmd /c start "" "<目录>"
    let comspec =
        std::env::var("COMSPEC").unwrap_or_else(|_| "C:\\Windows\\System32\\cmd.exe".into());
    let cmd_exe = wide(&comspec);
    let mut cmd = wide(&format!("/c start \"\" \"{}\"", path.to_string_lossy()));
    let mut si: T::STARTUPINFOW = unsafe { std::mem::zeroed() };
    si.cb = std::mem::size_of::<T::STARTUPINFOW>() as u32;
    let mut pi: T::PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    let ok = unsafe {
        T::CreateProcessW(
            cmd_exe.as_ptr(),
            cmd.as_mut_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            T::CREATE_NO_WINDOW,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut si,
            &mut pi,
        )
    };
    if ok != 0 {
        unsafe {
            let _ = F::CloseHandle(pi.hProcess);
            let _ = F::CloseHandle(pi.hThread);
        }
        Ok(())
    } else {
        let err = unsafe { F::GetLastError() };
        Err(format!(
            "无法打开目录（ShellExecuteW={} / explorer={} / CreateProcess={}）",
            ret as isize,
            ret2 as isize,
            err
        ))
    }
}

/* ============ 竹影清风文件资源管理器（自定义 EXE） ============ */

/// 文件资源管理器在每个盘符根目录下的相对位置：.\windows\竹影清风文件资源管理器.exe
const FILE_MANAGER_REL: &str = "windows\\竹影清风文件资源管理器.exe";

/// 遍历所有盘符，生成候选路径 <盘符>:\windows\竹影清风文件资源管理器.exe
fn file_manager_candidates() -> Vec<PathBuf> {
    (b'A'..=b'Z')
        .map(|b| PathBuf::from(format!("{}:\\{}", b as char, FILE_MANAGER_REL)))
        .collect()
}

/// 全盘查找「竹影清风文件资源管理器.exe」
/// 先逐个盘符检查根目录下的 windows\，命中即返回（一个盘就一次 stat，很快）。
fn find_file_manager() -> Option<PathBuf> {
    for p in file_manager_candidates() {
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// 用自定义文件资源管理器打开指定目录。
/// 约定见「竹影清风PE文件资源管理器\src\main.cpp」的 ParseTargetDir()：
///   第一个命令行参数 = 要打开的目录（传文件则打开其所在目录）。
fn launch_file_manager(exe: &Path, dir: &Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!("目录不存在：{}", dir.display()));
    }
    let app = wide_os(exe.as_os_str());
    let mut cmd = wide(&format!(
        "\"{}\" \"{}\"",
        exe.to_string_lossy(),
        dir.to_string_lossy()
    ));
    let work = exe.parent().map(|d| wide_os(d.as_os_str()));

    let mut si: T::STARTUPINFOW = unsafe { std::mem::zeroed() };
    si.cb = std::mem::size_of::<T::STARTUPINFOW>() as u32;
    let mut pi: T::PROCESS_INFORMATION = unsafe { std::mem::zeroed() };

    let ok = unsafe {
        T::CreateProcessW(
            app.as_ptr(),
            cmd.as_mut_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            0, // 正常显示（文件资源管理器自己管窗口）
            std::ptr::null_mut(),
            match &work {
                Some(w) => w.as_ptr(),
                None => std::ptr::null(),
            },
            &mut si,
            &mut pi,
        )
    };
    if ok != 0 {
        unsafe {
            let _ = F::CloseHandle(pi.hProcess);
            let _ = F::CloseHandle(pi.hThread);
        }
        Ok(())
    } else {
        let err = unsafe { F::GetLastError() };
        Err(format!(
            "启动「{}」失败（错误码 {}）",
            exe.to_string_lossy(),
            err
        ))
    }
}

/// 根据工具根目录生成窗口标题。构建目录名（release/debug）不会出现在标题中。
fn product_title(root_name: &str) -> String {
    let lower = root_name.to_ascii_lowercase();
    if lower == "tools" || lower.contains("release") || lower.contains("debug") {
        return APP_TITLE.to_string();
    }
    format!("竹影清风{}工具箱", root_name)
}

/* ==================== 外置接口：导出应用列表（JSON + 图标 PNG） ==================== */

/// 解析 `export:<输出JSON路径>`，兼容 /export: 、-export: 、--export= 以及 list: 系列
fn parse_export_arg() -> Option<String> {
    for a in std::env::args().skip(1) {
        let t = a.trim();
        let low = t.to_lowercase();
        let body = if low.starts_with("export:") {
            t.get(7..)
        } else if low.starts_with("/export:") || low.starts_with("-export:") {
            t.get(8..)
        } else if low.starts_with("--export=") {
            t.get(9..)
        } else if low.starts_with("list:") {
            t.get(5..)
        } else if low.starts_with("/list:") || low.starts_with("-list:") {
            t.get(6..)
        } else if low.starts_with("--list=") {
            t.get(7..)
        } else {
            None
        };
        if let Some(b) = body {
            let q = unquote(b);
            if !q.is_empty() {
                return Some(q);
            }
        }
    }
    None
}

/// JSON 字符串转义（输出 UTF-8，中文直接写）
fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{08}' => o.push_str("\\b"),
            '\u{0c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// 把应用名洗成 Windows 文件名安全的字符串（非法字符换成下划线）
fn safe_name(s: &str) -> String {
    let mut o: String = s
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if (c as u32) < 0x20 => '_',
            c => c,
        })
        .collect();
    if o.trim().is_empty() {
        o.push_str("icon");
    }
    if o.chars().count() > 48 {
        o = o.chars().take(48).collect();
    }
    o
}

/* ---------- 极简 base64：把 PNG 内嵌进 JSON，接口自包含、外部零依赖 ---------- */
const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(data: &[u8]) -> String {
    let mut o = String::with_capacity((data.len() + 2) / 3 * 4);
    let mut i = 0usize;
    while i + 3 <= data.len() {
        let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8) | (data[i + 2] as u32);
        o.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
        o.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
        o.push(B64_TABLE[((n >> 6) & 63) as usize] as char);
        o.push(B64_TABLE[(n & 63) as usize] as char);
        i += 3;
    }
    match data.len() - i {
        1 => {
            let n = (data[i] as u32) << 16;
            o.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
            o.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
            o.push_str("==");
        }
        2 => {
            let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8);
            o.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
            o.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
            o.push(B64_TABLE[((n >> 6) & 63) as usize] as char);
            o.push('=');
        }
        _ => {}
    }
    o
}

/* ---------- 极简 PNG 编码：store(无压缩) deflate + crc32，零依赖 ---------- */
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn png_chunk(out: &mut Vec<u8>, typ: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(typ);
    out.extend_from_slice(data);
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(typ);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

/// 把 RGBA 像素编码成 PNG（8 位 RGBA，无隔行）
fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let stride = (w * 4) as usize;
    // 每行前加滤波器字节 0（None）
    let mut raw = Vec::with_capacity((stride + 1) * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }

    // zlib：2 字节头 + 若干 stored deflate 块 + adler32
    let mut z: Vec<u8> = vec![0x78, 0x01];
    let mut off = 0usize;
    while off < raw.len() {
        let n = (raw.len() - off).min(65535);
        z.push(if off + n == raw.len() { 0x01 } else { 0x00 });
        z.extend_from_slice(&(n as u16).to_le_bytes());
        z.extend_from_slice(&(!(n as u16)).to_le_bytes());
        z.extend_from_slice(&raw[off..off + n]);
        off += n;
    }
    let mut a = 1u32;
    let mut b = 0u32;
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());

    let mut out: Vec<u8> = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // color type: RGBA
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace
    png_chunk(&mut out, b"IHDR", &ihdr);
    png_chunk(&mut out, b"IDAT", &z);
    png_chunk(&mut out, b"IEND", &[]);
    out
}

/// 导出应用清单：
///   <输出JSON>              结构化清单（UTF-8）：标题 / 根目录 / 分类 / 应用(名称,路径,分类,图标)
///   <输出JSON所在目录>\icons\  每个应用一个 PNG 图标（48×48，与界面一致）
/// 返回导出的应用数量。
fn export_apps(app: &Toolbox, out: &Path) -> Result<usize, String> {
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("无法创建输出目录 {}：{}", parent.display(), e))?;

    let icon_dir = parent.join("icons");
    // 独立 PNG 是可选产物；某些受限环境只允许调用方预先创建目录 / 文件。
    // 即使这里失败，后面的 icon_base64 仍能完整携带图标，不应让整个导出失败。
    let icons_available = std::fs::create_dir_all(&icon_dir).is_ok();

    let mut s = String::new();
    s.push_str("{\n");
    s.push_str("  \"schema\": \"zytoolbox.apps.v1\",\n");
    s.push_str(&format!("  \"title\": {},\n", json_str(&app.title)));
    s.push_str(&format!("  \"root\": {},\n", json_str(&app.root)));
    s.push_str(&format!("  \"version\": {},\n", json_str(APP_VER)));
    s.push_str(&format!("  \"app_count\": {},\n", app.tools.len()));

    // 分类
    s.push_str("  \"categories\": [\n");
    for (i, c) in app.cats.iter().enumerate() {
        s.push_str(&format!(
            "    {{\"index\": {}, \"name\": {}, \"count\": {}}}{}\n",
            i,
            json_str(&c.name),
            c.count,
            if i + 1 < app.cats.len() { "," } else { "" }
        ));
    }
    s.push_str("  ],\n");

    // 应用
    s.push_str("  \"apps\": [\n");
    for (i, t) in app.tools.iter().enumerate() {
        let cat_name = app.cats.get(t.cat).map(|c| c.name.as_str()).unwrap_or("");

        // 图标：独立 PNG 文件 + 内嵌 base64，两条路都给，外部按需取用
        let (icon_rel, icon_b64): (Option<String>, Option<String>) =
            match unsafe { extract_rgba(&t.path, 48) } {
                Some((w, h, rgba)) => {
                    let png = encode_png(w, h, &rgba);
                    let fname = format!("{:03}_{}.png", i, safe_name(&t.name));
                    let icon_path = icon_dir.join(&fname);
                    // PNG 写盘失败只影响可选的 icon 字段；base64 数据照常导出。
                    let icon_rel = if icons_available && std::fs::write(&icon_path, &png).is_ok() {
                        Some(format!("icons/{}", fname))
                    } else {
                        None
                    };
                    (
                        icon_rel,
                        Some(format!("data:image/png;base64,{}", base64(&png))),
                    )
                }
                None => (None, None),
            };

        s.push_str("    {\n");
        s.push_str(&format!("      \"name\": {},\n", json_str(&t.name)));
        s.push_str(&format!("      \"path\": {},\n", json_str(&t.path)));
        s.push_str(&format!("      \"category\": {},\n", json_str(cat_name)));
        s.push_str(&format!("      \"category_index\": {},\n", t.cat));
        s.push_str(&format!("      \"desc\": {},\n", json_str(&t.desc)));
        match &icon_rel {
            Some(v) => s.push_str(&format!("      \"icon\": {},\n", json_str(v))),
            None => s.push_str("      \"icon\": null,\n"),
        }
        match &icon_b64 {
            Some(v) => s.push_str(&format!("      \"icon_base64\": {}\n", json_str(v))),
            None => s.push_str("      \"icon_base64\": null\n"),
        }
        s.push_str(&format!(
            "    }}{}\n",
            if i + 1 < app.tools.len() { "," } else { "" }
        ));
    }
    s.push_str("  ]\n");
    s.push_str("}\n");

    std::fs::write(out, s.as_bytes()).map_err(|e| format!("无法写入 {}：{}", out.display(), e))?;
    Ok(app.tools.len())
}

/* ==================== 样式（沉浸式 · 单首页 · 无边框格子） ==================== */

/// 桌面格子：透明（浮在毛玻璃卡片上），悬停使用不透明底色，避免软件渲染残影。
fn tile_style(_t: &Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: None,
        text_color: body_text_color(),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: RADIUS.into(),
        },
        shadow: Default::default(),
    };
    match status {
        button::Status::Hovered => button::Style {
            background: Some(hover_bg().into()),
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(sel_bg().into()),
            ..base
        },
        _ => base,
    }
}

/// 毛玻璃卡片（分类块）：无描边（用户要求板块不带边框线）
fn glass_card_style(_t: &Theme) -> container::Style {
    container::Style {
        background: Some(glass_color().into()),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: RADIUS.into(),
        },
        shadow: Default::default(),
        text_color: None,
    }
}

/// 分类分割线（可点击折叠 / 展开）：平时透明，悬停浅灰，无任何描边
fn section_style(_t: &Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: None,
        text_color: body_text_color(),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: RADIUS.into(),
        },
        shadow: Default::default(),
    };
    match status {
        button::Status::Hovered => button::Style {
            background: Some(hover_bg().into()),
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(sel_bg().into()),
            ..base
        },
        _ => base,
    }
}

/// 右上角“三”字菜单触发器：无边框，不绘制悬停底色
fn menu_trigger_style(_t: &Theme, _status: button::Status) -> button::Style {
    let base = button::Style {
        // 触发器直接位于壁纸/标题栏上，不绘制悬停底色，避免局部重绘留下残影。
        background: None,
        text_color: C_TEXT,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 10.0.into(),
        },
        shadow: Default::default(),
    };
    base
}

/// 下拉菜单中的单行按钮
fn menu_item_style(_t: &Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        // 普通态也绘制不透明底色，离开悬停项时会完整覆盖旧高亮，杜绝拖尾。
        background: Some(C_MENU_BG.into()),
        text_color: C_TEXT,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 8.0.into(),
        },
        shadow: Default::default(),
    };
    match status {
        button::Status::Hovered => button::Style {
            background: Some(C_HOVER_BG.into()),
            text_color: C_ACCENT,
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(C_SEL_BG.into()),
            ..base
        },
        _ => base,
    }
}

/// 下拉菜单面板：使用完全不透明的底色，避免 tiny-skia 软件渲染在重绘时
/// 反复混合半透明像素而出现“越 hover 越黑 / 拖尾”的累积瑕疵。
fn menu_panel_style(_t: &Theme) -> container::Style {
    container::Style {
        background: Some(C_MENU_BG.into()),
        border: Border {
            color: C_LINE,
            width: 1.0,
            radius: RADIUS.into(),
        },
        shadow: Default::default(),
        text_color: None,
    }
}

/// 无边框纯文字按钮
#[allow(dead_code)]
fn link_style(_t: &Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: None,
        text_color: C_SUB,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: RADIUS.into(),
        },
        shadow: Default::default(),
    };
    match status {
        button::Status::Hovered => button::Style {
            background: Some(C_HOVER_BG.into()),
            text_color: C_ACCENT,
            ..base
        },
        _ => base,
    }
}

/// 标题栏窗口按钮（close = 关闭键，悬停变红）
fn win_btn_style(close: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_t: &Theme, status: button::Status| {
        let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let bg: Option<Background> = if hot {
            Some(if close { C_CLOSE_HOVER } else { C_WIN_HOVER }.into())
        } else {
            None
        };
        button::Style {
            background: bg,
            // 深色壁纸时窗口按钮文字改白（悬停红色时始终白字）
            text_color: if hot && close {
                C_WHITE
            } else {
                title_text_color()
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
            shadow: Default::default(),
        }
    }
}

/* ==================== 视图 ==================== */

/// 主题状态位：壁纸明暗 + 纯色主题下标 + 是否 Bing 壁纸。
/// 变化时惰性缓存会重建，文字/板块颜色随之刷新。
fn theme_state_bits(app: &Toolbox) -> u64 {
    let mut bits = 0u64;
    if wallpaper_top_dark() {
        bits |= 1;
    }
    if wallpaper_all_dark() {
        bits |= 1 << 1;
    }
    bits |= (app.solid_color_index as u64) << 2;
    if app.bg_bing {
        bits |= 1 << 8;
    }
    bits
}

/// 桌面快捷方式风格的工具格子：图标在上、名称在下。
/// 数据全部持有所有权，便于交给 iced::widget::lazy 缓存整棵控件树。
fn desktop_tile_owned(
    t: ToolItem,
    idx: usize,
    w: f32,
    cat_name: Option<String>,
) -> Element<'static, Msg> {
    // exists 是扫描时缓存的（ToolItem.exists），严禁在此 is_file() —— 每帧 stat 会拖死滚动
    let ToolItem {
        name,
        exists,
        icon,
        ..
    } = t;
    let icon: Element<'static, Msg> = match icon {
        Some(h) => image(h)
            .width(Length::Fixed(TILE_ICON))
            .height(Length::Fixed(TILE_ICON))
            .into(),
        None => Space::new(Length::Fixed(TILE_ICON), Length::Fixed(TILE_ICON)).into(),
    };
    let label = if exists { name } else { "未找到".to_string() };
    let mut body = column![
        icon,
        text(label)
            .size(11)
            .color(if exists { body_text_color() } else { body_faint_color() })
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(2)
    .align_x(Alignment::Center);
    if let Some(cn) = cat_name {
        body = body.push(
            text(cn)
                .size(9)
                .color(body_faint_color())
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .wrapping(text::Wrapping::None),
        );
    }
    button(
        container(body)
            .width(Length::Fixed(w))
            .height(Length::Fixed(TILE_H))
            .padding([3, 3])
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .on_press(Msg::Launch(idx))
    .style(tile_style)
    .padding(0)
    .clip(true)
    .width(Length::Fixed(w))
    .height(Length::Fixed(TILE_H))
    .into()
}

/// 分类标题行：一整行可点击的横条，左侧是折叠箭头 + 分类名 + 数量。
/// 箭头用 ▼/▲（GB2312 符号区，任何中文字体都有，不会变成方块）
fn section_header_owned(
    name: String,
    count: usize,
    folded: bool,
    ci: usize,
) -> Element<'static, Msg> {
    let arrow = text(if folded { "▲" } else { "▼" })
        .size(9)
        .color(if wallpaper_all_dark() {
            Color::from_rgb(0.760, 0.820, 0.960)
        } else {
            C_ACCENT
        })
        .width(Length::Fixed(14.0));
    button(
        row![
            arrow,
            text(name).size(12.5).color(body_text_color()),
            text(format!("{} 个", count)).size(10).color(body_faint_color()),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .on_press(Msg::ToggleCat(ci))
    .style(section_style)
    .padding([0, 2])
    .width(Length::Fill)
    .height(Length::Fixed(26.0))
    .into()
}

/* ==================== 虚拟滚动：只构建视口附近的行 ==================== */

/// 分类卡片的几何参数（必须与实际控件布局严格一致，否则滚动时会跳动）
const CONTENT_PAD_TOP: f32 = 14.0;
const CONTENT_PAD_SIDE: f32 = 12.0;
const CARD_PAD_Y: f32 = 6.0;
const CARD_PAD_X: f32 = 10.0;
const HEADER_H: f32 = 26.0;
const GRID_PAD_Y: f32 = 8.0;
const SECTION_GAP: f32 = 10.0;
/// 一行格子（含行间距）的步进高度
const TILE_PITCH: f32 = TILE_H + TILE_GAP;

/// 某个分类占几行
fn card_rows(count: usize, cols: usize) -> usize {
    let c = cols.max(1);
    if count == 0 {
        0
    } else {
        (count + c - 1) / c
    }
}

/// 分类卡片的高度（与 build 出来的控件高度保持一致）
fn card_height(folded: bool, rows: usize) -> f32 {
    if folded {
        CARD_PAD_Y * 2.0 + HEADER_H
    } else {
        let rows_h = if rows > 0 {
            rows as f32 * TILE_H + (rows as f32 - 1.0) * TILE_GAP
        } else {
            0.0
        };
        CARD_PAD_Y * 2.0 + HEADER_H + GRID_PAD_Y * 2.0 + rows_h
    }
}

/// 一个分类卡片的几何信息
struct CardGeom {
    ci: usize,
    name: String,
    count: usize,
    folded: bool,
    orphan: bool,
    top: f32,
    height: f32,
}

/// 计算与视口 [v0, v1) 相交的行范围（行首 y = grid_top + r * TILE_PITCH）
fn visible_row_range(grid_top: f32, v0: f32, v1: f32, rows: usize) -> Option<(usize, usize)> {
    if rows == 0 {
        return None;
    }
    let mut first = ((v0 - grid_top - TILE_H) / TILE_PITCH).ceil() as i32;
    let mut last = ((v1 - grid_top) / TILE_PITCH).floor() as i32;
    if first < 0 {
        first = 0;
    }
    if last > rows as i32 - 1 {
        last = rows as i32 - 1;
    }
    if last < first {
        None
    } else {
        Some((first as usize, last as usize))
    }
}

/// 只构建「视口附近」的格子行。
///
/// 之前每帧都要为全部工具创建按钮 + 图标 + 文字控件，tiny-skia 软件渲染下
/// 文字还要按矢量路径逐帧填充（几十个工具 = 几百个字形），滚动必然掉帧。
/// 现在只创建视口内（上下各留一点余量）的行，其余行用等高空占位撑住，
/// 视觉与原来完全一致，但每帧的控件数、文字数降到原来的 1/3 左右。
fn build_sections(
    snapshot: &ContentSnapshot,
    collapsed: &[usize],
    cols: usize,
    tw: f32,
    scroll_y: f32,
    view_h: f32,
) -> Element<'static, Msg> {
    /* ---------- 1) 算出每张卡片的位置与高度 ---------- */
    let mut cards: Vec<CardGeom> = Vec::new();
    let mut top = 0.0f32;
    for ci in 1..snapshot.cats.len() {
        let count = snapshot.by_cat.get(ci).map(|v| v.len()).unwrap_or(0);
        let folded = collapsed.contains(&ci);
        let rows = card_rows(count, cols);
        let height = card_height(folded, rows);
        cards.push(CardGeom {
            ci,
            name: snapshot.cats[ci].name.clone(),
            count,
            folded,
            orphan: false,
            top,
            height,
        });
        top += height + SECTION_GAP;
    }
    // 兜底：cat 下标越界的工具也别藏起来（正常扫描不会出现）
    if !snapshot.orphan.is_empty() {
        let count = snapshot.orphan.len();
        let folded = collapsed.contains(&usize::MAX);
        let rows = card_rows(count, cols);
        let height = card_height(folded, rows);
        cards.push(CardGeom {
            ci: usize::MAX,
            name: "其他".to_string(),
            count,
            folded,
            orphan: true,
            top,
            height,
        });
        top += height + SECTION_GAP;
    }
    let total_h = if cards.is_empty() { 0.0 } else { top - SECTION_GAP };

    /* ---------- 2) 视口在内容坐标系里的范围 ---------- */
    // 滚动偏移是相对整个内容盒（含上下 14px 内边距）的，这里换算到「去掉内边距」的坐标
    let v0 = scroll_y - CONTENT_PAD_TOP;
    let v1 = v0 + view_h;

    /* ---------- 3) 只构建与视口相交的卡片 ---------- */
    let mut sections = column![].spacing(0).width(Length::Fill);
    let mut cursor = 0.0f32; // 已经排到内容坐标的哪个位置
    for g in &cards {
        let bottom = g.top + g.height;
        if bottom <= v0 || g.top >= v1 {
            continue; // 完全在视口外：跳过（位置由后面的占位保持）
        }
        if g.top > cursor {
            sections = sections.push(Space::with_height(Length::Fixed(g.top - cursor)));
        }

        let items: &[(usize, ToolItem)] = if g.orphan {
            &snapshot.orphan
        } else {
            snapshot.by_cat.get(g.ci).map(|v| v.as_slice()).unwrap_or(&[])
        };

        let header_top = g.top + CARD_PAD_Y;
        let header_visible = header_top + HEADER_H > v0 && header_top < v1;

        let mut block = column![].spacing(0).width(Length::Fill);
        if header_visible {
            block = block.push(section_header_owned(
                g.name.clone(),
                g.count,
                g.folded,
                g.ci,
            ));
        } else {
            // 标题已滚出视口：用等高空占位，保持下面格子的位置不变
            block = block.push(Space::with_height(Length::Fixed(HEADER_H)));
        }
        if !g.folded {
            if g.count == 0 {
                block = block.push(
                    container(text("该分类下没有可识别的程序").size(11).color(body_faint_color()))
                        .width(Length::Fill)
                        .padding([8.0, 22.0]),
                );
            } else {
                let grid_top = g.top + CARD_PAD_Y + HEADER_H + GRID_PAD_Y;
                let grid = build_grid_visible(items, cols, tw, grid_top, v0, v1);
                block = block.push(
                    container(grid)
                        .width(Length::Fill)
                        .padding([GRID_PAD_Y, 0.0]),
                );
            }
        }
        sections = sections.push(
            container(block)
                .width(Length::Fill)
                .padding([CARD_PAD_Y, CARD_PAD_X])
                .style(glass_card_style),
        );
        cursor = bottom;
    }
    // 末尾占位：保证内容总高度不变，滚动条范围与原来完全一致
    if total_h > cursor {
        sections = sections.push(Space::with_height(Length::Fixed(total_h - cursor)));
    }

    sections.into()
}

/// 构建某个分类里「视口内」的格子行；视口外的行用等高空占位。
fn build_grid_visible(
    items: &[(usize, ToolItem)],
    cols: usize,
    tw: f32,
    grid_top: f32,
    v0: f32,
    v1: f32,
) -> Element<'static, Msg> {
    let cols = cols.max(1);
    let rows = card_rows(items.len(), cols);
    // 列宽固定为「最宽一行」的宽度：这样可见行变化时格子不会左右跳动
    let widest = items.len().min(cols).max(1);
    let col_w = widest as f32 * tw + (widest as f32 - 1.0) * TILE_GAP;
    let mut g = column![].spacing(TILE_GAP).width(Length::Fixed(col_w));

    if rows == 0 {
        return g.into();
    }

    // 可见行范围：row_top(r) = grid_top + r * TILE_PITCH
    let (first, last) = match visible_row_range(grid_top, v0, v1, rows) {
        Some(r) => r,
        None => {
            // 一行都看不到：单个占位撑住整体高度
            g = g.push(Space::with_height(Length::Fixed(
                rows as f32 * TILE_PITCH - TILE_GAP,
            )));
            return g.into();
        }
    };

    // 视口上方的行：占位（高度 = 行数 * 步进 - 行间距，间距由 column.spacing 补上）
    if first > 0 {
        g = g.push(Space::with_height(Length::Fixed(
            first as f32 * TILE_PITCH - TILE_GAP,
        )));
    }

    for r in first..=last {
        let s = r * cols;
        let e = (s + cols).min(items.len());
        let mut row = row![].spacing(TILE_GAP);
        for (idx, tool) in &items[s..e] {
            row = row.push(desktop_tile_owned(tool.clone(), *idx, tw, None));
        }
        g = g.push(row);
    }

    // 视口下方的行：占位
    let below = rows - 1 - last;
    if below > 0 {
        g = g.push(Space::with_height(Length::Fixed(
            below as f32 * TILE_PITCH - TILE_GAP,
        )));
    }

    g.into()
}

/// 右上角下拉菜单中的一行。
/// 不再使用“✓”等字形作为当前项标记：部分 PE 中文字体缺少该字形，
/// 会渲染成蓝色小方块。当前主题改用颜色文字表示，完全由应用自绘。
fn menu_item<'a>(label: &'a str, msg: Msg) -> Element<'a, Msg> {
    button(
        row![
            text(label).size(12).color(C_TEXT),
            Space::with_width(Length::Fill),
        ]
        .align_y(Alignment::Center),
    )
    .on_press(msg)
    .style(menu_item_style)
    .padding([0, 10])
    .width(Length::Fill)
    .height(Length::Fixed(34.0))
    .into()
}

/// 标题栏右侧的自绘“三”形图标：三根等长、等粗的细横线竖向排列。
fn hamburger_icon() -> Element<'static, Msg> {
    let line = || {
        container(Space::new(Length::Fixed(17.0), Length::Fixed(2.0)))
            .width(Length::Fixed(17.0))
            .height(Length::Fixed(2.0))
            .style(|_t: &Theme| container::Style {
                // 深色壁纸时三线自动变白，避免看不见
                background: Some(title_text_color().into()),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 0.0.into(),
                },
                shadow: Default::default(),
                text_color: None,
            })
    };
    column![line(), line(), line()]
        .spacing(3.0)
        .align_x(Alignment::Center)
        .width(Length::Fixed(17.0))
        .into()
}

/// 标题栏窗口按钮（最小化 / 最大化 / 关闭）
fn win_button<'a>(label: &'a str, msg: Msg, close: bool, size: f32) -> Element<'a, Msg> {
    button(
        // 不设 text 颜色，交给 button::Style 的 text_color（关闭键悬停要变白）
        container(text(label).size(size))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .on_press(msg)
    .style(win_btn_style(close))
    .padding(0)
    .width(Length::Fixed(WIN_BTN_W))
    .height(Length::Fixed(TB_H))
    .into()
}

fn view(app: &Toolbox) -> Element<'_, Msg> {
    /* ---------- 沉浸式标题栏（系统边框已关闭，这就是唯一的标题栏） ---------- */
    // 底层：整条标题栏都是拖动区。
    // ★ 用 MouseArea 而不是 Button —— Button 的 on_press 在"释放"时才触发，
    //   那时再发 WM_NCLBUTTONDOWN 已经晚了，窗口拖不动。
    let drag_layer = mouse_area(
        container(Space::new(Length::Fill, Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Msg::DragWindow);

    // 上层：标题 + 右上角“三”字菜单 + 窗口按钮（最小化 / 关闭）
    let menu_btn = button(
        container(hamburger_icon())
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .on_press(Msg::ToggleMenu)
    .style(menu_trigger_style)
    .padding(0)
    .width(Length::Fixed(38.0))
    .height(Length::Fixed(TB_H));

    let bar_content = container(
        row![
            container(text(&app.title).size(12.5).color(title_text_color()))
                .padding([0, 14])
                .center_y(Length::Fill),
            Space::with_width(Length::Fill),
            menu_btn,
            win_button("—", Msg::MinimizeWindow, false, 13.0),
            win_button("×", Msg::CloseWindow, true, 16.0),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .center_y(Length::Fill);

    let tb: Element<'_, Msg> = container(stack![drag_layer, bar_content])
        .width(Length::Fill)
        .height(Length::Fixed(TB_H))
        .into();

    /* ---------- 首页：浅绿毛玻璃分类卡片 + 可折叠分割线 ---------- */
    // 内容区直接从标题栏下方开始，不再保留顶部概览条或底部菜单栏
    let cols = tile_cols(app.win_w);
    let avail = app.win_w - CONTENT_PAD;
    let tw = ((avail - (cols - 1) as f32 * TILE_GAP) / cols as f32).max(TILE_MIN_W);

    // 惰性缓存整棵应用列表控件树：滚动时只改变 scrollable 的偏移，
    // 不再每帧重新创建几百个按钮、文字和图片控件，显著减轻 PE 软件渲染负担。
    // 偏移量化到 0.5px：小于半像素的抖动不触发重建。
    let scroll_q = (app.scroll_y * 2.0).round() as i64;
    let scroll_used = scroll_q as f32 / 2.0;
    let view_h = (app.win_h - TB_H).max(1.0);
    let content_key = ContentKey {
        revision: app.content_revision,
        win_w_bits: app.win_w.to_bits(),
        collapsed: app.collapsed.clone(),
        theme_bits: theme_state_bits(app),
        scroll_q,
        view_h_bits: view_h.to_bits(),
    };
    let snapshot = app.snapshot.clone(); // Arc 克隆：每帧只复制一个指针
    let collapsed = app.collapsed.clone();
    let cached_sections: Element<'static, Msg> = lazy(content_key, move |_| {
        build_sections(&snapshot, &collapsed, cols, tw, scroll_used, view_h)
    })
    .into();
    let sections = container(cached_sections)
        .width(Length::Fill)
        .padding([CONTENT_PAD_TOP, CONTENT_PAD_SIDE]);

    let content = scrollable(sections)
        .width(Length::Fill)
        .height(Length::Fill)
        // 记录滚动偏移：虚拟滚动靠它决定「哪些行需要创建控件」
        .on_scroll(|vp| Msg::Scrolled(vp.absolute_offset().y));

    // 顶部概览条已删：内容区直接从标题栏下方开始
    let body = content;

    // ★ 根 column 显式 Fill：不给 container 的「默认垂直居中」任何发挥空间
    let root = column![tb, body]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill);

    /* ---------- 右上角“三”字下拉菜单 ---------- */
    // 菜单覆盖在内容上方；透明遮罩负责点击空白处收起，菜单本体位于标题栏下方。
    let menu_overlay: Option<Element<'_, Msg>> = if app.menu_open {
        let panel = container(
            column![
                menu_item("纯色主题", Msg::SetSolidTheme),
                solid_color_item(app.solid_color_index),
                menu_item("bing主题", Msg::SetBingTheme),
                menu_item("下一张", Msg::NextWallpaper),
                menu_item(
                    if app.exporting { "导出中…" } else { "导出列表" },
                    Msg::ExportList,
                ),
                menu_item("打开目录", Msg::OpenRoot),
                menu_item("刷新", Msg::Rescan),
                menu_item("关于", Msg::About),
            ]
            .spacing(1),
        )
        .width(Length::Fixed(164.0))
        .padding([6.0, 6.0])
        .style(menu_panel_style);

        let backdrop = mouse_area(Space::new(Length::Fill, Length::Fill))
            .on_press(Msg::CloseMenu);
        let positioned = container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End)
            .align_y(Alignment::Start)
            // 右侧留出窗口按钮宽度，让面板与“三”字按钮对齐。
            .padding(Padding {
                top: TB_H + 4.0,
                right: 92.0,
                bottom: 0.0,
                left: 0.0,
            });

        Some(
            stack![backdrop, positioned]
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
        )
    } else {
        None
    };

    /* ---------- 背景：纯色色板 / Bing 壁纸 ---------- */
    // 纯色主题使用启动核心同一套色板；点击“切换颜色”立即切换背景。
    let pure_bg_color = solid_color(app.solid_color_index).bg;
    let solid_bg: Element<'_, Msg> = container(Space::new(Length::Fill, Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_t: &Theme| container::Style {
            background: Some(pure_bg_color.into()),
            ..Default::default()
        })
        .into();
    let bg_layer: Element<'_, Msg> = if app.bg_bing {
        match &app.wallpaper {
            Some(h) => image(h.clone())
                .content_fit(ContentFit::Cover) // 固定窗口尺寸下直接缩放铺满
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            None => solid_bg, // 壁纸未就绪（后台还在拉）：先浅绿顶着，就绪自动换
        }
    } else {
        solid_bg
    };

    /* ---------- 非模态提示（导出完成/失败） ---------- */
    // 使用普通控件而不是 MessageBoxW：模态框会阻塞 iced 的 UI 线程，
    // 造成“点击哪里都没反应”的假死。
    let notice_overlay: Option<Element<'_, Msg>> = app.notice.as_ref().map(|message| {
        let panel = container(
            column![
                text(message.as_str()).size(11).color(C_TEXT),
                Space::with_height(Length::Fixed(7.0)),
                button(text("关闭").size(11).color(C_ACCENT))
                    .on_press(Msg::DismissNotice)
                    .style(link_style)
                    .width(Length::Fixed(52.0)),
            ]
            .align_x(Alignment::Start),
        )
        .padding(Padding {
            top: 10.0,
            right: 14.0,
            bottom: 10.0,
            left: 14.0,
        })
        .width(Length::Fixed(400.0))
        .style(menu_panel_style);

        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End)
            .align_y(Alignment::End)
            .padding(Padding {
                top: 0.0,
                right: 14.0,
                bottom: 14.0,
                left: 0.0,
            })
            .into()
    });

    let mut ui_stack = stack![bg_layer, root];
    if let Some(overlay) = menu_overlay {
        ui_stack = ui_stack.push(overlay);
    }
    if let Some(overlay) = notice_overlay {
        ui_stack = ui_stack.push(overlay);
    }
    ui_stack
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/* ============================ 更新 ============================ */
fn update(app: &mut Toolbox, msg: Msg) -> Task<Msg> {
    match msg {
        Msg::Scrolled(y) => {
            // 只记录偏移量；真正的控件重建由惰性视图按新偏移完成
            app.scroll_y = y;
        }
        Msg::ToggleCat(ci) => {
            if let Some(p) = app.collapsed.iter().position(|&x| x == ci) {
                app.collapsed.remove(p);
            } else {
                app.collapsed.push(ci);
            }
        }
        Msg::WallpaperReady(h) => {
            // 壁纸真正显示时才提交明暗判定（此前一直是纯色兜底配色）；
            // 拉取失败(None)则保持纯色兜底配色，不退回灰色板块。
            if h.is_some() {
                commit_wallpaper_darkness();
            }
            app.wallpaper = h;
            // 自愈兜底：壁纸就绪约在启动 1~2s，若圆角还没套上（句柄晚到）这里补
            apply_round_rgn();
            unsafe { install_nc_guard(); }
        }
        Msg::NextWallpaper => {
            // 「下一张」会自动切回 Bing 主题，并拉取清单中的下一张壁纸。
            app.menu_open = false;
            app.bg_bing = true;
            BG_BING.store(true, std::sync::atomic::Ordering::Relaxed);
            apply_round_rgn();
            unsafe { install_nc_guard(); }
            let sc = dpi_scale();
            let tw = (app.win_w * sc).ceil().max(1.0) as u32;
            let th = (app.win_h * sc).ceil().max(1.0) as u32;
            return Task::perform(
                async move { unsafe { load_wallpaper(tw, th, true) } },
                Msg::WallpaperReady,
            );
        }
        Msg::ToggleMenu => {
            app.menu_open = !app.menu_open;
        }
        Msg::CloseMenu => {
            app.menu_open = false;
        }
        Msg::SetSolidTheme => {
            app.menu_open = false;
            app.bg_bing = false;
            BG_BING.store(false, std::sync::atomic::Ordering::Relaxed);
            set_solid_color_index(app.solid_color_index);
        }
        Msg::CycleSolidColor => {
            // 切换到下一种纯色背景；同时退出 Bing 壁纸主题。
            app.solid_color_index = (app.solid_color_index + 1) % SOLID_COLORS.len();
            app.bg_bing = false;
            app.menu_open = false;
            BG_BING.store(false, std::sync::atomic::Ordering::Relaxed);
            set_solid_color_index(app.solid_color_index);
        }
        Msg::SetBingTheme => {
            app.menu_open = false;
            app.bg_bing = true;
            BG_BING.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        Msg::Launch(ti) => {
            // ★ 卡片传进来的就是 tools 里的真实下标，直接用，不要再经过 visible() 二次映射，
            //   否则非「全部」分类下会错位（越界 → 打不开；错位 → 打开成别的工具）
            if let Some(t) = app.tools.get(ti) {
                let p = t.path.clone();
                if let Err(e) = unsafe { launch(&p) } {
                    unsafe { error_box(&e) };
                }
            }
        }
        Msg::Rescan => {
            app.menu_open = false;
            unsafe { do_rescan(app) };
        }
        Msg::OpenRoot => {
            app.menu_open = false;
            let dir = PathBuf::from(&app.root);
            // 全盘寻找 .\windows\竹影清风文件资源管理器.exe，再用它打开目录
            match find_file_manager() {
                Some(exe) => match launch_file_manager(&exe, &dir) {
                    Ok(()) => {
                        app.notice = Some(format!(
                            "已用竹影清风文件资源管理器打开：\n{}\n\n（{}）",
                            dir.display(),
                            exe.display()
                        ));
                    }
                    Err(e) => {
                        app.notice = Some(format!("打开目录失败：{}\n{}", e, dir.display()));
                    }
                },
                None => {
                    // 没找到自定义文件资源管理器 → 退回系统资源管理器，别让按钮没反应
                    match open_directory(&dir) {
                        Ok(()) => {
                            app.notice = Some(format!(
                                "未找到「{}」，已改用系统资源管理器打开：\n{}",
                                FILE_MANAGER_REL,
                                dir.display()
                            ));
                        }
                        Err(e) => {
                            app.notice = Some(format!(
                                "未找到「{}」，且系统资源管理器打开失败：\n{}\n{}",
                                FILE_MANAGER_REL,
                                e,
                                dir.display()
                            ));
                        }
                    }
                }
            }
        }
        Msg::Activated => {
            // 自愈兜底：拿到焦点再补一次圆角（防句柄晚到 / 外部因素丢 region）
            apply_round_rgn();
            unsafe { install_nc_guard(); }
            if app.last_scan.elapsed().as_millis() > 1500 {
                unsafe { do_rescan(app) };
            }
        }
        Msg::Resized(w, h) => {
            if w > 1.0 {
                app.win_w = w;
            }
            if h > 1.0 {
                app.win_h = h;
            }
            /* 兜底：万一窗口的物理尺寸还是超出了屏幕（iced 的缩放系数和系统
               DPI 不一致时会这样），这里主动缩一次，缩到屏幕里为止。
               只做一次，避免来回抖动。 */
            if !app.fitted && w > 1.0 && h > 1.0 {
                app.fitted = true;
                let (sw, sh) = screen_work();
                let sc = dpi_scale();
                let pw = w * sc;
                let ph = h * sc;
                if pw > sw - 8.0 || ph > sh - 8.0 {
                    let nw = ((sw - 8.0) / sc).min(w).max(480.0);
                    let nh = ((sh - 8.0) / sc).min(h).max(360.0);
                    app.win_w = nw;
                    return iced::window::get_latest()
                        .and_then(move |id| iced::window::resize(id, iced::Size::new(nw, nh)));
                }
            }
            // 窗口尺寸变了，圆角区域要跟着重新套一次
            apply_round_rgn();
            unsafe { install_nc_guard(); }
        }
        /* ---------- 沉浸式标题栏：拖动与窗口按钮 ---------- */
        Msg::DragWindow => unsafe {
            // 无边框窗口拖动：ReleaseCapture + WM_NCLBUTTONDOWN(HTCAPTION)
            // ★ 必须在鼠标"按下"时调用（所以拖动区用 MouseArea 而不是 Button，
            //    Button 的 on_press 是"释放"时机，那时拖动已无效）
            let hwnd = W::GetForegroundWindow();
            if !hwnd.is_null() {
                K::ReleaseCapture();                W::SendMessageW(hwnd, W::WM_NCLBUTTONDOWN, W::HTCAPTION as usize, 0);
            }
        },
        Msg::MinimizeWindow => {
            return iced::window::get_latest().and_then(|id| iced::window::minimize(id, true));
        }
        Msg::CloseWindow => {
            return iced::window::get_latest().and_then(|id| iced::window::close(id));
        }
        Msg::ExportList => {
            app.menu_open = false;
            if app.exporting {
                return Task::none(); // 已有导出任务，禁止并发写同一 JSON / icons 目录
            }
            app.exporting = true;
            app.notice = Some("正在导出应用列表，请稍候…".to_string());

            // 导出要逐个提取图标并编码 PNG，耗时较长。
            // 使用独立 std::thread 执行真正的 I/O，再通过 oneshot 把结果送回 UI；
            // UI 线程和 iced 执行器都不会被图标提取/文件写入阻塞。
            let out = PathBuf::from(&app.root).join("工具箱应用列表.json");
            let export_out = out.clone();
            let snapshot = app.clone();
            return Task::perform(
                async move {
                    let (tx, rx) = iced::futures::channel::oneshot::channel();
                    std::thread::spawn(move || {
                        let result = export_apps(&snapshot, &export_out)
                            .map(|n| (n, export_out.clone()));
                        let _ = tx.send(result);
                    });
                    match rx.await {
                        Ok(result) => result,
                        Err(_) => Err("导出任务意外中断，请重试。".to_string()),
                    }
                },
                Msg::ExportReady,
            );
        }
        Msg::ExportReady(result) => {
            app.exporting = false;
            match result {
                Ok((n, out)) => {
                    app.notice = Some(format!(
                        "已导出 {} 个应用及其图标。清单：{}（图标在同目录 icons 文件夹）",
                        n,
                        out.display()
                    ));
                }
                Err(e) => {
                    // 不再弹 MessageBoxW：模态框会卡住 UI 线程，导致整个窗口无响应。
                    app.notice = Some(format!("导出失败：{}", e));
                }
            }
        }
        Msg::DismissNotice => {
            app.notice = None;
        }
        Msg::About => {
            // 同样使用窗口内的非模态提示，避免 MessageBoxW 阻塞 UI 线程。
            app.menu_open = false;
            app.notice = Some(format!(
                "{}\n版本：{}\n{}\n\n工具目录：{}\n\n应用 {} 个 · 分类 {} 个",
                APP_TITLE,
                APP_VER,
                APP_COPY,
                app.root,
                app.tools.len(),
                app.cats.len().saturating_sub(1),
            ));
        }
    }
    Task::none()
}

/* ============================ 入口 ============================ */

/// 取主屏可用工作区（排除任务栏 / AppBar）。
/// PE 里常常没有标准任务栏，SPI_GETWORKAREA 也可能失败 → 退回整屏尺寸。
fn screen_work() -> (f32, f32) {
    /* 调试开关：ZYWTOOLBOX_SCREEN=1024x768 假装屏幕就是这个尺寸，
       用来在正常机器上复现 PE 里「小分辨率 + 高 DPI」的布局，不必真去装 PE。 */
    if let Ok(v) = std::env::var("ZYWTOOLBOX_SCREEN") {
        if let Some((a, b)) = v.split_once(['x', 'X', '*']) {
            if let (Ok(a), Ok(b)) = (a.trim().parse::<f32>(), b.trim().parse::<f32>()) {
                if a >= 320.0 && b >= 240.0 {
                    return (a, b);
                }
            }
        }
    }
    unsafe {
        let mut r = F::RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let ok = W::SystemParametersInfoW(
            W::SPI_GETWORKAREA,
            0,
            &mut r as *mut F::RECT as *mut core::ffi::c_void,
            0,
        );
        if ok != 0 && r.right > r.left && r.bottom > r.top {
            return ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        }
        let w = W::GetSystemMetrics(W::SM_CXSCREEN);
        let h = W::GetSystemMetrics(W::SM_CYSCREEN);
        (w.max(640) as f32, h.max(480) as f32)
    }
}

/// 系统 DPI 缩放系数（96 DPI = 1.0）。
/// ★ iced 的 `window::Settings.size` 是**逻辑像素**，实际窗口 = 逻辑 × 本系数。
///   PE 里若系统 DPI 不是 96（很常见），写死 1080×720 就会变成 1620×1080 之类的
///   物理尺寸，屏幕装不下 → 表现就是「工具箱只有一半，右边那一半消失」。
fn dpi_scale() -> f32 {
    unsafe {
        let dc = G::GetDC(std::ptr::null_mut());
        if dc.is_null() {
            return 1.0;
        }
        let dpi = G::GetDeviceCaps(dc, G::LOGPIXELSX as i32);
        G::ReleaseDC(std::ptr::null_mut(), dc);
        if (48..=480).contains(&dpi) {
            dpi as f32 / 96.0
        } else {
            1.0
        }
    }
}

fn main() -> iced::Result {
    unsafe {
        let _ = W::SetProcessDPIAware();
    }

    /* ★ PE 环境下分辨率常常远低于 1080×720（800×600 / 1024×768 很常见），
       而且 DPI 不一定是 96。原来把窗口写死 1080×720（逻辑），
       实际会被 DPI 系数放大，超出屏幕的部分直接看不见 —— 表现就是
       「工具箱只有一半，右边那一半消失了」。
       现在按「屏幕工作区 ÷ DPI 系数」收缩，保证物理尺寸一定装得下。 */
    let (sw, sh) = screen_work();
    let sc = dpi_scale();
    let avail_w = (sw - 16.0) / sc; // 换算成逻辑像素
    let avail_h = (sh - 16.0) / sc;
    let win_w = avail_w.min(1080.0).max(520.0);
    let win_h = avail_h.min(720.0).max(380.0);
    let min_w = win_w.min(820.0);
    let min_h = win_h.min(520.0);

    let exe = exe_path();
    let exe_dir = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let root = resolve_root(&exe_dir);
    let root_name = root
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let title = product_title(&root_name);

    let mut app = Toolbox {
        title,
        root: root.to_string_lossy().to_string(),
        cats: vec![Cat {
            name: "全部".into(),
            count: 0,
        }],
        tools: Vec::new(),
        snapshot: Arc::new(ContentSnapshot {
            cats: Vec::new(),
            by_cat: Vec::new(),
            orphan: Vec::new(),
        }),
        content_revision: 0,
        collapsed: Vec::new(),
        wallpaper: None,
        scan_ms: 0,
        note: String::new(),
        last_scan: Instant::now(),
        win_w,
        win_h,
        scroll_y: 0.0,
        fitted: false,
        bg_bing: true, // 默认 Bing 壁纸（右上角菜单可切换主题）
        menu_open: false,
        exporting: false,
        solid_color_index: 0,
        notice: None,
    };
    set_solid_color_index(app.solid_color_index);
    unsafe { do_rescan(&mut app) };

    /* 调试开关：ZYWTOOLBOX_DUMP=<文件路径> 导出扫描结果后退出 */
    if let Ok(dump) = std::env::var("ZYWTOOLBOX_DUMP") {
        let mut s = String::new();
        s.push_str(&format!("标题       : {}\n", app.title));
        s.push_str(&format!("扫描根目录 : {}\n", app.root));
        s.push_str(&format!("耗时       : {} ms\n", app.scan_ms));
        s.push_str(&format!("分类数     : {}\n", app.cats.len().saturating_sub(1)));
        s.push_str(&format!("工具总数   : {}\n\n", app.tools.len()));
        for (i, c) in app.cats.iter().enumerate() {
            s.push_str(&format!("[{}] {}  ({})\n", i, c.name, c.count));
            for t in &app.tools {
                if t.cat == i {
                    s.push_str(&format!("      {:<26} {:<30} {}\n", t.name, t.desc, t.path));
                }
            }
        }
        // 以 UTF-16LE + BOM 写出：cmd 的 type 与记事本都能正确显示中文
        let mut bytes: Vec<u8> = vec![0xFF, 0xFE];
        for u in s.encode_utf16() {
            bytes.extend_from_slice(&u.to_le_bytes());
        }
        let _ = std::fs::write(&dump, bytes);
        return Ok(());
    }

    /* 外置接口：export:<输出JSON路径> —— 一键导出应用列表（名称/路径/分类/图标）后退出
       用法：竹影清风PE工具合集.exe export:"D:\apps.json"
            竹影清风PE工具合集.exe --export="D:\apps.json"（list: 系列写法亦支持）
       输出：<输出JSON> + 同目录 icons\*.png；JSON 内另含 base64 图标，接口自包含。
       退出码：0 成功 / 4 写入失败 */
    if let Some(out) = parse_export_arg() {
        let out_path = PathBuf::from(&out);
        match export_apps(&app, &out_path) {
            Ok(n) => {
                // 可选：ZYWTOOLBOX_EXPORT_MARK=<文件> 写一个成功标记，便于脚本判定
                if let Ok(mark) = std::env::var("ZYWTOOLBOX_EXPORT_MARK") {
                    if !mark.is_empty() {
                        let _ = std::fs::write(&mark, format!("OK\t{}\t{}\n", n, out_path.display()));
                    }
                }
                // 可选：ZYWTOOLBOX_EXPORT_OPEN=1 导出后自动打开输出目录
                if std::env::var("ZYWTOOLBOX_EXPORT_OPEN")
                    .map(|v| v == "1")
                    .unwrap_or(false)
                {
                    let dir = out_path
                        .parent()
                        .filter(|p| !p.as_os_str().is_empty())
                        .unwrap_or_else(|| Path::new("."));
                    let d = wide(&dir.to_string_lossy());
                    let op = wide("open");
                    unsafe {
                        let _ = S::ShellExecuteW(
                            std::ptr::null_mut(),
                            op.as_ptr(),
                            d.as_ptr(),
                            std::ptr::null_mut(),
                            std::ptr::null_mut(),
                            W::SW_SHOWNORMAL,
                        );
                    }
                }
                return Ok(());
            }
            Err(e) => {
                // 无界面调用排错：MessageBox 在后台会话里可能不可见，允许把原因写入文件。
                if let Ok(debug) = std::env::var("ZYWTOOLBOX_EXPORT_ERROR") {
                    let _ = std::fs::write(debug, &e);
                }
                unsafe { error_box(&e) };
                std::process::exit(4);
            }
        }
    }

    /* 外置参数：run:"<工具>" —— 静默启动指定工具后退出（供 PE 快捷方式 / 脚本调用）
       用法：竹影清风PE工具合集.exe run:"EasyRCV3.exe"
            竹影清风PE工具合集.exe run:EasyRCV
            竹影清风PE工具合集.exe run:"硬件检测\AIDA64\AIDA64.EXE"   （相对开发目录）
       自检：设 ZYWTOOLBOX_DRYRUN=<文件> 则只写出匹配结果、不启动程序 */
    if let Some(q) = parse_run_arg() {
        let mut hit: Option<String> = None;

        // 1) 含路径分隔符：按「绝对路径」或「相对开发目录」直接定位
        if q.contains('\\') || q.contains('/') {
            let cand = if Path::new(&q).is_absolute() {
                PathBuf::from(&q)
            } else {
                PathBuf::from(&app.root).join(&q)
            };
            if cand.is_file() {
                hit = Some(cand.to_string_lossy().to_string());
            }
        }
        // 2) 按名字在扫描结果里查找
        if hit.is_none() {
            if let Some(i) = find_tool(&app, &q) {
                hit = Some(app.tools[i].path.clone());
            }
        }

        // 干跑：只写结果，便于脚本 / 自动化自检
        if let Ok(out) = std::env::var("ZYWTOOLBOX_DRYRUN") {
            if !out.is_empty() {
                let s = match &hit {
                    Some(p) => format!("MATCH\t{}\t{}\n", q, p),
                    None => format!("NOMATCH\t{}\n", q),
                };
                let _ = std::fs::write(&out, s);
                return Ok(());
            }
        }

        match hit {
            Some(p) => {
                if let Err(e) = unsafe { launch(&p) } {
                    unsafe { error_box(&e) };
                    std::process::exit(3);
                }
                return Ok(());
            }
            None => {
                unsafe {
                    let msg = wide(&format!(
                        "未找到工具：{}\n\n工具目录：{}\n已扫描到 {} 个工具。\n\n文件名可不带扩展名、不区分大小写；\n也可直接写相对路径，例如 run:\"硬件检测\\AIDA64\\AIDA64.EXE\"。",
                        q,
                        app.root,
                        app.tools.len()
                    ));
                    let cap = wide(APP_TITLE);
                    W::MessageBoxW(
                        std::ptr::null_mut(),
                        msg.as_ptr(),
                        cap.as_ptr(),
                        W::MB_OK | W::MB_ICONWARNING,
                    );
                }
                std::process::exit(2);
            }
        }
    }

    iced::application(|s: &Toolbox| s.title.clone(), update, view)
        .window(iced::window::Settings {
            size: iced::Size::new(win_w, win_h),
            min_size: Some(iced::Size::new(min_w, min_h)),
            decorations: false, // ★ 沉浸式标题栏：去掉系统标题栏与边框
            ..Default::default()
        })
        .theme(|_| Theme::Light)
        // ★ 性能：tiny-skia 软件渲染下 antialiasing(true) 会为每个圆角矩形/裁剪区
        //   分配 clip mask，滚动整屏重绘时每帧都走最贵路径（实测严重掉帧主因）。
        //   关掉后几何边缘无 AA（10px 圆角轻微锯齿），滚动流畅度优先。
        .antialiasing(false)
        .default_font(Font::with_name(FONT_NAME))
        .subscription(|_s: &Toolbox| {
            // 窗口重新获得焦点时（例如从工具返回）自动重扫，保证「动态更新」；
            // 同时跟踪窗口尺寸，好让卡片列数跟着窗口宽度走。
            iced::event::listen_with(|ev, _status, _id| match ev {
                iced::Event::Window(iced::window::Event::Focused) => Some(Msg::Activated),
                iced::Event::Window(iced::window::Event::Resized(sz)) => {
                    Some(Msg::Resized(sz.width, sz.height))
                }
                _ => None,
            })
        })
        .run_with(move || {
            // 后台等窗口创建后套圆角区域（SetWindowRgn，纯 GDI，PE 可用）
            spawn_round_rgn_worker();
            // 启动即后台拉 Bing 壁纸：Bing 实时 → 缓存 → 乳白兜底，全程静默不阻塞 UI。
            // 目标尺寸 = 窗口逻辑尺寸 × DPI 系数（物理像素），壁纸预缩放到 1:1 再上屏。
            let tw = (win_w * sc).ceil().max(1.0) as u32;
            let th = (win_h * sc).ceil().max(1.0) as u32;
            (
                app,
                Task::perform(
                    async move { unsafe { load_wallpaper(tw, th, false) } },
                    Msg::WallpaperReady,
                ),
            )
        })
}
