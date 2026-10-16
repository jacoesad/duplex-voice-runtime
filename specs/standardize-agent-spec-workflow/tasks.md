# 任务列表

- [x] 任务 1：在长期开发指南中落地规范驱动流程。 `[REQ-002, REQ-004, REQ-005, REQ-006, REQ-008]`
  - [x] 在 `docs/development.md` 增加 change 发现、提案、审批、实施和完成流程。
  - [x] 明确提案阶段只修改三份 change 文档，实施阶段使用 subagent。
  - [x] 增加按能力边界拆分提交和未推送历史重写规则。
  - [x] 明确提交正文可选，常规验证由 MR/PR 和 CI 承载。

- [x] 任务 2：在测试指南中落地 checklist 验收方法。 `[REQ-007, REQ-008]`
  - [x] 在 `docs/testing.md` 增加从 requirement scenario 到测试证据的映射方法。
  - [x] 明确 Actor 变更需要验证身份、generation、交付、取消、关闭、错误和背压。
  - [x] 明确验收失败时向 `tasks.md` 追加修复任务并重新验证。

- [x] 任务 3：更新文档导航和贡献入口。 `[REQ-003, REQ-004, REQ-008]`
  - [x] 在 `docs/README.md` 标明长期文档与 `specs/<change-id>/` 的职责边界。
  - [x] 在 `CONTRIBUTING.md` 增加非平凡变更必须先建立或复用 change 的要求。
  - [x] 保持 `README.md` 简洁，明确当前能力和运行入口随对应功能 change 更新，指南只提供方法。

- [ ] 任务 4：验证文档变更。 `[REQ-006, REQ-007, REQ-008]`
  - [ ] 检查所有新增相对链接和锚点。
  - [ ] 确认没有内部仓库、本机绝对路径、凭据或未实现能力声明。
  - [ ] 运行 `git diff --check`、格式、all-targets 和严格 Clippy；无 library target 的工作流快照将 doctest 标记为不适用。
  - [ ] 按照能力边界整理提交，并删除重复标题或常规验证类正文。

- [x] 任务 5：统一 change schema、lifecycle 和 requirement 追踪。 `[REQ-001, REQ-002, REQ-003, REQ-007]`
  - [x] 在 `specs/README.md` 定义元数据模板、核心结构与按适用性添加的可选章节。
  - [x] 定义五种 lifecycle 状态及其转换条件。
  - [x] 为当前 workflow change 分配稳定连续的 requirement ID。
  - [x] 要求后续 change 从 proposal 起采用统一 metadata、requirement ID 和引用规则。
  - [x] 为 top-level task 和 checklist checkpoint 增加有效 requirement 引用。
  - [x] 明确 completed change 保留在 `specs/`，归档策略延后到记录数量增长后。

- [x] 任务 6：补全实施中 amendment 治理流程。 `[REQ-009]`
  - [x] 区分不改变获批契约的实现细节调整与 material amendment，并明确各自允许修改的 change 文件。
  - [x] 规定 material amendment 暂停受影响实施、状态回到 `proposed`，重新审批后再按 `approved` -> `in-progress` 继续。
  - [x] 规定纯澄清可保留 requirement ID，observable contract 改变时新增连续 ID、保留旧 ID 并记录 replacement。
  - [x] 保留既有已完成任务，使用新增返工或迁移任务表达后续工作。
  - [x] 重新打开证据失效的 checkpoint，并以 amendment 后的新证据验收。
  - [x] 明确 completed change 不重新打开，后续变化创建新 change，只有实际被替代时才标记为 `superseded`。

- [x] 任务 7：统一长期文档职责并隔离指导与实现记录。 `[REQ-003, REQ-010]`
  - [x] 在 `docs/README.md`、`specs/README.md` 和本 spec 中明确架构目标、复用方法、当前能力、实际 API 与 change 证据的归属，不将 `docs/` 表述为所有当前实现事实的唯一来源。
  - [x] `docs/spec.md` 保留领域与 invariant、阶段目标和设计草图，移出固定参数和内部方案；保留独立边界下已接纳工作的完成、派发、结算与有界回收要求。
  - [x] `docs/testing.md`、`docs/development.md` 和 `docs/provider-adapters.md` 按目的与适用条件保留方法、工具和领域术语，不重复维护具体测试库存、固定运行时容量或当前功能状态。
  - [x] 保留身份逐维独立验证、取消边界、幂等交付与容量释放、关闭响应前清理的排序证据，以及隔离副本中的回归敏感性方法。
  - [x] 在文档职责规则中指定 README 承载当前能力和运行入口、代码文档承载实际 API、对应 change 承载具体设计与验收。
  - [x] 文档索引链接到拥有文档，不复制完整指南或另建实现清单。

- [ ] 任务 8：验收文档内容与证据边界。 `[REQ-001, REQ-003, REQ-007, REQ-010]`
  - [ ] `REQ-001` 至 `REQ-010` 唯一且连续，每项任务与 checkpoint 均引用有效 requirement。
  - [ ] 检查最终 Markdown 相对链接、章节引用与内容职责，证据指向实际文件和章节。
  - [ ] 确认原则抽象未遗漏完整交付生命周期、独立身份验证、取消与关闭排序方法，也未新增重复实现清单。
  - [ ] `specs/README.md` 明确具体设计与验收证据由拥有该能力的 change 承载，长期指南保留可复用方法。

# 任务依赖

- 任务 1 和任务 5 可并行落地开发流程与 schema，并使用提案定义的统一术语。
- 任务 2 依赖任务 1 的验收流程。
- 任务 3 依赖任务 1 和任务 2 的最终文档路径与职责边界。
- 任务 6 依赖任务 1 和任务 5 的流程与 schema 定义。
- 任务 7 的工程指南与架构整理可按文件边界并行，索引与入口核对依赖两者的最终内容。
- 任务 4 和任务 8 在任务 1、2、3、5、6、7 的规则实施完成后执行验证。
