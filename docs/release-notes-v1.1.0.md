# FreeDnotes v1.1.0 发布说明

发布日期：2026-12-23

本次版本把数据改成便携模式，并修正了托盘的唤出行为。

## 简体中文

### 本次更新

- **便携数据目录**：便签、历史库和设置改为保存在软件所在目录的 `data` 文件夹。把整个文件夹复制到另一台电脑，双击 `freednotes.exe` 即可继续使用，不再依赖 `%APPDATA%`。
- **自动迁移旧数据**：首次运行 v1.1.0 时，如果 `data` 目录为空，会自动把旧版本留在 `%APPDATA%\com.su96s.freednotes\` 的便签、历史库和设置复制过来，只执行一次。
- **自动回退**：软件目录不可写（例如装在受保护的系统路径）时，自动回退到 `%APPDATA%\com.su96s.freednotes\`。
- **托盘唤出修正**：单击或双击托盘图标只恢复当前打开着的便签，不再把数据库里所有便签一起弹出来；没有任何打开的便签时新建一张默认便签。
- **关闭便签**：点击关闭按钮或 Alt+F4 现在会关闭当前窗口（关闭前立即保存，空便签直接删除），应用继续常驻托盘。
- **数据管理**：设置面板新增“数据存储位置”，可查看实际路径、打开数据目录和备份数据，备份保存到 `data\backups\`。
- 退出时自动把 SQLite WAL 合并回 `archive.db`，备份使用 `VACUUM INTO` 生成一致副本。

### 功能总览

- 无边框、可拖拽缩放的桌面便签，支持多窗口与窗口置顶
- Tiptap 富文本：加粗、斜体、列表、待办清单、字号与颜色
- 自动保存（500ms 防抖）与 `Ctrl+S` 立即保存
- 每张便签独立设置颜色、圆角、阴影、透明度
- SQLite 历史数据库：保存快照、关键词搜索、颜色筛选、软删除与恢复，点击条目展开完整正文
- 常驻托盘：新建、显示已打开便签、隐藏全部、退出
- 右上角最小化与圆形悬浮窗：悬浮窗默认置顶、可拖动，双击恢复原便签
- 文字格式栏固定在便签底部
- 单实例、开机自启、窗口位置/尺寸记忆
- 简体中文 / English 界面切换

### 安装

| 包 | 说明 |
|---|---|
| `FreeDnotes_1.1.0_x64-setup.exe` | NSIS 安装包，按当前用户安装，无需管理员权限 |
| `FreeDnotes_1.1.0_x64_en-US.msi` | MSI 安装包，适合企业分发 |
| `FreeDnotes-v1.1.0-portable.zip` | 绿色版，解压后运行 `freednotes.exe` |

系统要求：Windows 10/11（x64），需要 Microsoft Edge WebView2 运行时（Win11 默认自带）。

> 安装包暂未做代码签名，Windows SmartScreen 可能提示“未知发布者”。如需继续，请选择“更多信息 → 仍要运行”。

### 数据位置

```text
FreeDnotes\
├─ freednotes.exe
└─ data\
   ├─ notes.json          活跃便签（原子写入，附带 notes.backup.json）
   ├─ archive.db          历史数据库（SQLite）
   ├─ settings.json       应用设置
   └─ backups\            手动备份快照
