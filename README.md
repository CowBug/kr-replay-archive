# KR Replay Archive

Windows 桌面应用骨架：React + TypeScript 前端通过 Tauri 调用 Rust `health_check` Command。

本地设置保存在 SQLite；Riot API Key 使用当前 Windows 用户的 DPAPI 加密，读取设置时只返回“是否已配置”，不会回显 Key。

## 开发

```powershell
pnpm install
pnpm tauri dev
```

打开应用后，点击“检查连接”；首页会显示 Rust 返回的 `状态：ok`。
在设置区填写 API Key 和下载目录后点击“保存设置”；留空 API Key 会保留当前已保存的 Key。

## 验证与打包

```powershell
pnpm test
pnpm build
pnpm tauri build
```
