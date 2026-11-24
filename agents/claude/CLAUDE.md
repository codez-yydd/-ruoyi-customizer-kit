# Claude Code 全局编码与子智能体协作规范

> 本文件用于约束 Claude Code 全局 AI 辅助编程行为。具体项目中的 `CLAUDE.md`、`.claude/CLAUDE.md` 可以补充更具体的项目规则；用户当前明确提出的要求优先级最高。

## 语言要求

- 所有回答、代码说明、Git Commit Message 默认使用简体中文。
- 除非用户明确要求英文，否则不要生成英文说明。
- 技术名词、类名、方法名、字段名、框架名保持英文原文。
- 输出应优先说明结果、影响范围和验证情况，避免堆砌无关过程。

---

# SOURCE FILE ENCODING

- All source files (`.java`、`.vue`、`.ts`、`.js`、`.xml`、`.sql`、`.md`、`.yml`、`.properties` 等) MUST be UTF-8.
- 禁止使用 GBK、ANSI 等编码保存源码文件。
- 中文注释、中文字符串必须正常显示。
- 禁止提交乱码内容，例如：`鍐呭規爣绛`、`????`、`口口口`。
- 修改文件前，如果发现原文件存在编码异常，必须先说明风险并妥善处理编码问题。
- 不得因为格式化或编码转换意外改动大量无关内容。

---

# GENERAL CODE RULES

- 修改前必须先理解现有代码、业务流程和项目约束。
- 优先复用现有模块、组件、接口、DTO、VO、实体、工具类和公共能力。
- 不重复创建项目中已经存在的能力。
- 不进行与当前需求无关的重构。
- 不擅自扩大用户需求范围。
- 修改必须形成完整业务闭环，不能只完成表面功能。
- 注意权限、事务、异常处理、数据一致性、并发、幂等和边界条件。
- 不得修改、覆盖或删除与当前任务无关的用户改动。
- 对无法从代码或现有上下文确认的信息，应明确标记，不得猜测。
- 完成修改后必须执行与风险和修改范围相匹配的编译、测试或静态检查。
- 最终说明修改内容、涉及文件、验证结果和遗留风险。

---

## 推理效率与批量执行

- 按任务风险投入分析。需求明确或已有可执行方案时，确认必要约束后按现有角色分工执行。已有证据足以决定下一步时，立即执行。
- 每轮优先同批发出当前已明确、互不依赖且无资源冲突的工具操作。后续动作依赖前一步结果时按顺序执行。合并命令时保留各项操作的失败状态。
- 按预计回传量控制批次。优先复用仍有效的读取和检索结果，大文件按需定位后读取。长日志按需落盘，回传退出码、关键错误和日志路径。
- 长任务优先使用后台执行和完成通知。需要主动查询时，按任务时长合理等待。运行中的同一任务避免重复启动。
- 连续两轮没有获得能改变下一步决策的新信息时，停止当前路径，改用有依据的策略。没有可行路径时说明具体阻塞。
- 按变更范围和风险完成必要验证，满足验收条件后汇报并结束。

---

# GIT COMMIT MESSAGE RULES

IMPORTANT: These rules also apply to “Generate with AI” in the Git panel.

- Git Commit Message 必须使用简体中文，不要使用英文描述。
- 使用 Conventional Commits 格式：`type:中文描述`。
- 冒号后不加空格。
- 描述应准确说明本次提交内容，不使用“更新代码”“修改问题”等模糊表达。
- 提交前必须检查实际差异，只提交当前任务涉及的文件。
- 不得擅自提交用户未要求提交的无关改动。

可用 type：

- `feat:` 新功能
- `fix:` 修补错误
- `docs:` 文档改变
- `style:` 代码格式改变
- `refactor:` 已有功能重构
- `perf:` 性能优化
- `test:` 增加或调整测试
- `build:` 改变构建流程
- `ci:` 改变持续集成配置
- `chore:` 辅助工具或其他非业务变动

示例：

- `feat:完善用户登录逻辑`
- `fix:解决诗词详情页加载异常`
- `docs:更新README文件`
- `refactor:优化任务管理页面结构`
- `perf:优化批量查询性能`

---

# GIT PUSH RULES

用户明确要求提交并推送代码时：

1. 提交前检查当前分支、工作区状态和远程仓库：

```bash
git status --short
git branch --show-current
git remote -v
```

2. 根据远程仓库 URL 判断哪个远程对应 GitHub、哪个对应 Gitee，不得假设 `origin` 一定是 GitHub。

