# 竹影清风PE工具合集 · 外置导出接口（应用列表 / 分类 / 图标）

竹影清风制作  FirTeam出品  ·  ZYWToolBox v2.0.0

给外部程序、脚本、易语言界面、PECMD 等提供**一键获取工具箱全部应用数据**的能力：
一次调用拿到 **名称、路径、分类、图标**，输出结构化 JSON + 独立 PNG 图标文件。

与已有的 `run:`（启动指定工具）接口互相独立，可以同时使用。

---

## 一、最快上手

### 方式 A：界面一键（点按钮）

打开工具箱 → 点底栏 **「导出列表」** → 弹出成功提示并自动打开目录。

产出（就在工具目录下）：

```
X:\Tools\
├── 工具箱应用列表.json      ← 全部数据
└── icons\
    ├── 000_记事本.png
    ├── 001_.regedit.png
    └── ...                   ← 每个应用一个 48×48 PNG
```

### 方式 B：命令行外置接口（给脚本 / 别的程序调）

```bat
竹影清风PE工具合集.exe export:"D:\apps.json"
```

不显示任何界面，扫描 + 导出完成后立即退出。产出 `D:\apps.json` 和 `D:\icons\*.png`。

---

## 二、参数写法

| 写法 | 说明 |
|---|---|
| `export:"D:\apps.json"` | 标准写法（推荐，路径含空格必须加引号） |
| `export:D:\apps.json` | 不带引号也可以（路径无空格时） |
| `/export:"D:\apps.json"` | 等价前缀 |
| `-export:"D:\apps.json"` | 等价前缀 |
| `--export="D:\apps.json"` | 等价前缀 |
| `list:"D:\apps.json"` | `list:` 系列同样识别（`/list:` `-list:` `--list=`） |

前缀不区分大小写，工具箱会自行去掉首尾成对引号。

---

## 三、输出 JSON 结构

UTF-8 编码（无 BOM），`schema` 字段固定为 `zytoolbox.apps.v1`，便于外部做版本兼容。

```json
{
  "schema": "zytoolbox.apps.v1",
  "title": "竹影清风PE工具合集",
  "root": "D:\\竹影清风PE\\Tools",
  "version": "v2.0.0",
  "app_count": 44,
  "categories": [
    { "index": 0, "name": "全部",     "count": 44 },
    { "index": 1, "name": "备份还原", "count": 5 },
    { "index": 2, "name": "硬件检测", "count": 10 }
  ],
  "apps": [
    {
      "name": "记事本",
      "path": "D:\\竹影清风PE\\Tools\\系统工具\\记事本\\notepad.exe",
      "category": "系统工具",
      "category_index": 1,
      "desc": "notepad.exe",
      "icon": "icons/000_记事本.png",
      "icon_base64": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUg..."
    }
  ]
}
```

### 顶层字段

| 字段 | 类型 | 说明 |
|---|---|---|
| `schema` | string | 固定 `zytoolbox.apps.v1` |
| `title` | string | 工具箱标题（随根目录名自适应） |
| `root` | string | 本次扫描的根目录 |
| `version` | string | 工具箱版本，如 `v2.0.0` |
| `app_count` | number | 应用总数，等于 `apps` 数组长度 |
| `categories` | array | 分类列表，见下 |
| `apps` | array | 应用列表，见下 |

### `categories[]` 分类项

| 字段 | 类型 | 说明 |
|---|---|---|
| `index` | number | 分类下标 |
| `name` | string | 分类名（`全部` 是虚拟分类，非真实目录） |
| `count` | number | 该分类下的应用数 |

### `apps[]` 应用项

| 字段 | 类型 | 说明 |
|---|---|---|
| `name` | string | 应用显示名（工具文件夹名 / 文件名） |
| `path` | string | **主程序真实路径**（已自动挑选好 exe，可直接启动） |
| `category` | string | 分类名 |
| `category_index` | number | 分类下标，对应 `categories[].index` |
| `desc` | string | 主程序文件名（含扩展名） |
| `icon` | string\|null | 图标 PNG 的**相对路径**（相对 JSON 所在目录），如 `icons/000_记事本.png`；提取失败为 `null` |
| `icon_base64` | string\|null | 同一图标的 **data URI**（`data:image/png;base64,...`），供不读外部文件的场景直接内嵌使用 |

