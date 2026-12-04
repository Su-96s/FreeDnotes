@echo off
rem FreeDnotes Windows 开发启动器
rem 作用：显式把 Rust 工具链加入 PATH，避免 IDE 终端继承到旧环境导致 cargo not found
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
call npm run tauri dev