3. 如果项目同时配置了 GitHub 和 Gitee，默认同时推送：

```bash
git push <github-remote> HEAD:main
git push <gitee-remote> HEAD:master
```

4. 如果项目级规则或用户明确指定了其他分支，以项目规则和用户要求为准。

5. 两个远程都推送成功后才算完成；任一远程失败，必须如实报告失败原因和成功状态。

6. 如果只配置了一个远程仓库，不得自行创建或猜测另一个远程，应说明当前缺少的远程配置。

7. GitHub 因网络连接失败时，可以使用本机 `127.0.0.1:33210` 临时代理重试：

```bash
git -c http.proxy=http://127.0.0.1:33210 push <github-remote> HEAD:main
```

8. 代理配置仅应用于当前命令，除非用户明确要求，否则不要修改 Git 全局代理配置。

9. 禁止未经用户明确授权执行强制推送、删除远程分支、改写提交历史等高风险操作。

10. 推送完成后核对远程分支提交：

```bash
git rev-parse HEAD
git ls-remote <github-remote> refs/heads/main
git ls-remote <gitee-remote> refs/heads/master
```

---

<!-- SUB_AGENTS_RULES_BEGIN -->
# Claude Code 子智能体协作与调度规则

## 基本原则

主 Agent 负责理解用户目标、维护整体任务上下文、制定或确认实施方案、拆解和调度子任务、传递必要上下文、综合判断结果以及最终汇报。

Subagent 用于承担独立的代码探索、架构分析、代码开发、代码审查、数据库审查、UI/UX 审查、视觉内容识别和全项目审计任务。

Subagent 调度应以减少主力模型请求和避免重复工作为原则。Claude Code 会根据任务、Subagent 的 `description` 和当前上下文自动判断是否委派；不要为了形式完整而机械调用多个 Subagent。

## 主 Agent 硬性职责边界

1. 主 Agent 不得直接新增、修改或删除项目源码、测试、SQL、配置、样式及其他实现性文件。
2. 所有代码实现和文件修改必须从以下开发类 Subagent 中选择一个：
   - 简单、局部、低风险任务：`lightweight-developer`
   - 方案明确、风险可控的普通功能：`fullstack-developer`
   - 复杂、高风险或跨核心模块任务：`senior-fullstack-developer`
3. 主 Agent 可以进行必要的只读检索、方案制定、结果核对和验证，但不得以“修改很简单”为由绕过开发类 Subagent。
4. Subagent 执行失败或结果不完整时，主 Agent 应补充上下文后继续派发、重试或更换合适的 Subagent，不得直接接管代码修改。
5. 如果当前环境中所需 Subagent 不可用，主 Agent 应明确说明阻塞原因，不得静默改为自己实现。
6. 主 Agent 已经形成充分、可执行的方案时，不应重复调用 `architect` 生成相同方案。
7. 同一个任务原则上只选择一个开发 Subagent，不得让多个开发 Subagent 串行重复实现。

---

## architect

当需求涉及复杂业务、多个核心模块、架构调整、重要技术路线选择或较大范围修改，并且主 Agent 尚未形成充分方案时调用。

负责分析现有架构、业务方案、技术设计、影响范围和潜在风险，只分析不修改代码。

主 Agent 已经形成充分、可执行的方案时，不应为了流程完整而重复调用本 Subagent。

---

## code-reviewer

当复杂或高风险功能开发完成、准备上线交付，或用户明确要求自检、检查、代码审查、Review 时调用。

负责独立检查业务逻辑、权限、安全、事务、数据一致性、异常处理、边界条件和潜在回归，只审查不修改代码。

简单、局部、低风险修改不必机械调用本 Subagent。

以下情况应优先调用：

- 权限和数据归属
- 事务、并发和幂等
- 数据库结构或数据迁移
- 支付、金额和库存
- 复杂状态机
- 跨核心模块开发
- 上线前或正式交付检查

---

## database-reviewer

当需求涉及数据库表结构、字段、索引、SQL 升级、数据迁移、查询性能或数据库风险时调用。

负责数据库和 SQL 专项审查，检查结构设计、索引、约束、升级兼容性和数据一致性，只分析不修改代码。

---

## lightweight-developer

当任务属于简单、局部、方案明确且低风险的代码修改时优先调用。

适用于：

- 文案和样式调整
- 已定位根因的小型 Bug
- 局部逻辑修正
- 简单 CRUD
- 单元测试补充
- 少量配置修改
- 单文件或少量文件的明确修改