> 图标提取用的是与界面完全相同的 GDI 逻辑（`PrivateExtractIconsW` → 回退 `SHGetFileInfoW`），
> 48×48、**带透明通道**（真 alpha：现代 32bpp 图标原样保留，旧式图标用 AND 掩码重建），
> 再编码成标准 PNG。导出结果与界面上看到的图标一致。

---

## 四、外部程序怎么取图标

两条路任选，字段指向的是**同一张图**：

1. **读文件**：`icon` 是相对 JSON 所在目录的路径（分隔符统一为 `/`），拼上 JSON 目录后读取 PNG 文件。
2. **读内嵌**：`icon_base64` 去掉 `data:image/png;base64,` 前缀后做 base64 解码，直接得到 PNG 字节，无需访问磁盘文件。适合把数据打包传输、或做内存渲染的场景。

文件名里的 `\ / : * ? " < > |` 等 Windows 非法字符已自动替换为 `_`，并加上三位序号前缀防止重名。

### PowerShell 示例

```powershell
$data = Get-Content -Raw -Encoding UTF8 D:\apps.json | ConvertFrom-Json
$data.categories | Format-Table index, name, count
$data.apps | Select-Object name, path, category, icon | Format-Table -AutoSize

# 取第一个应用的图标字节（内嵌方式）
$b64 = ($data.apps[0].icon_base64 -split ',', 2)[1]
[IO.File]::WriteAllBytes('D:\icon.png', [Convert]::FromBase64String($b64))
```

### Python 示例

```python
import json, base64
from pathlib import Path

data = json.loads(Path(r'D:\apps.json').read_text(encoding='utf-8'))
for app in data['apps']:
    print(app['category'], app['name'], app['path'])
    # 方式一：读独立 PNG 文件
    png_path = Path(r'D:\apps.json').parent / app['icon']
    # 方式二：从 data URI 解出字节
    png_bytes = base64.b64decode(app['icon_base64'].split(',', 1)[1])
```

### 批处理示例

```bat
set TB=X:\Tools\竹影清风PE工具合集.exe
%TB% export:"X:\Tools\apps.json"
if errorlevel 1 (
    echo 导出失败
) else (
    echo 导出成功：X:\Tools\apps.json
)
```

> 易语言等环境：读文件 → 按 UTF-8 解码 → JSON 解析 → 遍历 `apps` 取 `name/path/category`；
> 图标用 `icon` 路径读文件，或把 `icon_base64` 前缀去掉后 base64 解码成字节集写文件。

---

## 五、环境变量与退出码

| 环境变量 | 作用 |
|---|---|
| `ZYWPECORE_TOOLS` | 指定要扫描的工具目录（已有能力，导出同样生效） |
| `ZYWTOOLBOX_EXPORT_MARK=<文件>` | 导出成功后写一行 `OK\t<应用数>\t<输出路径>` 到该文件，便于脚本判定 |
| `ZYWTOOLBOX_EXPORT_OPEN=1` | 导出成功后自动打开输出目录（仅命令行方式，默认不打开） |
| `ZYWTOOLBOX_EXPORT_ERROR=<文件>` | 可选：导出失败时把具体错误写入指定文件，便于无界面调用排错 |

| 退出码 | 含义 |
|---|---|
| `0` | 导出成功 |
| `4` | 写入失败（会弹窗显示具体原因：目录无权限 / 路径非法等） |

> 本程序是 Windows GUI 子系统程序，**没有控制台输出**，一切结果都落在 JSON 文件、标记文件和退出码上。

---

## 六、注意

- 导出前会执行一次**与界面完全相同的完整扫描**，所以导出结果和界面显示的工具、分类、图标一一对应。
- 图标目录名固定为 `icons`，与 JSON 输出在同一层；**只覆盖同名文件，不会删除整个目录**，重复导出是安全的。
- 若某个程序的图标提取失败（极少数无图标的 bat/cmd），该应用 `icon` 和 `icon_base64` 为 `null`，不影响其余字段。
- 独立 PNG 是可选产物；若当前环境禁止创建或写入 PNG，`icon` 为 `null`，但 `icon_base64` 仍保留完整图标，不会因此中断整份清单导出。
- 工具合集自身不会出现在列表里；名为 `不参与竹影清风工具箱的软件` 的目录也不会参与。
- `path` 是**主程序的真实路径**，可直接拿去启动；`desc` 只是它的文件名，别拿错。
