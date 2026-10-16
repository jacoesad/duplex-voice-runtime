# 规范化 Agent 变更流程 Spec

- Change ID: `standardize-agent-spec-workflow`
- Status: `in-progress`
- Scope: Agent change workflow governance
- Created: `2026-10-16`

## Why

仓库已经具备架构、开发、测试、Provider、安全和贡献指南，但尚未定义每次功能变更从提案、审批、实现到验收的可追踪流程。缺少这一层会导致需求、任务、测试证据和提交之间难以对应。

长期指南还需要区分可复用原则与单次实现记录，避免测试库存、固定参数、内部方案和当前能力状态混入方法文档，形成重复维护的实现清单。

## Goals

- 为非平凡变更建立工具无关、可审批且可追踪的历史契约。
- 统一 change spec 的元数据、生命周期和 requirement ID。
- 将实施任务和验收证据追踪到稳定 requirement。
- 明确长期文档、单次 change、subagent 实施和主 agent 验收的职责。
- 区分架构目标、可复用方法、当前能力、实际 API 和单次实现证据的内容归属。
- 保持提交边界与最终验证结果可审查。
- 为实施中发现的变更建立 amendment 分类、重新审批和证据迁移规则。

## Non-goals

- 引入工具专用的规范格式或隐藏目录。
- 创建 ADR 系统。
- 在 completed change 数量尚少时创建归档目录。
- 改变运行时行为、公共 API 或测试语义。
- 删除有设计意义的领域术语、架构草图或工程工具示例，或另建一份重复的实现清单。

## What Changes

- 为每个非平凡变更建立独立的 `spec.md`、`tasks.md` 和 `checklist.md`，并统一 `Change ID`、`Status`、`Scope` 和 `Created` 元数据。
- 规定 `proposed`、`approved`、`in-progress`、`completed` 和 `superseded` 的状态转换条件。
- 为 requirement 分配 change 内稳定唯一的 `REQ-NNN`，批准后不重编号或复用。
- 要求每个 top-level task 和 checklist checkpoint 引用有效 requirement ID，且 checkpoint 指向真实证据。
- 明确长期文档与单次变更文档的职责边界，避免重复维护。
- 架构 spec 保留领域与 invariant、阶段目标和设计草图；指南保留可复用方法；README 承载当前能力和运行入口；代码文档承载实际 API；change 记录具体设计与验收证据。
- 从长期原则和指南中移出具体测试库存、固定运行时参数和内部实现方案，同时保留身份验证、取消边界、交付结算和关闭排序等可复用经验。
- 增加提案审批门禁：提案阶段不修改产品代码，审批后才能实施。
- 规定实施任务由 subagent 执行，主 agent 负责任务拆分、审查和验收。
- 规定按照能力边界组织提交，标题说明目的，正文仅补充无法从标题得知的原因、语义或取舍。
- 将任务完成状态、验收项和最终测试证据纳入变更闭环。
- completed change 保留在 `specs/`；只有数量增长影响维护时才另行设计按年份归档。
- 区分不改变获批契约的实现细节与 material amendment，并规定状态回退、requirement 演进、返工任务和 checkpoint 重新验收规则。

## Impact

- Affected specs: Agent 开发流程、测试流程、贡献流程、提交规范
- Affected code: `specs/<change-id>/`、`specs/README.md`、`docs/spec.md`、`docs/development.md`、`docs/testing.md`、`docs/provider-adapters.md`、`docs/README.md`、`README.md`、`CONTRIBUTING.md`
- Runtime behavior: 无直接运行时行为变化

## ADDED Requirements

### REQ-001: 单次变更文档与元数据

仓库应当为每个非平凡功能、修复或架构变更创建唯一的动词开头 kebab-case `change-id`，并在 `specs/<change-id>/` 下维护 `spec.md`、`tasks.md` 和 `checklist.md`。每个 `spec.md` 应当在标题后记录 `Change ID`、`Status`、`Scope` 和 YYYY-MM-DD 格式的 `Created`，每个 requirement 应当使用 change 内唯一且连续分配的 `REQ-NNN`。

#### Scenario: 创建新的功能变更

- **WHEN** 当前需求无法匹配一个未完成的既有 change
- **THEN** 创建新的 change 目录和三份必需文档
- **THEN** `spec.md` 描述需求与场景，`tasks.md` 描述实施顺序，`checklist.md` 描述验收证据
- **THEN** `Change ID` 与目录名一致，初始 `Status` 为 `proposed`

#### Scenario: 继续未完成的变更

