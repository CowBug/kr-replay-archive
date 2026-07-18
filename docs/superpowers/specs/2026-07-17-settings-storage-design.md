# 设置与本地存储设计

## 目标

为 Windows 桌面应用提供本地设置保存能力：保存 Riot API Key 与下载目录，但前端永不读取已保存的 API Key。

## 架构

- Rust 使用 `rusqlite` 管理应用数据目录内的 SQLite 数据库。
- `settings` 表保存键值；API Key 在写入前使用当前 Windows 用户的 DPAPI 加密。
- `get_settings` 只返回 `has_api_key` 和下载目录；`save_settings` 接收用户新输入的 API Key 与下载目录。
- React 设置页以密码输入框收集 API Key，页面重新打开时仅显示“已配置”状态。

## 范围

包含：

- SQLite 数据库初始化和设置表。
- Windows DPAPI 加密及解密。
- `get_settings` 与 `save_settings` Tauri Commands。
- 设置页、保存状态和自动化测试。

不包含：

- Riot API 请求、选手导入、回放下载、文件选择器、跨平台密钥库和同步功能。

## 错误处理

数据库或 DPAPI 操作失败时，Command 返回字符串错误，前端显示“保存失败”或“读取失败”。空 API Key 表示保留当前已保存的 Key。

## 安全约束

- API Key 不进入 `get_settings` 的返回值。
- SQLite 中 API Key 保存为 DPAPI 密文，不保存为明文。
- DPAPI 密文只允许当前 Windows 用户解密。

## 验收标准

- 写入 API Key 后，数据库原始值与明文不同。
- Rust 能恢复保存的 API Key 供后续 Riot 客户端使用。
- 前端重新读取设置时不显示 API Key 内容。