```

从 v1.0.0 升级时，旧数据会自动迁移，无需手动复制。

### 从 v1.0.0 升级

- 先退出正在运行的旧版本（托盘右键 → 退出）。
- 绿色版：用新 `freednotes.exe` 覆盖旧文件，首次启动会自动生成 `data` 并迁移数据。
- 安装版：直接安装 v1.1.0 覆盖安装；升级前建议先在设置里备份，或复制一份 `data` 文件夹。

### 已知限制

- 仅支持 Windows x64。
- 不含云同步、账号体系与团队协作。
- 安装包暂未代码签名。

### 校验值（SHA-256）

```text
FreeDnotes_1.1.0_x64_en-US.msi  856DB4647C39A6F7E3C525F7192F84780E2E1426A9169682694C54A3AFD1C173
FreeDnotes_1.1.0_x64-setup.exe  C9433121976154CC649F258333023FA2311F9135FE0C8E9E0DD898030ED0A5F7
FreeDnotes-v1.1.0-portable.zip  511D75DC59E730FDDDDCC3177C90228CC9EDFBE5376FA35C253CD659C3397145
```

---

## English

### What's new

- **Portable data folder**: notes, history and settings now live in the `data` folder next to the app. Copy the whole folder to another PC and run `freednotes.exe` — no dependency on `%APPDATA%`.
- **Automatic migration**: on first launch of v1.1.0, if `data` is empty, existing notes, history and settings are copied once from `%APPDATA%\com.su96s.freednotes\`.
- **Automatic fallback**: if the app folder is not writable (e.g. a protected system path), the app falls back to `%APPDATA%\com.su96s.freednotes\`.
- **Tray fix**: single or double clicking the tray icon restores only the notes that are currently open instead of opening every note in the database; when none are open, a new default note is created.
- **Closing a note**: the close button or Alt+F4 now closes the window (saving immediately, deleting empty notes) while the app keeps running in the tray.
- **Data management**: Settings → Data location shows the real path and offers "Open data folder" and "Back up data" (stored in `data\backups\`).
- The SQLite WAL is merged back into `archive.db` on exit, and backups use `VACUUM INTO` for a consistent copy.

### Features

- Frameless, draggable and resizable desktop notes with multi-window support and pin-on-top
- Rich text with Tiptap: bold, italic, lists, to-do items, font size and text color
- Autosave (500 ms debounce) and `Ctrl+S` for immediate saving
- Per-note color, corner radius, shadow and opacity
- SQLite history database: snapshots, keyword search, color filter, soft delete and restore; click an entry to expand the full note
- Tray-resident: new note, show open notes, hide all, quit
- Minimize button and circular floating window: stays on top, draggable, double-click to restore
- Formatting bar docked at the bottom of the note
- Single instance, launch at login, window position/size memory
- Simplified Chinese / English UI

### Installation

| Package | Description |
|---|---|
| `FreeDnotes_1.1.0_x64-setup.exe` | NSIS installer, per-user install, no administrator required |
| `FreeDnotes_1.1.0_x64_en-US.msi` | MSI installer for managed deployment |
| `FreeDnotes-v1.1.0-portable.zip` | Portable build, extract and run `freednotes.exe` |

Requirements: Windows 10/11 (x64) with the Microsoft Edge WebView2 runtime (included in Windows 11 by default).

> The installers are currently unsigned, so Windows SmartScreen may show an "Unknown publisher" warning. Choose "More info → Run anyway" to continue.

### Data location

```text
FreeDnotes\
├─ freednotes.exe
└─ data\
   ├─ notes.json          active notes (atomic writes, with notes.backup.json)
   ├─ archive.db          history database (SQLite)
   ├─ settings.json       app settings
   └─ backups\            manual backup snapshots
```

Upgrading from v1.0.0 migrates the old data automatically.

### Upgrading from v1.0.0

- Quit the old version first (tray menu → Quit).
- Portable: replace the old `freednotes.exe`; the first launch creates `data` and migrates your notes.
- Installed build: install v1.1.0 over the old version; back up first via Settings or by copying the `data` folder.

### Known limitations

- Windows x64 only.
- No cloud sync, accounts or team collaboration.
- Installers are currently unsigned.

### Checksums (SHA-256)

```text
FreeDnotes_1.1.0_x64_en-US.msi  856DB4647C39A6F7E3C525F7192F84780E2E1426A9169682694C54A3AFD1C173
FreeDnotes_1.1.0_x64-setup.exe  C9433121976154CC649F258333023FA2311F9135FE0C8E9E0DD898030ED0A5F7
FreeDnotes-v1.1.0-portable.zip  511D75DC59E730FDDDDCC3177C90228CC9EDFBE5376FA35C253CD659C3397145
```