- **WHEN** 当前需求与一个未完成 change 的目标一致
- **THEN** 复用该 change，而不是创建重复目录
- **THEN** 从未完成任务和验收项继续实施

#### Scenario: 分配稳定 requirement ID

- **WHEN** change 增加 requirement
- **THEN** 按出现顺序分配下一个未使用的 `REQ-NNN`
- **THEN** change 获批后不重编号，也不将已移除的 ID 复用于其他 requirement

### REQ-002: Lifecycle 与状态

Change 应当使用 `proposed`、`approved`、`in-progress`、`completed` 或 `superseded` 状态，并且只在对应转换条件成立时更新状态。

#### Scenario: 审批并开始实施

- **WHEN** `proposed` change 获得对文档范围的明确批准
- **THEN** 状态更新为 `approved`
- **WHEN** 至少一个获批任务开始实施
- **THEN** 状态更新为 `in-progress`

#### Scenario: 完成 change

- **WHEN** 所有任务和 checkpoint 均有证据、长期文档已更新且仓库检查通过
- **THEN** 状态更新为 `completed`

#### Scenario: Change 被替代

- **WHEN** 新 change 替代既有 change
- **THEN** 既有 change 更新为 `superseded`
- **THEN** 既有 spec 记录 replacement change ID

### REQ-003: 长期文档职责

仓库应当按内容职责维护项目文档：`docs/spec.md` 拥有架构、领域概念与 invariant、阶段目标、验收标准和设计草图，而非当前 API 清单；工程指南拥有可复用原则、方法和工具约定；README 拥有当前 capability 摘要和运行入口；代码文档与可编译、可运行示例说明实际 API 用法；change 文档拥有单次变更的需求、具体设计、任务、状态和验收证据。`docs/` 不应被描述为所有当前实现事实的唯一来源。

#### Scenario: 架构约束发生变化

- **WHEN** 变更修改架构、领域不变量、阶段边界或非功能要求
- **THEN** 在实施阶段更新 `docs/spec.md`
- **THEN** 领域类型、接口和仓库布局草图表达设计意图，不被当作当前 API 签名或已实现能力清单
- **THEN** change 的 `spec.md` 记录本次修改原因和影响

#### Scenario: 开发方法发生变化

- **WHEN** 变更修改开发流程、测试方法、Provider 接入规则、贡献政策或安全流程
- **THEN** 更新对应的长期拥有文档
- **THEN** 指南可以使用 Rust、Tokio、测试目录和领域术语解释方法，而不记录某次实现的测试库存或固定运行时参数
- **THEN** 其他文档仅通过链接引用，不复制完整规则

#### Scenario: 查找当前能力与实际 API

- **WHEN** 读者需要了解当前可运行能力或执行入口
- **THEN** README 提供当前状态摘要和 binary、example、测试等运行入口，并区分已实现与计划能力
- **WHEN** 读者需要使用实际公共 API
- **THEN** 查阅与代码一致的代码文档及可编译、可运行示例，而不将架构草图视为 API 参考

#### Scenario: 记录具体实现与证据

- **WHEN** 变更选择具体 API、内部状态方案、数值默认值或验收用例
- **THEN** 在对应 change 记录具体设计、数值 defaults、测试名称与数量、目标命令和执行结果
- **THEN** 长期指南只保留可复用方法和检查命令要求，实际 API 用法继续由代码文档与示例维护
- **THEN** 索引链接到各自拥有文档，不另建一份需要同步的实现清单

#### Scenario: 保留 completed change

- **WHEN** change 完成
- **THEN** 长期文档按各自职责反映稳定原则与方法，README 反映当前能力，代码文档与示例反映实际 API
- **THEN** completed change 作为历史契约保留在 `specs/`
- **THEN** change 的具体设计和验收记录不替代当前能力入口或实际 API 文档
- **THEN** 只有 completed change 数量增长影响维护时才另行考虑 `specs/archive/YYYY/`

### REQ-004: 提案审批门禁

提案阶段应当只创建或修改当前 change 的 `spec.md`、`tasks.md` 和 `checklist.md`，在明确审批前不得修改产品代码或其他项目文档。

#### Scenario: 提案等待审批

- **WHEN** 三份 change 文档已完成但尚未获得审批
- **THEN** 停止实施
- **THEN** 向用户提供三份文档进行审阅

#### Scenario: 提案获批

- **WHEN** 用户明确批准当前 change
- **THEN** 按照 `tasks.md` 的依赖顺序开始实施
- **THEN** 未获批的范围不得顺带实现

### REQ-005: Subagent 实施

