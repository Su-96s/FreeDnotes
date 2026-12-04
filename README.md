# FreeDnotes

> 一款轻量、纯本地、常驻托盘的 Windows 桌面便签应用。
> A lightweight, local-first sticky notes app for Windows.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows-blue)

## 项目状态

早期开发中，当前为项目骨架（v0.1.0），功能设计进行中。

设计方案见 [docs/design.md](docs/design.md)。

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

## 许可证

[MIT](LICENSE) © 2026 Su-96s
