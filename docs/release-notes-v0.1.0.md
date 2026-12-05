# FreeDnotes v0.1.0 发布说明

发布日期：2026-12-05

首个可用版本：轻量、纯本地、常驻托盘的 Windows 桌面便签。

## 功能亮点

- **便签**：无边框圆角窗口，可拖动、缩放、置顶；关闭后隐藏到托盘，不退出程序。
- **编辑**：富文本编辑器，支持加粗、斜体、列表、待办勾选、字号与文字颜色。
- **自动保存**：停止输入 500ms 后自动落盘，`Ctrl+S` 可立即保存；写入采用临时文件 + 重命名，断电不损坏。
- **外观**：每张便签独立设置颜色、圆角、阴影与透明度，互不影响。
- **历史数据库**：保存时自动归档快照（SQLite），支持关键词搜索、按颜色筛选、包含已删除、批量删除/恢复，点击条目可展开完整正文。
- **托盘与启动**：托盘菜单新建/显示全部/隐藏全部/退出；单实例运行；支持开机自启。
- **界面语言**：简体中文 / English，设置中切换后即时生效。
- **数据本地化**：不联网、无账号，数据只保存在 `%APPDATA%\com.su96s.freednotes\`。

## 安装方式

| 包 | 说明 |
|---|---|
| `FreeDnotes_0.1.0_x64-setup.exe` | NSIS 安装包，按当前用户安装，无需管理员权限 |
| `FreeDnotes_0.1.0_x64_en-US.msi` | MSI 安装包，适合企业分发 |
| `FreeDnotes-v0.1.0-portable.zip` | 绿色版，解压后运行 `freednotes.exe` |

系统要求：Windows 10/11（x64），需要系统自带的 Microsoft Edge WebView2 运行时（Win11 默认自带）。

> 安装包暂未做代码签名，Windows SmartScreen 可能提示“未知发布者”。如需继续，请选择“更多信息 → 仍要运行”。

## 校验值（SHA-256）

```
FreeDnotes_0.1.0_x64_en-US.msi  3DF7957AFB6F9A0C3882364608C0E938A32A0FE84CD3FF07BB8A9AD0DCA0B5D1
FreeDnotes_0.1.0_x64-setup.exe  B3569E50C7A72D5B96B1CCFAE8947556BF94D99B9DFF70981D9B5ED9AEA7052C
FreeDnotes-v0.1.0-portable.zip  AA37DE2B2438B03F6E444B7255748BA5F7483C37710EB4E48779691EC6BD1716
```

## 升级与卸载

- 升级：直接安装新版本覆盖即可，`%APPDATA%\com.su96s.freednotes\` 中的数据会保留。
- 卸载：通过“设置 → 应用”卸载；用户数据不会自动删除，如需彻底清理请手动删除上述数据目录。

## 已知限制

- 托盘菜单目前提供“显示全部/隐藏全部”，尚未逐条列出单个便签。
- 仅支持 Windows x64。
- 不含云同步、账号体系与团队协作。

## 反馈

问题与建议请提交到 [GitHub Issues](https://github.com/Su-96s/FreeDnotes/issues)。