获批后的代码和文档实施任务应当由具有读写能力的 subagent 执行，主 agent 应当负责范围定义、冲突协调、代码审查和最终验收。

#### Scenario: 存在独立任务

- **WHEN** 多个任务之间没有文件或行为依赖
- **THEN** 可以并行分配给不同 subagent
- **THEN** 每个 subagent 获得明确的文件边界、行为要求和验证命令

#### Scenario: 任务共享状态

- **WHEN** 任务修改同一调用链、同一工作区或有明确顺序依赖
- **THEN** 串行执行
- **THEN** 前置任务通过验证后再启动后置任务

### REQ-006: 可审查提交

实施应当按照能力边界组织小而完整的提交，避免将核心实现、测试、文档和无关清理压入一个无法解释的提交。提交标题应说明目的；正文是可选的，仅用于记录标题无法清楚表达的原因、非显然语义、约束或取舍。常规验证结果应由 MR/PR 和 CI 承载，只有对理解该提交不可缺少的人工验证才写入正文。

#### Scenario: 功能包含多个能力边界

- **WHEN** 一个 change 同时包含领域类型、运行时行为、测试和文档
- **THEN** 按照依赖顺序拆分语义提交
- **THEN** 每个提交主题描述其目的，不使用正文重复标题
- **THEN** 仅在存在标题无法表达的原因、非显然语义、约束或取舍时增加正文
- **THEN** 常规测试和检查结果记录在 MR/PR 或 CI 中

#### Scenario: 分支尚未推送

- **WHEN** 本地提交边界或提交信息不符合规范且分支尚未推送
- **THEN** 允许非交互式重写提交历史
- **THEN** 重写前后最终 tree 必须一致，并在重写后重新验证

### REQ-007: 任务与验收追踪闭环

实施过程中应当实时更新 `tasks.md`，每个 top-level task 至少引用一个有效 requirement ID。验证阶段应当逐项检查 `checklist.md`，每个 checkpoint 应当以至少一个有效 requirement ID 开头并指向真实证据。所有任务和检查项完成后才能宣布 change 完成。

#### Scenario: 审查 requirement 覆盖

- **WHEN** 审查 `tasks.md`
- **THEN** 每个 top-level task 标明其实施的 requirement ID
- **WHEN** 审查 `checklist.md`
- **THEN** 每个 checkpoint 标明其证明的 requirement ID 和实际代码、文档、测试或命令结果

#### Scenario: 完成一个实施任务

- **WHEN** subagent 完成任务且相关验证通过
- **THEN** 将对应任务标记为完成
- **THEN** 记录提交或文件证据

#### Scenario: 验收失败

- **WHEN** 任一 checklist 项未通过
- **THEN** 在 `tasks.md` 中增加修复任务
- **THEN** 由 subagent 修复后重新验证该检查项

#### Scenario: 完成整个变更

- **WHEN** 所有任务和检查项均完成
- **THEN** 运行仓库要求的格式、测试、文档测试和 lint 命令
- **THEN** 报告分支、提交、验证结果和仍未执行的远端操作
- **THEN** 保留 completed spec，不因完成而删除历史记录

## MODIFIED Requirements

### REQ-008: Agent 开发流程

Agent 功能开发应当采用“change 提案 -> 明确审批 -> 垂直切片实施 -> checklist 验收 -> 可审查提交 -> MR”的流程。

完整流程为：

1. 搜索并匹配既有 change。
2. 编写或更新 `spec.md`、`tasks.md` 和 `checklist.md`。
3. 获取明确审批。
4. 从最新 `main` 创建短期功能分支。
5. 按照“契约 -> deterministic fake -> Actor 集成 -> 失败路径 -> 真实适配器”的顺序实施。
6. 每个任务由 subagent 完成并提交，主 agent 进行独立审查。
7. 按照 checklist 验证身份、generation、交付、取消、关闭、错误和背压语义。
8. 更新受影响的长期文档。
9. 运行完整本地检查并整理提交。
10. 获得授权后再推送分支和创建 MR。

#### Scenario: 开发新的 Provider

- **WHEN** change 引入真实 LLM、ASR、TTS、检索、工具、存储或传输适配器
- **THEN** 先通过领域端口和 deterministic fake 验证契约
- **THEN** 再接入真实实现，并复用适用的契约测试

#### Scenario: 修改 Actor 行为

- **WHEN** change 修改会话状态、generation、交付或任务生命周期
- **THEN** spec 必须描述受影响的不变量
- **THEN** tasks 必须包含确定性回归测试
- **THEN** checklist 必须验证迟到结果、重复事件、取消和关闭行为

