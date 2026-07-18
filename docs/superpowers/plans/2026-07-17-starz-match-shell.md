# STARZ 对局页应用壳实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将现有 Tauri React 单页改为 STARZ `/match/` 风格的近期对局追踪应用壳，并把设置功能迁入“关于”弹层。

**Architecture:** 继续用单个 `App` 组件保存最小 UI 状态：关于弹层开关、页内视图和选手筛选。Rust Command 名称与数据契约不变；对局区没有数据源时只渲染同步中空状态。所有视觉规则集中在 `App.css`，不新增路由、组件库或图标依赖。

**Tech Stack:** React 19、TypeScript、Vitest、Testing Library、Tauri 2、现有 CSS。

---

## 文件结构

- 修改 `src/App.tsx`：导航、对局页壳、关于弹层和原有设置 Command 调用。
- 修改 `src/App.css`：STARZ 对齐的深色、金色、桌面最小宽度与弹层样式。
- 修改 `src/App.test.tsx`：保留现有 Command 行为测试，增加壳、切换、弹层和空状态测试。
- 不创建新文件；页面还没有真实对局数据，不应引入数据模型或组件分层。

### Task 1: 写出应用壳的失败测试

**Files:**
- Modify: `src/App.test.tsx`

- [ ] **Step 1: 增加页面壳和空状态测试**

在已有 `beforeEach` 后新增：

```tsx
test("展示 STARZ 风格的对局追踪壳和同步中空状态", async () => {
  render(<App />);

  expect(screen.getByRole("heading", { name: "近期对局追踪" })).toBeInTheDocument();
  expect(screen.getByText("REAL-TIME PROFESSIONAL FEED")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "近期对局追踪" })).toHaveAttribute("aria-pressed", "true");
  expect(await screen.findByText("正在同步服务器实时对局...")).toBeInTheDocument();
});

test("可切换对局视图和选手筛选状态", () => {
  render(<App />);

  fireEvent.click(screen.getByRole("button", { name: "选手对局查询" }));
  fireEvent.click(screen.getByRole("button", { name: "只看选手" }));

  expect(screen.getByRole("button", { name: "选手对局查询" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByRole("button", { name: "只看选手" })).toHaveAttribute("aria-pressed", "true");
});

test("关于弹层承载现有设置功能", async () => {
  render(<App />);

  fireEvent.click(screen.getByRole("button", { name: "关于" }));

  expect(screen.getByRole("dialog", { name: "关于与设置" })).toBeInTheDocument();
  expect(await screen.findByLabelText("Riot API Key")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "关闭" }));
  expect(screen.queryByRole("dialog", { name: "关于与设置" })).not.toBeInTheDocument();
});
```

- [ ] **Step 2: 运行测试确认失败**

Run: `pnpm test -- src/App.test.tsx`

Expected: FAIL，缺少“近期对局追踪”结构、`aria-pressed` 状态或“关于”弹层。

### Task 2: 最小实现应用壳和弹层

**Files:**
- Modify: `src/App.tsx`

- [ ] **Step 1: 添加 UI 状态**

在已有设置状态旁加入：

```tsx
const [isAboutOpen, setIsAboutOpen] = useState(false);
const [activeView, setActiveView] = useState<"recent" | "player">("recent");
const [professionalsOnly, setProfessionalsOnly] = useState(false);
```

- [ ] **Step 2: 用以下结构替换当前 `<main>` 内容**

```tsx
<main className="app-shell">
  <header className="topbar">
    <div className="brand"><strong>KR REPLAY ARCHIVE</strong><span>英雄联盟职业选手对局追踪系统</span></div>
    <nav aria-label="主导航">
      <button type="button" className="nav-link active">实时对局观战</button>
      <button type="button" className="nav-link">选手账号库</button>
      <button type="button" className="nav-link" onClick={() => setIsAboutOpen(true)}>关于</button>
    </nav>
    <span className="service-status">● 回放服务在线</span>
  </header>

  <section className="match-page" aria-label="近期对局追踪">
    <div className="page-heading"><div><h1>近期对局追踪</h1><p>REAL-TIME PROFESSIONAL FEED</p></div>
      <div className="match-controls">
        <div className="view-switch">
          <button type="button" aria-pressed={activeView === "recent"} onClick={() => setActiveView("recent")}>近期对局追踪</button>
          <button type="button" aria-pressed={activeView === "player"} onClick={() => setActiveView("player")}>选手对局查询</button>
        </div>
        <button type="button" className="filter-switch" aria-pressed={professionalsOnly} onClick={() => setProfessionalsOnly((value) => !value)}>{professionalsOnly ? "只看选手" : "全部玩家"}</button>
      </div>
    </div>
    <section className="match-panel"><p className="syncing">正在同步服务器实时对局...</p></section>
  </section>

  {isAboutOpen && <div className="modal-backdrop"><section className="about-modal" role="dialog" aria-modal="true" aria-label="关于与设置">
    <button type="button" className="close-button" onClick={() => setIsAboutOpen(false)} aria-label="关闭">关闭</button>
    <h2>关于 KR Replay Archive</h2><p>本地职业选手回放归档工具。</p>
    <section className="settings" aria-label="设置">{/* 保留原有 Riot API Key、下载目录、保存设置、连接检查控件与状态 */}</section>
  </section></div>}
</main>
```

