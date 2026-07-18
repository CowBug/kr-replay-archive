# Design QA：STARZ `/match/` 应用壳

## 对比对象

- Source visual truth：`https://starz.ymcg.cc/match/`，in-app Browser 于 2026-07-17 捕获的 1280×720 首次加载状态。
- Implementation：`http://127.0.0.1:1420/`，in-app Browser 于 2026-07-17 捕获的 1280×720 首次加载状态。
- State：近期对局追踪已选中、全部玩家、无本地对局数据；“关于”弹层已单独打开并核验其设置控件。
- Primary interactions tested：页内视图切换、选手筛选切换、打开/关闭“关于”弹层；本地浏览器控制台无 warning 或 error。

## 全局与焦点对比

全局对比使用同一个 1280×720 视口：深蓝黑背景、80px 顶栏、居中顶栏导航、金色选中态、绿色服务状态与加载状态的层级一致。

焦点区域为顶部导航和加载态：初次对比发现本地标题横向起点过靠左且加载区被有边框的容器占据；修正后本地采用与源站相同的宽留白、无边框加载区域、金色圆环与加载文本。源站会在请求完成后自动显示真实对局卡片；本项目尚未实现数据源，按已批准范围保留加载态。

## 必检维度

- Fonts and typography：均为粗体中文标题、小号大字距英文副标题和金色强调；本地使用系统字体回退，未复制源站字体文件。
- Spacing and layout rhythm：顶栏、标题与控件的桌面间距已对齐；窄窗口继续采用最小宽度与横向滚动。
- Colors and visual tokens：深蓝黑底色、深蓝胶囊控件、金色选中态、绿色状态标记均已映射到 CSS。
- Image quality and asset fidelity：未复制 STARZ 商标、图标、选手头像或真实对局图片；本地使用自己的纯文字品牌，这是产品身份的有意差异，不是资产替代。
- Copy and content：页面结构使用 STARZ 的中文导航和对局追踪文案；应用名、关于说明和数据内容保持本地产品身份，且不使用虚构对局记录。

## Findings

- [P1, fixed] 加载区容器与源站首次加载状态不一致。
  - Evidence：首次本地截图显示大圆角边框面板；源站首次加载状态只有空背景与圆环。
  - Fix：移除加载态容器边框和渐变，增加金色圆环，并调整高度与对齐。
- [P2, accepted scope] 源站完成同步后显示真实对局数据，本项目没有数据卡片。
  - Evidence：源站后续截图显示对局列表；本地持续显示同步中。
  - Reason：当前规格明确不迁移 Riot、SQLite、下载或 STARZ 远程数据，也禁止假数据。
- [P3, intentional] 本地品牌不是 STARZ 商标。
  - Reason：本项目保留 `KR REPLAY ARCHIVE` 自身身份，不复制第三方商标与素材。

## Comparison history

1. 初次比对：发现加载区边框/布局差异（P1）。
2. 修正：调整顶栏与内容留白，移除加载边框，添加圆环加载态。
3. 复核：加载态与顶部视觉层级无可操作 P0/P1/P2 差异；剩余内容差异均为已批准的功能范围或品牌边界。

## Implementation checklist

- [x] 对齐顶栏、导航、标题、页内切换和筛选开关。
- [x] 对齐首次加载的圆环与空状态。
- [x] 验证关于弹层中的设置与连接检查入口。
- [x] 验证浏览器控制台无 warning/error。

## Follow-up polish

- 真实对局数据 Command 完成后，再以源站数据卡片为目标进行下一轮独立视觉复刻。

## 2026-07-17 设置与图标复核

- Source visual truth：`https://starz.ymcg.cc/match/`，其 DOM 显示导航与页内视图使用 Lucide SVG（`Eye`、`Users`、`Info`、`Swords`、`Users`）。
- Implementation：`http://127.0.0.1:1420/`，1280×720 本地浏览器截图。
- State：加载态与打开的设置面板均已捕获；控制台无 warning/error。

**Findings**
- [P1, fixed] 顶部第三项仍为“关于”，且导航与页内视图缺少图标。
  - Fix：使用同款 `lucide-react`，补齐眼睛、双人、齿轮、九宫格、交叉武器和用户搜索图标；“关于”改为“设置”。
- [P3, intentional] STARZ 源站使用信息图标与“关于”，本地产品按用户要求改为齿轮与“设置”。

**Implementation Checklist**
- [x] 设置入口打开既有本地配置面板。
- [x] 顶部、标题与两项视图切换显示实际 SVG 图标。
- [x] 中文按钮名称和弹层可访问名称保持可读。

final result: passed

final result: passed
