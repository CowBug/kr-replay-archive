# Tauri React 项目骨架设计

## 目标

创建一个可在 Windows 启动的桌面应用骨架：React + TypeScript 首页调用一条 Rust Tauri Command。

## 架构

- React + TypeScript 负责首页、按钮和状态文本。
- Rust 提供名为 `health_check` 的 Tauri Command，返回字符串 `ok`。
- 用户点击“检查连接”按钮时，页面调用 `invoke("health_check")`。

## 范围

包含：

- Tauri 2、Rust、React、TypeScript 和 Vite 项目配置。
- 首页展示应用名称、检查连接按钮和结果区域。
- `health_check` 的 Rust 单元测试，以及构建和启动验证。

不包含：

- Riot API、API Key、SQLite、回放下载、自动轮询、Python 和第三方数据访问。

## 错误处理

如果 Command 调用失败，页面显示简短错误信息。本版本的 Command 不依赖网络、文件或数据库。

## 验收标准

- `pnpm tauri dev` 能打开桌面窗口。
- 点击按钮后显示 `ok`。
- Rust 单元测试和前端生产构建均通过。