将原 `settings` 内的现有输入、`保存设置` 按钮、`检查连接` 按钮以及 `aria-live` 状态原样移动到注释位置；不得改变 `invoke("get_settings")`、`invoke("save_settings", { apiKey, downloadDir })` 或 `invoke("health_check")`。

- [ ] **Step 3: 运行定向测试确认通过**

Run: `pnpm test -- src/App.test.tsx`

Expected: PASS，7 个测试通过。

- [ ] **Step 4: 提交功能结构**

```powershell
git add src/App.tsx src/App.test.tsx
git commit -m "feat: add STARZ match application shell"
```

### Task 3: 添加 STARZ 对齐样式

**Files:**
- Modify: `src/App.css`

- [ ] **Step 1: 替换现有 CSS 为深色桌面优先规则**

CSS 必须覆盖以下规则：

```css
:root { color: #f5f1df; background: #020a14; font-family: Inter, "Microsoft YaHei", sans-serif; }
body { margin: 0; min-width: 1080px; background: radial-gradient(circle at 50% 0, #0d1b36 0, #020a14 48%); }
button, input { font: inherit; }
.app-shell { min-height: 100vh; }
.topbar { display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; min-height: 64px; padding: 0 32px; border-bottom: 1px solid #26334c; background: #09142a; }
.brand { display: grid; gap: 3px; color: #d8b866; }.brand span, .page-heading p { color: #8994a7; font-size: 11px; letter-spacing: .24em; }
.topbar nav, .match-controls, .view-switch { display: flex; gap: 10px; align-items: center; }
.nav-link, .view-switch button, .filter-switch { border: 1px solid #273653; border-radius: 999px; padding: 10px 20px; color: #d7dce7; background: #111d35; cursor: pointer; }
.nav-link.active, .view-switch button[aria-pressed="true"] { color: #16120a; border-color: #d8b866; background: #d8b866; box-shadow: 0 0 0 4px #22314c; }
.service-status { justify-self: end; color: #18c992; background: #073126; border-radius: 999px; padding: 10px 18px; font-size: 13px; }
.match-page { padding: 34px 32px; }.page-heading { display: flex; justify-content: space-between; align-items: center; gap: 24px; }.page-heading h1 { margin: 0; font-size: 26px; }.page-heading p { margin: 8px 0 0; }
.match-panel { min-height: 420px; margin-top: 30px; border: 1px solid #243651; border-radius: 28px; background: linear-gradient(135deg, #0e1b33, #06101f 60%); display: grid; place-items: center; }.syncing { color: #d8b866; font-weight: 700; letter-spacing: .12em; }
.modal-backdrop { position: fixed; inset: 0; display: grid; place-items: center; background: rgb(0 0 0 / .62); }.about-modal { position: relative; width: min(520px, calc(100vw - 48px)); padding: 32px; border: 1px solid #314463; border-radius: 20px; background: #0b1528; box-shadow: 0 24px 80px rgb(0 0 0 / .55); }.close-button { position: absolute; right: 20px; top: 20px; }
.settings { display: grid; gap: 12px; margin-top: 24px; }.settings label { display: grid; gap: 6px; }.settings input { padding: 10px 12px; border: 1px solid #314463; border-radius: 8px; color: #f5f1df; background: #07101f; }.settings button, .close-button { border: 0; border-radius: 8px; padding: 10px 16px; color: #16120a; background: #d8b866; cursor: pointer; }
```

- [ ] **Step 2: 保持窄窗口横向滚动**

不要添加小于 `1080px` 的卡片重排媒体查询；`body` 的 `min-width: 1080px` 即是与源站相同的响应式边界。

- [ ] **Step 3: 运行完整前端验证**

Run: `pnpm test; pnpm build`

Expected: 测试全部通过，TypeScript 编译与 Vite 生产构建退出码为 0。

- [ ] **Step 4: 提交样式**

```powershell
git add src/App.css
git commit -m "style: match STARZ match page layout"
```

### Task 4: 视觉与运行验证

**Files:**
- Modify: `src/App.tsx`（仅在发现可见不一致时）
- Modify: `src/App.css`（仅在发现可见不一致时）

- [ ] **Step 1: 启动 Tauri 开发窗口**

Run: `pnpm tauri dev`

Expected: Vite 与 Tauri 均启动，出现 `kr-replay-archive` Windows 窗口。

- [ ] **Step 2: 手工核验关键状态**

检查顶部导航、金色“近期对局追踪”选中态、同步中空状态；打开并关闭“关于”，保存设置并检查连接。不要声称下载或真实对局功能已可用。

- [ ] **Step 3: 最终检查并提交必要修正**

Run: `git diff --check; git status --short`

Expected: 无空白错误；若 Task 4 产生修正，单独提交：

```powershell
git add src/App.tsx src/App.css
git commit -m "fix: polish STARZ match shell"
```

## 自检

- 规格中的顶部导航、页标题、切换、筛选、空状态、关于弹层与既有设置 Command 都有对应任务。
- 计划不新增数据模型、依赖、路由或虚构对局数据。
- 所有 Command 名称和 TypeScript 参数名与现有实现一致。
