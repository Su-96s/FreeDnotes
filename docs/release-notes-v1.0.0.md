# FreeDnotes v1.0.0 发布说明

发布日期：2026-12-15

首个 1.0 正式版本：轻量、纯本地、常驻托盘的 Windows 桌面便签。

## 简体中文

### 本次更新

- 右上角新增**最小化**按钮，便签可收进任务栏。
- 新增**圆形悬浮窗**：点击悬浮窗按钮后缩成 132×132 的圆形小窗，默认置顶、可拖动；双击即可恢复原来的便签尺寸与位置。
- 文字格式栏改为**固定在便签底部**：字号、加粗、字体颜色、待办事项不再跟随选区悬浮，编辑时始终在页脚可用。
- 最小化后的便签可通过托盘“显示全部便签”或再次启动应用恢复。
- 版本号升级为 **1.0.0**。

### 功能总览

- 无边框、可拖拽缩放的桌面便签，支持多窗口与窗口置顶
- Tiptap 富文本：加粗、斜体、列表、待办清单、字号与颜色
- 自动保存（500ms 防抖）与 `Ctrl+S` 立即保存
- 每张便签独立设置颜色、圆角、阴影、透明度
- SQLite 历史数据库：保存快照、关键词搜索、颜色筛选、软删除与恢复，点击条目展开完整正文
- 常驻托盘：新建、显示全部、隐藏全部、退出；关闭窗口不退出程序
- 单实例、开机自启、窗口位置/尺寸记忆
- 简体中文 / English 界面切换

### 安装

| 包 | 说明 |
|---|---|
| `FreeDnotes_1.0.0_x64-setup.exe` | NSIS 安装包，按当前用户安装，无需管理员权限 |
| `FreeDnotes_1.0.0_x64_en-US.msi` | MSI 安装包，适合企业分发 |
| `FreeDnotes-v1.0.0-portable.zip` | 绿色版，解压后运行 `freednotes.exe` |

系统要求：Windows 10/11（x64），需要 Microsoft Edge WebView2 运行时（Win11 默认自带）。

> 安装包暂未做代码签名，Windows SmartScreen 可能提示“未知发布者”。如需继续，请选择“更多信息 → 仍要运行”。

### 数据位置

默认保存在 `%APPDATA%\com.su96s.freednotes\`：

- `notes.json`：活跃便签（原子写入，附带 `notes.backup.json` 备份）
- `archive.db`：历史数据库（SQLite）
- `settings.json`：应用设置

本次发布包不包含任何开发测试数据。首次启动会创建一张空白便签，历史库为空。

### 已知限制

- 托盘菜单目前提供“显示全部/隐藏全部”，尚未逐条列出单个便签。
- 仅支持 Windows x64。
- 不含云同步、账号体系与团队协作。

### 校验值（SHA-256）

```text
FreeDnotes_1.0.0_x64_en-US.msi  504EE27D10D0271553BE02E37C2D943FC18AFA8DB62F0D6DA6564713A36F82C7
FreeDnotes_1.0.0_x64-setup.exe  2207E4A0C811D415F7EFA0175CDA805B5F870AAC25392B4FBCFCF96822A98B3C
FreeDnotes-v1.0.0-portable.zip  EF27E4945A362367700B82147ACA4D5A537F2812558662D9AFA7D5516341C08A
```

---

## English

### What's new

- Added a **Minimize** button in the top-right corner.
- Added a **circular floating window**: the note shrinks to a 132×132 circle, stays on top and can be dragged; double-click to restore the original size and position.
- The formatting toolbar is now **docked at the bottom** of the note: font size, bold, text color and to-do controls no longer float over the selection.
- Minimized notes can be restored from the tray's "Show all notes" or by launching the app again.
- Version bumped to **1.0.0**.

### Features

- Frameless, draggable and resizable desktop notes with multi-window support and pin-on-top
- Rich text with Tiptap: bold, italic, lists, to-do items, font size and text color
- Autosave (500 ms debounce) and `Ctrl+S` for immediate saving
- Per-note color, corner radius, shadow and opacity
- SQLite history database: snapshots, keyword search, color filter, soft delete and restore; click an entry to expand the full note
- Tray-resident: new note, show all, hide all, quit; closing a note keeps the app running
- Single instance, launch at login, window position/size memory
- Simplified Chinese / English UI

### Installation

| Package | Description |
|---|---|
| `FreeDnotes_1.0.0_x64-setup.exe` | NSIS installer, per-user install, no administrator required |
| `FreeDnotes_1.0.0_x64_en-US.msi` | MSI installer for managed deployment |
| `FreeDnotes-v1.0.0-portable.zip` | Portable build, extract and run `freednotes.exe` |

Requirements: Windows 10/11 (x64) with the Microsoft Edge WebView2 runtime (included in Windows 11 by default).

> The installers are currently unsigned, so Windows SmartScreen may show an "Unknown publisher" warning. Choose "More info → Run anyway" to continue.

### Data location

Data is stored in `%APPDATA%\com.su96s.freednotes\`:

- `notes.json`: active notes (atomic writes, with `notes.backup.json` as a backup)
- `archive.db`: history database (SQLite)
- `settings.json`: app settings

This release package contains no test data. On first launch the app creates one blank note and the history is empty.

### Known limitations

- The tray menu currently offers "Show all / Hide all" and does not list individual notes yet.
- Windows x64 only.
- No cloud sync, accounts or team collaboration.

### Checksums (SHA-256)

```text
FreeDnotes_1.0.0_x64_en-US.msi  504EE27D10D0271553BE02E37C2D943FC18AFA8DB62F0D6DA6564713A36F82C7
FreeDnotes_1.0.0_x64-setup.exe  2207E4A0C811D415F7EFA0175CDA805B5F870AAC25392B4FBCFCF96822A98B3C
FreeDnotes-v1.0.0-portable.zip  EF27E4945A362367700B82147ACA4D5A537F2812558662D9AFA7D5516341C08A
```