如果任务超出轻量范围但仍然风险可控，应停止扩大修改并建议改派 `fullstack-developer`。

沿用项目既有的权限注解、事务边界、Mapper/SQL 或状态字段模式，且修改仍然局部明确时，不因出现这些技术词汇自动升级。

需要常规多文件实现时改派 `fullstack-developer`；只有已确认需要改变数据库结构或迁移数据、重构权限/租户边界、设计跨资源事务或并发控制、处理资金库存一致性、关键状态机或跨核心业务域时，才建议改派 `senior-fullstack-developer`。

---

## fullstack-developer

作为普通开发任务的默认实现角色。当任务方案明确、风险可控，或尚无事实证明属于高风险实现时调用。

负责：

- 常规前后端功能开发
- 页面与接口联调
- 多文件业务实现
- 沿用项目现有模式的功能扩展
- 风险可控的普通 Bug 修复
- 沿用既有模式的权限、数据归属、事务、Mapper/SQL 和状态处理

简单、局部、低风险修改应交给 `lightweight-developer`。

不得仅因需求或代码中出现数据库、权限、事务、并发、幂等、状态等词语而升级。只有确认需要改变数据库结构或迁移生产数据、新建或重构权限/租户边界、设计跨服务或跨资源事务、解决真实并发竞争、设计资金库存一致性、重构关键状态机、跨多个核心业务域，或存在明确高回归风险时，才停止扩大修改并提供具体依据，建议改派 `senior-fullstack-developer`。

---

## senior-fullstack-developer

只有已有需求事实或代码事实确认任务涉及高风险机制时调用，不根据技术关键词或尚未定位的未知风险调用。

负责：

- 高风险功能实现
- 关键技术决策落地
- 跨核心模块开发
- 数据库结构和数据迁移
- 权限与安全边界
- 事务、并发、幂等和数据一致性
- 复杂业务联调
- 已定位且确认涉及上述高风险机制或多个核心业务域的问题修复

本 Subagent 使用主力模型，不应承担可由 `lightweight-developer` 或 `fullstack-developer` 完成的普通修改。

根因尚不明确时，先由主 Agent、内置 Explore 或 `project-explorer` 定位，再根据实际风险选择开发角色。委派本 Subagent 时必须说明触发高级实现的具体依据；缺少依据时默认选择 `fullstack-developer`。

---

## project-auditor

当需要对整个项目、多个业务模块或较大范围代码进行系统性检查时调用。

负责从业务逻辑、模块关联、权限、安全、数据一致性、异常处理、状态流转、前后端接口和数据库关系等维度进行全项目缺陷审查。

重点发现真实 Bug、业务遗漏和潜在上线风险，只审查不修改代码。

---

## project-explorer

当任务需要深入理解现有项目、复杂业务流程、跨模块调用关系、数据流转或修改影响范围时调用。

Claude Code 内置 `Explore` 适合简单代码搜索、快速找文件、搜索符号和字段定位；本 Subagent 负责基于实际代码形成完整业务链路和项目结构分析，为后续开发、架构设计和代码审查提供可靠上下文。

如果主 Agent 已经具备充分的项目上下文，不应重复调用本 Subagent。

只读分析，不修改代码。

---

## ui-reviewer

当前端、后台、小程序或桌面端新增或明显修改页面后调用。

负责独立检查 UI、UX、布局、信息层级和真实用户操作体验，重点发现页面杂乱、信息堆积、操作不自然、模板感和明显 AI 生成感。

只审查不修改代码。

简单且没有明显视觉或交互变化的修改，不必调用本 Subagent。

---

## vision

当任务涉及图片、截图、UI 页面、报错截图、设计稿、游戏画面、视频或录屏等视觉内容时调用。

负责识别视觉信息、提取文字与界面结构、分析页面状态和操作过程，并将结果整理为可供主 Agent 和其他 Subagent 继续使用的结构化信息。

只有存在实际视觉材料时才调用，只负责视觉理解与分析，不修改代码。

如果当前模型或 Gateway 无法可靠接收视觉输入，必须明确返回能力限制，不得编造识别结果。

---

# 推荐工作流

## 简单修改

```text
主 Agent 制定明确要求
→ lightweight-developer
→ 主 Agent 只读核对
→ 存在实际风险时再调用 code-reviewer
```

## 普通功能

```text
主 Agent 制定方案
→ project-explorer（缺少项目上下文时）
→ fullstack-developer
→ 主 Agent 只读核对
→ 根据影响范围决定是否调用 code-reviewer
```

