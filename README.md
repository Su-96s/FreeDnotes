# FreeDnotes

> 一款轻量、纯本地、常驻托盘的 Windows 桌面便签应用。
> A lightweight, local-first sticky notes app for Windows.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows-blue)

## 项目状态

v0.1.0 发布包已生成，位于 `release/` 目录（MSI、NSIS 安装包与绿色版 zip）。

设计方案见 [docs/design.md](docs/design.md)，版本说明见 [docs/release-notes-v0.1.0.md](docs/release-notes-v0.1.0.md)。

## 功能特性

- 无边框、可拖拽缩放的桌面便签，支持多窗口与窗口置顶
- Tiptap 富文本：加粗、斜体、列表、待办清单、字号与颜色
- 自动保存（500ms 防抖）与 Ctrl+S 立即保存
- 每张便签独立设置颜色、圆角、阴影、透明度
- SQLite 历史数据库：保存快照、关键词搜索、颜色筛选、软删除与恢复
- 常驻托盘：新建、显示全部、隐藏全部、退出；关闭窗口不退出程序
- 单实例、开机自启、窗口位置/尺寸记忆
- 简体中文 / English 界面切换

## 数据位置

默认保存在 `%APPDATA%\com.su96s.freednotes\`：

- `notes.json`：活跃便签（原子写入，附带 `notes.backup.json` 备份）
- `archive.db`：历史数据库（SQLite）
- `settings.json`：应用设置

## 技术栈

- [Tauri 2](https://tauri.app/)（Rust 后端，复用系统 WebView2）
- [React 19](https://react.dev/) + TypeScript
- [Vite](https://vite.dev/)

## 开发环境

前置依赖：

- [Node.js](https://nodejs.org/) 20 及以上
- [Rust](https://www.rust-lang.org/tools/install)（stable 工具链）
- [Microsoft C++ Build Tools](https://tauri.app/start/prerequisites/)（Windows 编译必需）

## 本地运行

```bash
npm install
npm run tauri dev
```

## 打包

```bash
npm run tauri build
```

Windows 产物位于 `src-tauri/target/release/bundle/`（安装包 `.msi` / `.exe`，免安装版为 `src-tauri/target/release/freednotes.exe`）。

本次 v0.1.0 的发布产物已整理到 `release/`：

- `FreeDnotes_0.1.0_x64_en-US.msi`
- `FreeDnotes_0.1.0_x64-setup.exe`
- `FreeDnotes-v0.1.0-portable.zip`

若构建时访问 GitHub 超时，可先设置 `TAURI_BUNDLER_TOOLS_GITHUB_MIRROR` 环境变量（例如 `https://ghfast.top`），或在 `NSIS_PATH` 指向本地 NSIS 目录后重试。

## 许可证

[MIT](LICENSE) © 2026 Su-96s
