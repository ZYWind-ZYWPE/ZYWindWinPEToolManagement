# 竹影清风PE工具合集 · 外置命令行调用

竹影清风制作  FirTeam出品  ·  ZYWToolBox v2.0.0

本工具箱支持**从外部（快捷方式 / 批处理 / 脚本 / 其他程序）直接调用并启动指定工具**，
不显示工具箱界面，静默启动后立即退出。

> 若要**获取**应用列表 / 分类 / 图标（而不是启动工具），见
> [`竹影清风PE工具合集-外置导出接口.md`](./竹影清风PE工具合集-外置导出接口.md)。

---

## 一、基本用法

```
竹影清风PE工具合集.exe run:"<工具>"
```

| 写法 | 说明 |
|---|---|
| `run:"EasyRCV3.exe"` | 带引号（推荐，路径含空格时必须） |
| `run:EasyRCV3.exe` | 不带引号也可以 |
| `run:EasyRCV` | 可不带扩展名 |
| `run:"硬件检测\AIDA64\AIDA64.EXE"` | 相对开发目录的路径 |
| `run:"D:\Tools\...\AIDA64.EXE"` | 绝对路径 |

### 等价写法

以下前缀都识别（不区分大小写）：

```
run:       /run:       -run:       --run=
```

例如这四条完全等价：

```bat
竹影清风PE工具合集.exe run:"DiskGenius.exe"
竹影清风PE工具合集.exe /run:"DiskGenius.exe"
竹影清风PE工具合集.exe -run:"DiskGenius.exe"
竹影清风PE工具合集.exe --run="DiskGenius.exe"
```

---

## 二、匹配规则

按下列优先级依次尝试，**第一个命中的即被启动**（都不区分大小写）：

| 优先级 | 规则 | 例 |
|---|---|---|
| 1 | 主程序文件名**完全相等**（含扩展名） | `EasyRCV3.exe` |
| 2 | **去掉扩展名**后相等 | `EasyRCV3` |
| 3 | 工具**显示名**（文件夹名）相等 | `EaasyRC`、`CPU-Z` |
| 4 | **前缀**匹配 | `EasyRC` → `EasyRCV3.exe` |
| 5 | **包含**匹配 | `Genius` → `DiskGenius.exe` |

### 路径写法

若参数里含 `\` 或 `/`，则按路径处理（不再做上面的名字匹配）：

- **绝对路径**：`run:"D:\Tools\硬盘工具\BOOTICE.EXE"`
- **相对开发目录**：`run:"硬件检测\AIDA64\AIDA64.EXE"`

---

## 三、启动方式与权限

工具箱内部通过 `cmd /c "<路径>"` 启动目标程序（与手动在命令行里运行完全一致），
并用 `CREATE_NO_WINDOW` **隐藏 cmd 黑窗**——只会看到工具自己的窗口。

工具箱自身带有 `requireAdministrator` 清单，**首次运行时系统会请求一次管理员权限**。
提权之后，启动所有需要管理员权限的 PE 工具（DiskGenius / BOOTICE / WINHEX / GPU-Z / MSTSC 等）
都不再逐个弹 UAC，也不会启动失败。

> 若启动失败，工具箱会弹窗显示错误码。最常见的原因是未提权，
> 解决办法：右键工具箱 →「以管理员身份运行」。

---

## 四、退出码

| 退出码 | 含义 |
|---|---|
| `0` | 成功启动目标工具（或正常打开界面） |
| `2` | **未找到**指定工具（已弹窗提示） |
| `3` | 找到但**启动失败**（已弹窗提示错误码） |

方便在批处理里判断：

```bat
竹影清风PE工具合集.exe run:"DiskGenius.exe"
if errorlevel 1 (
    echo 启动 DiskGenius 失败
)
```

---

## 五、干跑自检（不真正启动）

加环境变量 `ZYWTOOLBOX_DRYRUN`，只把匹配结果写进文件、不启动程序：

```bat
set ZYWTOOLBOX_DRYRUN=D:\dry.txt
竹影清风PE工具合集.exe run:"EasyRCV3.exe"
```

输出格式（Tab 分隔）：

```
MATCH	EasyRCV3.exe	D:\竹影清风PE\Tools\备份还原\EaasyRC\EasyRCV3.exe
```

未命中时：

```
NOMATCH	不存在的东西.exe
```

用来确认"这个关键词到底会匹配到哪个工具"，排查快捷方式写错时很方便。

---

## 六、在 PE 里的典型用法

### 1. 做单个工具的快捷方式

在 PE 的 `X:\Users\Default\Desktop\` 或开始菜单里放快捷方式：

- **目标**：`X:\Tools\竹影清风PE工具合集.exe run:"DiskGenius.exe"`
- **起始位置**：`X:\Tools`

双击即直接打开 DiskGenius，不会先弹出工具箱界面。

### 2. 用 PECMD / 批处理批量挂快捷方式

```ini
LINK %Desktop%\DiskGenius,   X:\Tools\竹影清风PE工具合集.exe, run:"DiskGenius.exe"
LINK %Desktop%\CGI备份还原,   X:\Tools\竹影清风PE工具合集.exe, run:"CGI.EXE"
LINK %Desktop%\引导修复,      X:\Tools\竹影清风PE工具合集.exe, run:"BOOTICE.EXE"
LINK %Desktop%\硬件检测,      X:\Tools\竹影清风PE工具合集.exe, run:"AIDA64.EXE"
```

```bat
rem 批处理版
set TB=X:\Tools\竹影清风PE工具合集.exe
start "" %TB% run:"DiskGenius.exe"
start "" %TB% run:"CGI.EXE"
```

### 3. 从别的程序里调用

```
CreateProcess(NULL, "X:\\Tools\\竹影清风PE工具合集.exe run:\"DiskGenius.exe\"", ...)
```

> 注意：参数里的引号要保留（`run:"..."`），工具箱会自行去掉首尾引号。

---

## 七、注意

- 启动后工具箱**立即退出**，不会在任务栏留图标；被启动的工具独立运行。
- 目标程序的**工作目录自动设为其所在目录**，所以依赖同目录 DLL / 配置文件的工具也能正常运行。
- 不传 `run:` 参数时，就是正常的**打开工具箱界面**。
- 工具箱扫描的是**自身所在目录**（或 `Tools` 子目录），所以 exe 放在 `X:\Tools` 即可。
