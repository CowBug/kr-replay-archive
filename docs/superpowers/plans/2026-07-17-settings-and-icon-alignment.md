# 设置入口与 STARZ 图标对齐实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 用与 STARZ 相同的 Lucide 图标语言补齐首页控件，并把“关于”替换为可扩展的“设置”入口。

**Architecture:** 在 `App.tsx` 中直接导入最小图标集合，图标仅作为可访问文本按钮的装饰。保留单个模态设置面板和现有 Rust Command；只重命名设置相关文案与可访问名称，不改变数据流。

**Tech Stack:** React 19、TypeScript、lucide-react、Vitest、Tauri 2。

---

## 文件结构

- 修改 `package.json`、`pnpm-lock.yaml`：加入 `lucide-react`，其 SVG 与 STARZ 页面实际使用的 `lucide` 图标一致。
- 修改 `src/App.tsx`：引入图标并将关于入口/弹层改为设置。
- 修改 `src/App.css`：统一图标尺寸、间距和选中态颜色。
- 修改 `src/App.test.tsx`：验证设置入口与图标可访问性边界。

### Task 1: 写出设置入口的失败测试

**Files:**
- Modify: `src/App.test.tsx`

- [ ] **Step 1: 将现有关于弹层测试替换为设置入口测试**

```tsx
test("设置入口打开既有本地设置面板", async () => {
  render(<App />);

  fireEvent.click(screen.getByRole("button", { name: "设置" }));

  expect(screen.getByRole("dialog", { name: "设置" })).toBeInTheDocument();
  expect(await screen.findByLabelText("Riot API Key")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "关于" })).not.toBeInTheDocument();
});
```

- [ ] **Step 2: 写出页内图标的可访问性测试**

```tsx
test("图标不替代控件的中文可访问名称", () => {
  render(<App />);

  expect(screen.getByRole("button", { name: "实时对局观战" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "选手账号库" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "近期对局追踪" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByRole("button", { name: "选手对局查询" })).toHaveAttribute("aria-pressed", "false");
});
```

- [ ] **Step 3: 运行测试确认失败**

Run: `pnpm test -- src/App.test.tsx`

Expected: FAIL，因为当前按钮仍名为“关于”，弹层名称仍是“关于与设置”。

### Task 2: 安装并使用真实 Lucide 图标

**Files:**
- Modify: `package.json`
- Modify: `pnpm-lock.yaml`
- Modify: `src/App.tsx`

- [ ] **Step 1: 安装源站同款图标库**

Run: `pnpm add lucide-react`

Expected: `package.json` 增加 `lucide-react` 依赖，锁文件更新。

- [ ] **Step 2: 导入与使用图标**

在 `src/App.tsx` 顶部加入：

```tsx
import { Eye, Grid2X2, Settings, Swords, UserSearch, Users } from "lucide-react";
```

将导航和视图按钮的内容改为以下模式：

```tsx
<button type="button" className="nav-link active"><Eye aria-hidden="true" />实时对局观战</button>
<button type="button" className="nav-link"><Users aria-hidden="true" />选手账号库</button>
<button type="button" className="nav-link" onClick={() => setIsSettingsOpen(true)}><Settings aria-hidden="true" />设置</button>

<h1><Grid2X2 aria-hidden="true" />近期对局追踪</h1>
<button type="button" aria-pressed={activeView === "recent"} onClick={() => setActiveView("recent")}><Swords aria-hidden="true" />近期对局追踪</button>
<button type="button" aria-pressed={activeView === "player"} onClick={() => setActiveView("player")}><UserSearch aria-hidden="true" />选手对局查询</button>
```

将 `isAboutOpen` 改名为 `isSettingsOpen`，弹层 `aria-label` 改为“设置”，标题改为“设置”。原有设置表单、`get_settings`、`save_settings` 与 `health_check` 调用不改动。

- [ ] **Step 3: 运行定向测试确认通过**

Run: `pnpm test -- src/App.test.tsx`

Expected: PASS，设置入口测试、既有设置 Command 测试和视图切换测试均通过。

### Task 3: 对齐图标尺寸与验证

**Files:**
- Modify: `src/App.css`

- [ ] **Step 1: 增加图标的通用对齐规则**

```css
.nav-link,
.view-switch button,
.page-heading h1 { display: inline-flex; align-items: center; gap: 8px; }
.nav-link svg { width: 18px; height: 18px; }
.view-switch button svg { width: 14px; height: 14px; }
.page-heading h1 svg { width: 20px; height: 20px; color: #d8b866; }
```

- [ ] **Step 2: 运行完整验证**

Run: `pnpm test; pnpm build; git diff --check`

Expected: 所有测试通过、生产构建成功、无空白错误。

- [ ] **Step 3: 提交**

```powershell
git add package.json pnpm-lock.yaml src/App.tsx src/App.css src/App.test.tsx
git commit -m "feat: add settings navigation and STARZ icons"
```

## 自检

- 设置入口、弹层文案、真实图标、现有 Rust Command、测试和构建均有明确任务。
- 计划不增加假对局数据、路由、页面或 Rust 后端功能。
