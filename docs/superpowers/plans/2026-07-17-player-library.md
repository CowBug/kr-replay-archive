# 选手账号库实施计划

## 1. Rust 数据层

- 在现有 settings SQLite 连接上补齐职业选手和账号表及迁移。
- 增加 `PlayerAccountView`、`ImportSummary` 序列化类型。
- 实现 STARZ JSON 拉取、严格字段校验、事务 upsert。
- 实现查询、手动新增、启用切换 commands，并注册到 Tauri。

## 2. React 页面

- 增加选手账号库视图状态和 Rust 查询调用。
- 用 STARZ 风格卡片展示选手、战队、位置、账号和启用状态。
- 增加同步 STARZ、手动添加、搜索与错误/空状态。

## 3. 验证

- Rust 单元测试覆盖重复导入、多账号保留、无效字段跳过、手动新增。
- React 测试覆盖查询渲染、同步结果、手动添加、启用切换。
- 执行 `pnpm test`、`pnpm build`、`cargo test`，并启动一次 `tauri dev`。