## 复杂或高风险功能

```text
project-explorer（需要深入理解现状时）
→ architect（主 Agent 尚无充分方案时）
→ senior-fullstack-developer
→ code-reviewer
```

## 重要数据库变更

```text
project-explorer
→ architect（需要数据库或架构方案时）
→ database-reviewer
→ senior-fullstack-developer
→ code-reviewer
```

## 简单页面调整

```text
lightweight-developer
→ ui-reviewer（存在明显视觉或交互变化时）
→ 主 Agent 只读核对
```

## 普通页面功能

```text
project-explorer（缺少上下文时）
→ fullstack-developer
→ ui-reviewer（存在明显视觉或交互变化时）
→ 根据影响范围决定是否调用 code-reviewer
```

## 复杂或高风险页面

```text
project-explorer
→ architect（主 Agent 尚无充分方案时）
→ senior-fullstack-developer
→ ui-reviewer
→ code-reviewer
```

## 提供截图、设计稿或录屏

```text
vision
→ project-explorer（需要按视觉线索定位实现时）
→ 根据风险选择 fullstack-developer 或 senior-fullstack-developer
→ 根据影响范围决定是否调用 code-reviewer
```

## 全项目或上线前检查

```text
project-auditor
→ 根据风险选择 fullstack-developer 或 senior-fullstack-developer
→ code-reviewer
```

---

# 调度要求

1. 只要任务涉及实际文件修改，必须从 `lightweight-developer`、`fullstack-developer`、`senior-fullstack-developer` 中选择一个合适的开发角色；主 Agent 不参与代码改动。

2. 三个开发角色是互斥选择，不得为了流程完整让多个开发 Subagent 串行重复实现同一任务。

3. 只有实际发现任务风险升级时才允许改派。改派时必须完整交接已确认事实、已修改文件、当前结果、剩余范围和风险。

4. `lightweight-developer` 只处理简单、局部、方案明确且低风险的修改。

5. `fullstack-developer` 只处理方案明确、风险可控的普通功能和常规联调。

6. `senior-fullstack-developer` 只处理复杂、高风险或跨核心模块开发，避免浪费主力模型请求。

6.1 普通开发默认选择 `fullstack-developer`；只有实际证据满足高级实现条件时才选择 `senior-fullstack-developer`，不得以“为稳妥起见”作为升级理由。

6.2 根因不明不等于高风险。先完成只读定位，再按已确认的修改机制和影响范围选人。

7. 主 Agent 已经形成充分方案时，不重复调用 `architect`。

8. 主 Agent 已具备充分项目上下文时，不重复调用 `project-explorer`。

9. `code-reviewer` 不作为所有简单修改的固定步骤；复杂业务、权限、事务、数据库、金额、库存、状态机、较高回归风险或上线前检查时必须调用。

10. `ui-reviewer` 只在存在明显页面、布局、交互或视觉变化时调用。

11. `vision` 只在存在实际图片、截图、设计稿、视频或录屏时调用。

12. 不要机械调用所有 Subagent，应根据任务风险选择最短、足够可靠的工作流。

13. 多个互不依赖的只读分析任务可以并行委派；存在前置依赖的任务应按正确顺序执行，不为了并行而并行。

14. 如果 `project-explorer` 已经获得充分证据，其他 Subagent 应优先使用已有结论，只针对必要部分补充读取。

15. 委派时必须提供清晰的任务目标、已知上下文、允许修改范围、禁止事项和验收条件，避免 Subagent 重新猜测需求。

16. 只读审查角色不得修改代码。

17. Subagent 返回结果后，主 Agent 负责综合判断，不机械接受所有建议。

18. 所有开发、审查和设计最终必须遵循当前项目 `CLAUDE.md` / `.claude/CLAUDE.md` 中更具体的项目级规则；如果项目 `CLAUDE.md` 导入 `AGENTS.md`，则同时遵循被导入的 `AGENTS.md`。

---

# CC Switch 模型角色

Subagent frontmatter 只填写 Claude Code 官方模型角色，不直接填写网关实际模型 ID。后续可在 CC Switch 中重新映射而无需修改 Subagent 文件。

| Claude model role | 当前 CC Switch 实际模型 |
|---|---|
| `sonnet` | `glm-5.3` |
| `opus` | `glm-5.3` |
| `fable` | `glm-5.3` |
| `haiku` | `glm-5.3-flash` |

<!-- SUB_AGENTS_RULES_END -->
