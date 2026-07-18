# 选手账号库真实数据闭环设计

## 目标

将“选手账号库”从导航占位升级为可用功能：首次可从 STARZ 公开接口同步职业选手及账号，之后所有展示与筛选只读取本地 SQLite；同时支持手动添加选手和账号。

## 范围

- Rust/Tauri：初始化 `pro_players`、`player_accounts` 表；新增同步、查询、手动新增、启用切换 commands。
- STARZ 同步：仅读取 `https://starz.ymcg.cc/api/data`，按旧 Python 项目的字段规则解析并 upsert；不在页面加载时自动联网。
- React：选手账号库页面、搜索、同步按钮、手动添加表单、启用监控开关、加载/错误/空状态。
- 复用现有 SQLite 文件 `archive.db` 与当前 STARZ 深色金色视觉系统。

## 数据规则

- 同一 `display_name + region` 只保留一个职业选手。
- 同一选手允许多个 `game_name + tag_line` 账号。
- STARZ 导入记录 `source=starz-public`；手动记录 `source=manual`。
- 导入只更新 STARZ 字段和账号 PUUID，不删除本地记录，不覆盖手动记录的备注/启用状态。
- 手动添加要求选手名、游戏名、标签非空；区域默认 `KR`。

## 非目标

- 本阶段不接 Riot API 解析 PUUID。
- 不实现对局追踪、回放下载和后台定时同步。
- 不在页面初次打开时隐式请求 STARZ。
