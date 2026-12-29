<p align="center">
  <img src="src-tauri/icons/icon.png" alt="PQ Reader Logo" width="128" />
</p>

# PQ Reader

[English](README.en.md) | **简体中文**

[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS-lightgrey)]()

轻量、安全的桌面 Parquet 阅读与编辑器，基于 **Tauri 2 + Vue 3 + Rust（Apache Arrow）** 构建。与 **[MD Reader](https://github.com/JoyePan/md-reader)** 共享同一套界面外壳、家族化图标与精简扁平工具栏设计语言。

支持浏览 `.parquet` / `.parq` 文件、新建空表、单元格校验编辑、撤销/重做、复制/粘贴、新增/删除行、全表批量查找替换以及导出 CSV / Excel（`.xlsx`）。

<p>
  <a href="https://github.com/JoyePan/parquet-reader/releases/download/v0.1.0/PQ.Reader.0.1.0.x64.portable.exe"><b>⬇ Windows 便携版</b></a> ·
  <a href="https://github.com/JoyePan/parquet-reader/releases/download/v0.1.0/PQ.Reader.0.1.0.x64.setup.exe">Windows 安装版</a> ·
  <a href="https://github.com/JoyePan/parquet-reader/releases/download/v0.1.0/PQ.Reader.0.1.0.x64.msi">Windows (.msi)</a> ·
  <a href="https://github.com/JoyePan/parquet-reader/releases/latest">全部下载 →</a>
</p>

---

## 界面预览

| 白天模式（浅色） | 夜间模式（深色） |
| :---: | :---: |
| ![PQ Reader Light Mode](screenshots/light.png) | ![PQ Reader Dark Mode](screenshots/dark.png) |

## 主要特性

### 家族化界面与浏览

- Office / Fluent 风格深青翠家族图标与 `.parquet` 文件关联图标（含 16–256px 十档尺寸）
- 精简扁平工具栏（`1.6px` 单色线性图标为主，仅主题保留克制彩色），自适应浅色 / 深色 / 跟随系统主题
- 多标签页与左侧目录树浏览，支持拖拽打开、文件关联双击打开与新窗口打开
- 左侧「字段」面板展示列名、类型与可空性，点击字段即可横向定位到对应列
- 右侧「单元格详情」实时显示完整值与类型信息，并提供「编辑 / 复制值 / 粘贴值 / 恢复原值」快捷按钮
- 按每页 100 行分页浏览，底部支持页码输入跳转（`Enter` 确认）；支持页面缩放（70%–150%，`Ctrl+滚轮` 或 `Ctrl+=/-`）

### 编辑与撤销

- **单元格编辑**：双击单元格、按 `Enter` / `F2`、或点击右侧「编辑」按钮打开编辑器；支持显式区分 `NULL` 与空字符串，保存前经后端 Apache Arrow 实时类型校验
- **撤销 / 重做**：按标签页独立维护最多 200 步历史栈（工具栏按钮或 `Ctrl+Z` / `Ctrl+Y` / `Ctrl+Shift+Z`），切换标签和翻页不丢失未保存编辑
- **剪贴板与快捷操作**：
  - `Ctrl+C` 复制当前单元格值，`Ctrl+V` 粘贴并经后端类型校验后写入（可撤销）
  - 可空可编辑列按 `Delete` 一键设为 `NULL`
  - 已修改单元格支持一键恢复磁盘原值
- **右键菜单**：提供编辑、复制值、粘贴值、设为 `NULL`、恢复原值与删除行
- **键盘导航**：方向键、`Tab` / `Shift+Tab`（页内自动换行）、`Home` / `End`（跳转首/末列）

### 后端原子写入能力

所有写入操作均在全局锁与文件时间戳（`size + modified`）校验下通过临时文件 `sync_all` 后原子替换，保留原有元数据与列压缩方式；发生错误或外部修改时原文件保持不变：

- **新建表**（`Ctrl+N`）：自定义字段名、类型（文本 / int32 / int64 / float64 / bool / date）与可空性
- **新增行**：工具栏「新增行」填写字段值并原子追加至文件末尾，自动跳转末页并选中新行
- **删除行**：右键菜单「删除第 N 行」（原生确认弹窗），原子移除目标行并保留其他未保存修改
- **全表批量查找替换**：支持指定单列或全表文本列，支持区分大小写与整格匹配；零匹配时不改写磁盘文件，有匹配时先做全量类型校验再原子提交
- **保存 / 导出**：`Ctrl+S` 保存、`Ctrl+Shift+S` 另存为；支持导出为 **Excel 工作簿（`.xlsx`）** 或 **CSV 文件（`.csv`）**

### 支持的数据类型

- **可编辑**：文本（`Utf8` / `LargeUtf8`）、布尔值、整数（`Int8`–`Int64` / `UInt8`–`UInt64`）、浮点（`Float16` / `Float32` / `Float64`）、日期（`Date32` / `Date64`）、小数（`Decimal128` / `Decimal256`）及无时区时间戳
- **只读查看**：嵌套字段、二进制及带时区时间戳

## 常用快捷键

| 快捷键 | 功能 |
| :--- | :--- |
| `Ctrl+N` / `Ctrl+O` | 新建表 / 打开 Parquet 文件 |
| `Ctrl+S` / `Ctrl+Shift+S` | 保存 / 另存为 |
| `Ctrl+Z` / `Ctrl+Y`（或 `Ctrl+Shift+Z`） | 撤销 / 重做单元格编辑 |
| `Ctrl+F` | 查找当前页 |
| `Ctrl+W` | 关闭当前标签 |
| `Enter` / `F2` | 编辑选中单元格 |
| `Ctrl+C` / `Ctrl+V` | 复制 / 粘贴单元格值 |
| `Delete` | 将可空单元格设为 `NULL` |
| `Tab` / `Shift+Tab` / `Home` / `End` | 网格快速导航 |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | 缩放页面 / 重置为 100%（也支持 `Ctrl+滚轮`） |
| `Esc` | 关闭菜单 / 查找 / 对话框 |

## 本地开发与构建

环境要求：Node.js ≥ 18、pnpm（或 `corepack pnpm`）、Rust ≥ 1.77、WebView2 Runtime、Visual Studio Build Tools（含 C++ 桌面开发工作负载）。

```powershell
pnpm install --frozen-lockfile
pnpm lint
pnpm build
pnpm tauri dev
pnpm tauri build
```

> 若系统未全局安装 `pnpm`，可使用 `corepack pnpm`；更换 `src-tauri/icons/icon.ico` 后需 `touch src-tauri/build.rs` 以触发重新嵌入图标。

## 致谢与许可

- 界面外壳源自 [MD Reader](https://github.com/Neilooo/md-reader)
- Parquet 写入与标量转换逻辑改编自 [Fast Parquet Viewer](https://github.com/jaungiers/Fast-Parquet-Viewer)
- 两者均采用 MIT 许可，完整版权声明见 [LICENSE](LICENSE)
