# FreeDnotes

> 一款轻量、纯本地、常驻托盘的 Windows 桌面便签应用。
> A lightweight, local-first sticky notes app for Windows.

[简体中文](#简体中文) | [English](#english)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows-blue)

---

## 简体中文

### 项目状态

v1.1.0 发布包已生成，位于 `release/` 目录（MSI、NSIS 安装包与绿色版 zip）。

设计方案见 [docs/design.md](docs/design.md)，版本说明见 [docs/release-notes-v1.1.0.md](docs/release-notes-v1.1.0.md)。

### 功能特性

- 无边框、可拖拽缩放的桌面便签，支持多窗口与窗口置顶
- Tiptap 富文本：加粗、斜体、列表、待办清单、字号与颜色
- 自动保存（500ms 防抖）与 Ctrl+S 立即保存
- 每张便签独立设置颜色、圆角、阴影、透明度
- SQLite 历史数据库：保存快照、关键词搜索、颜色筛选、软删除与恢复
- 常驻托盘：新建、显示已打开便签、隐藏全部、退出；单击/双击托盘只恢复已打开的便签，没有则新建；关闭便签窗口不退出程序
- 右上角最小化与圆形悬浮窗：悬浮窗默认置顶、可拖动，双击恢复原便签
- 文字格式栏固定在便签底部，不再跟随选区悬浮
- 单实例、开机自启、窗口位置/尺寸记忆
- 简体中文 / English 界面切换

### 安装

从 `release/` 目录选择：

- `FreeDnotes_1.1.0_x64-setup.exe`：NSIS 安装包，按当前用户安装
- `FreeDnotes_1.1.0_x64_en-US.msi`：MSI 安装包
- `FreeDnotes-v1.1.0-portable.zip`：绿色版，解压运行 `freednotes.exe`

系统要求：Windows 10/11（x64），需要 Microsoft Edge WebView2 运行时（Win11 默认自带）。

> 安装包暂未做代码签名，Windows SmartScreen 可能提示“未知发布者”。

### 数据位置

便携模式：数据保存在软件所在目录的 `data` 文件夹，复制整个文件夹到另一台电脑即可继续使用。

```text
FreeDnotes\
├─ freednotes.exe
└─ data\
   ├─ notes.json          活跃便签（原子写入，附带 notes.backup.json）
   ├─ archive.db          历史数据库（SQLite）
   ├─ settings.json       应用设置
   └─ backups\            设置面板「备份数据」生成的快照
```

- 首次运行新版时，如果 `data` 目录还是空的，会自动把旧版本留在 `%APPDATA%\com.su96s.freednotes\` 的便签、历史库和设置复制过来。
- 如果软件目录不可写（例如装在受保护的系统路径），会自动回退到 `%APPDATA%\com.su96s.freednotes\`。
- 使用安装包升级前，建议先在「设置 → 备份数据」留一份快照，或直接复制 `data` 文件夹。
- 可以在「设置 → 数据存储位置」查看实际路径、打开目录或手动备份。

### 技术栈

- [Tauri 2](https://tauri.app/)（Rust 后端，复用系统 WebView2）
- [React 19](https://react.dev/) + TypeScript
- [Vite](https://vite.dev/)
- SQLite（rusqlite，bundled）

### 开发环境

前置依赖：

- [Node.js](https://nodejs.org/) 20 及以上
- [Rust](https://www.rust-lang.org/tools/install)（stable 工具链）
- [Microsoft C++ Build Tools](https://tauri.app/start/prerequisites/)（Windows 编译必需）

### 本地运行

```bash
npm install
npm run tauri dev
```

### 打包

```bash
npm run tauri build
```

Windows 产物位于 `src-tauri/target/release/bundle/`（安装包 `.msi` / `.exe`，免安装版为 `src-tauri/target/release/freednotes.exe`）。

本次 v1.1.0 的发布产物已整理到 `release/`：

- `FreeDnotes_1.1.0_x64_en-US.msi`
- `FreeDnotes_1.1.0_x64-setup.exe`
- `FreeDnotes-v1.1.0-portable.zip`

若构建时访问 GitHub 超时，可先设置 `TAURI_BUNDLER_TOOLS_GITHUB_MIRROR` 环境变量（例如 `https://ghfast.top`），或在 `NSIS_PATH` 指向本地 NSIS 目录后重试。

### 许可证

[MIT](LICENSE) © 2026 Su-96s

---

## English

### Status

v1.1.0 release artifacts are available in `release/` (MSI, NSIS installer and portable zip).

See [docs/design.md](docs/design.md) for the design notes and [docs/release-notes-v1.1.0.md](docs/release-notes-v1.1.0.md) for release notes.

### Features

- Frameless, draggable and resizable desktop notes with multi-window support and pin-on-top
- Rich text with Tiptap: bold, italic, lists, to-do items, font size and text color
- Autosave (500 ms debounce) and `Ctrl+S` for immediate saving
- Per-note color, corner radius, shadow and opacity
- SQLite history database: snapshots, keyword search, color filter, soft delete and restore
- Tray-resident: new note, show open notes, hide all, quit; single/double-clicking the tray restores only open notes, or creates a new note when none are open; closing a note keeps the app running
- Minimize button and circular floating window: stays on top, draggable, double-click to restore
- Formatting bar docked at the bottom of the note instead of floating over the text
- Single instance, launch at login, window position/size memory
- Simplified Chinese / English UI

### Installation

Choose one of the following from `release/`:

- `FreeDnotes_1.1.0_x64-setup.exe`: NSIS installer, installs per user
- `FreeDnotes_1.1.0_x64_en-US.msi`: MSI installer
- `FreeDnotes-v1.1.0-portable.zip`: portable build, run `freednotes.exe` after extracting

Requirements: Windows 10/11 (x64) with the Microsoft Edge WebView2 runtime (included in Windows 11 by default).

> The installers are currently unsigned, so Windows SmartScreen may show an "Unknown publisher" warning.

### Data location

Portable first: data lives in the `data` folder next to the executable. Copy the whole folder to another PC and keep working.

```text
FreeDnotes\
├─ freednotes.exe
└─ data\
   ├─ notes.json          active notes (atomic writes, with notes.backup.json)
   ├─ archive.db          history database (SQLite)
   ├─ settings.json       app settings
   └─ backups\            snapshots created by "Back up data"
```

- On first launch, if `data` is still empty, existing notes, history and settings are copied from `%APPDATA%\com.su96s.freednotes\`.
- If the app folder is not writable (e.g. installed in a protected system path), the app falls back to `%APPDATA%\com.su96s.freednotes\`.
- Before upgrading an installed build, use Settings → Back up data or copy the `data` folder first.
- Settings → Data location shows the actual path and offers "Open data folder" and "Back up data".

### Tech stack

- [Tauri 2](https://tauri.app/) (Rust backend, reusing the system WebView2)
- [React 19](https://react.dev/) + TypeScript
- [Vite](https://vite.dev/)
- SQLite (rusqlite, bundled)

### Development

Prerequisites:

- [Node.js](https://nodejs.org/) 20+
- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- [Microsoft C++ Build Tools](https://tauri.app/start/prerequisites/) (required on Windows)

```bash
npm install
npm run tauri dev
```

### Build

```bash
npm run tauri build
```

Windows artifacts are written to `src-tauri/target/release/bundle/` (`.msi` / `.exe` installers), and the standalone executable is `src-tauri/target/release/freednotes.exe`.

If GitHub downloads time out during bundling, set `TAURI_BUNDLER_TOOLS_GITHUB_MIRROR` (e.g. `https://ghfast.top`) or point `NSIS_PATH` to a local NSIS installation and retry.

### License

[MIT](LICENSE) © 2026 Su-96s
