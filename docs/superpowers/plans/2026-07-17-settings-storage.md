# 设置与本地存储实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在 Tauri 应用中通过 SQLite 与 Windows DPAPI 安全保存 Riot API Key 和下载目录。

**Architecture:** Rust 的 `settings` 模块负责 SQLite 与 DPAPI；Tauri Commands 只向 React 返回 `has_api_key` 和下载目录。React 只提交新 Key，绝不读取已保存的 Key。

**Tech Stack:** Rust、Tauri 2、rusqlite、windows、React、TypeScript、Vitest。

---

### Task 1: 添加依赖与定义设置模型

**Files:**
- Modify: `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`

- [ ] **Step 1: 添加数据库与 Windows API 依赖**

在 `Cargo.toml` 添加 `rusqlite`（`bundled` feature）与 `windows`（DPAPI、Foundation、Memory features）。

- [ ] **Step 2: 写失败的设置存储测试**

测试向临时数据库保存 `secret-key`，断言数据库原始值不等于明文、读取结果能恢复明文。

- [ ] **Step 3: 确认测试失败**

运行：`cargo test --manifest-path src-tauri/Cargo.toml settings`

预期：因设置存储模块不存在而失败。

### Task 2: 实现 SQLite 与 DPAPI 存储

**Files:**
- Create: `src-tauri/src/settings.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: 实现数据库与 DPAPI 最小接口**

提供 `SettingsStore::open`、`get`、`save`；创建 `settings(key TEXT PRIMARY KEY, value TEXT NOT NULL)`。只对 `api_key` 调用 `CryptProtectData` / `CryptUnprotectData`，以 Base64 保存密文。

- [ ] **Step 2: 运行 Rust 存储测试**

运行：`cargo test --manifest-path src-tauri/Cargo.toml settings`

预期：测试通过。

### Task 3: 暴露安全的 Tauri Commands

**Files:**
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: 写失败的 Command 测试**

测试 `SettingsView` 仅包含 `has_api_key` 与 `download_dir`，不包含 API Key 字段。

- [ ] **Step 2: 实现并注册 Commands**

新增 `get_settings` 与 `save_settings`；空 API Key 保留旧值。数据库路径使用 Tauri 应用本地数据目录下的 `archive.db`。

- [ ] **Step 3: 运行 Rust 全量测试**

运行：`cargo test --manifest-path src-tauri/Cargo.toml`

预期：全部通过。

### Task 4: 实现 React 设置页并验证

**Files:**
- Modify: `src/App.tsx`, `src/App.css`, `src/App.test.tsx`

- [ ] **Step 1: 写失败的前端测试**

测试加载设置后仅展示“API Key 已配置”，不渲染返回对象中的密钥字段；保存时调用 `save_settings`。

- [ ] **Step 2: 实现最小设置界面**

首页加入 API Key 密码输入框、下载目录输入框、保存按钮和状态文本。挂载时调用 `get_settings`，保存时调用 `save_settings`。

- [ ] **Step 3: 运行前端与生产构建验证**

运行：`pnpm test; pnpm build`

预期：全部通过。

### Task 5: 全链路验证与说明

**Files:**
- Modify: `README.md`

- [ ] **Step 1: 更新设置说明**

说明 API Key 使用 Windows DPAPI 加密保存在本地 SQLite，且不会显示回前端。

- [ ] **Step 2: 运行全部验证**

运行：`pnpm test; pnpm build; cargo test --manifest-path src-tauri/Cargo.toml; pnpm tauri dev`

预期：自动测试和构建通过；桌面窗口能启动并保存设置。