### REQ-009: 实施中变更与重新审批

实施中发现的新信息应当先按照其是否改变已批准的 scope、observable behavior、acceptance 或 compatibility 进行分类。仅调整实现细节时保持现有批准状态；material amendment 必须暂停受影响实施、重新形成可审批契约并取得明确批准。Requirement ID、既有完成记录和验收证据应当按实际变化演进，不得通过重写历史掩盖返工。

#### Scenario: 仅调整实现细节

- **WHEN** `in-progress` change 的实现细节需要调整，但不改变已批准的 scope、observable behavior、acceptance 或 compatibility
- **THEN** 只更新 `tasks.md`
- **THEN** change 保持 `in-progress`，无需重新审批

#### Scenario: 发生 material amendment

- **WHEN** `approved` 或 `in-progress` change 的 scope、observable behavior、acceptance 或 compatibility 发生变化
- **THEN** 暂停受影响的实施并更新 `spec.md`、`tasks.md` 和 `checklist.md`
- **THEN** 状态回到 `proposed`
- **THEN** 只有再次获得明确审批并依次进入 `approved`、`in-progress` 后，才能继续受影响的实施

#### Scenario: 演进 approved requirement

- **WHEN** 修改只澄清 approved requirement 的既有含义
- **THEN** 可以保留原 requirement ID
- **WHEN** 修改改变 observable contract
- **THEN** 分配下一个未使用的 `REQ-NNN`，不复用旧 ID，并记录新 requirement 替代的旧 ID

#### Scenario: Amendment 需要返工和新证据

- **WHEN** amendment 使既有实现需要返工或迁移
- **THEN** 保留已完成任务的 `[x]` 状态，并增加未完成的返工或迁移任务
- **WHEN** amendment 使既有 checklist checkpoint 的证据失效
- **THEN** 将该 checkpoint 重新打开，并只使用符合新契约的证据重新验收

#### Scenario: completed change 后续发生变化

- **WHEN** `completed` change 之后出现新的需求或契约变化
- **THEN** 不重新打开 completed change，而是创建新的 change
- **THEN** 只有新 change 实际替代旧 change 时，旧 change 才更新为 `superseded` 并记录 replacement change ID

## ADDED Requirements (Continued)

### REQ-010: 指导与实现记录隔离

长期架构原则和工程指南应当保留可复用的领域约束、方法、工具约定与验证要求，不混入特定实现的 API 选择、函数体方案、固定运行时容量、测试名称、用例数量、命令执行结果或当前功能库存。整理时不得丢失可复用的正确性与测试经验，也不得把移出的内容换成另一份重复维护的实现清单。

#### Scenario: 整理工程指南

- **WHEN** 整理测试、开发或 Provider 适配指南
- **THEN** 测试范围按目的与适用条件组织，保留测试放置、确定性控制、工具示例和验证方法
- **THEN** 移出特定测试名称、数量、固定运行时参数和当前功能状态，按 `REQ-003` 的内容归属引用
- **THEN** 不因使用 Rust、Tokio、目录约定或领域术语而删除有用的方法说明

#### Scenario: 抽象架构原则

- **WHEN** 具体 receiver、channel、函数体或固定参数混入架构原则与 invariant
- **THEN** 保留所有权、身份、可恢复结果、显式回收、有界结算和生命周期的设计要求，将具体方案留在对应 change
- **THEN** 输入与交付边界的独立生命周期仍覆盖已接纳工作的完成、派发和结算，不因抽象而遗漏
- **THEN** 仓库布局与接口段落标明设计示意，阶段目标不变成过时的即时实现任务清单

#### Scenario: 保留可复用测试经验

- **WHEN** 将某次修复的经验整理为长期测试方法
- **THEN** 保留身份各维独立验证及匹配对照、取消前后边界、幂等结算与容量释放的验证原则
- **THEN** 保留关闭响应前完成必要清理的排序证据，不以任务结束后的最终状态替代排序断言
- **THEN** 回归敏感性检查在隔离副本中进行，具体测试名称、数量、变异结果和命令证据留在对应 change

#### Scenario: 验收文档边界

- **WHEN** 完成文档职责整理
- **THEN** 检查最终内容的相对链接、章节引用和职责表述，以实际文件和章节为证据
- **THEN** 确认可复用方法与完整生命周期约束仍在，且没有重复的实现库存
- **THEN** 文档整理不修改运行时、测试或构建配置，具体设计和验收证据由对应 change 承载
